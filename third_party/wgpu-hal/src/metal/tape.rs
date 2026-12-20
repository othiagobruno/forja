//! Forja: what a recording asks of Metal, kept in a list until the submit.
//!
//! Metal charges for each command buffer: memory that the driver keeps while the card works on it, a region for its
//! commands, and the time to make, send and finish it. wgpu-core makes at least two of them for each pass, so one
//! frame of a small scene had 95 (48 of them empty). Here a recording is a [`Tape`], and a submit plays all its tapes
//! into one command buffer. With the whole frame in hand, the [`Player`] also leaves out what changes nothing:
//!
//! - copies that follow each other share one encoder, and so do compute passes;
//! - a render pass that goes on in the same targets as the one before it (the opaque objects and then the transparent
//!   ones, the last effect and then the UI) stays in the same encoder: the card does not write the targets to memory
//!   only to read them back;
//! - what is already bound is not bound again.
//!
//! The methods of [`Tape`] have the names of the Metal ones, so `command.rs` stays close to the released file.
//!
//! # Safety
//!
//! A tape keeps plain pointers to what the commands use. They are read at the submit. This is the promise that the
//! Vulkan and DX12 backends already need: whoever records keeps the resources alive until the card has finished with
//! them, and a recording with a destroyed resource is never submitted.

#![allow(non_snake_case, reason = "the names of the Metal methods")]

use alloc::{boxed::Box, sync::Arc, vec::Vec};
use core::{ffi::c_void, fmt, mem, ptr::NonNull};

use objc2::{rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSRange, NSString};
use objc2_metal::{
    MTLAccelerationStructure, MTLAccelerationStructureCommandEncoder,
    MTLAccelerationStructureDescriptor, MTLBlitCommandEncoder, MTLBlitOption,
    MTLBlitPassDescriptor, MTLBuffer, MTLCommandBuffer, MTLCommandEncoder,
    MTLComputeCommandEncoder, MTLComputePassDescriptor, MTLComputePipelineState,
    MTLCounterSampleBuffer, MTLCullMode, MTLDepthClipMode, MTLDepthStencilState, MTLIndexType,
    MTLOrigin, MTLPrimitiveType, MTLRenderCommandEncoder, MTLRenderPassDescriptor,
    MTLRenderPipelineState, MTLSamplerState, MTLScissorRect, MTLSize, MTLTexture,
    MTLTriangleFillMode, MTLVertexAmplificationViewMapping, MTLViewport, MTLVisibilityResultMode,
    MTLWinding,
};
use parking_lot::Mutex;
use smallvec::SmallVec;

type Ref<P> = NonNull<ProtocolObject<P>>;
type Own<P> = Retained<ProtocolObject<P>>;

/// The shader that a binding is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stage {
    Vertex,
    Fragment,
    Task,
    Mesh,
    Compute,
}

impl Stage {
    pub fn naga(self) -> naga::ShaderStage {
        match self {
            Self::Vertex => naga::ShaderStage::Vertex,
            Self::Fragment => naga::ShaderStage::Fragment,
            Self::Task => naga::ShaderStage::Task,
            Self::Mesh => naga::ShaderStage::Mesh,
            Self::Compute => naga::ShaderStage::Compute,
        }
    }
}

const STAGES: usize = 5;

/// The Metal encoder that a command belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Render,
    Compute,
    Blit,
    AccelerationStructure,
}

/// Small values travel inside the command. Bigger ones get a block of their own.
const INLINE_WORDS: usize = 8;

#[derive(Clone, Copy, PartialEq)]
struct Raster {
    winding: MTLWinding,
    cull: MTLCullMode,
    fill: MTLTriangleFillMode,
    clip: Option<MTLDepthClipMode>,
}

/// Work group sizes fit in 32 bits each.
type Size = [u32; 3];

fn small(size: MTLSize) -> Size {
    [size.width as u32, size.height as u32, size.depth as u32]
}

fn big(size: Size) -> MTLSize {
    MTLSize {
        width: size[0] as usize,
        height: size[1] as usize,
        depth: size[2] as usize,
    }
}

enum Op {
    // Start and end of an encoder
    Render(Box<RenderPass>),
    Compute(Box<ComputePass>),
    Blit(Option<Retained<MTLBlitPassDescriptor>>),
    AccelerationStructure,
    End,
    /// What was drawn until here may be read from now on: the next render pass does not join the one before it.
    Fence,

    // Bindings
    Buffer {
        stage: Stage,
        index: u32,
        offset: usize,
        buffer: Option<Ref<dyn MTLBuffer>>,
    },
    Texture {
        stage: Stage,
        index: u32,
        texture: Option<Ref<dyn MTLTexture>>,
    },
    Sampler {
        stage: Stage,
        index: u32,
        sampler: Option<Ref<dyn MTLSamplerState>>,
    },
    Structure {
        stage: Stage,
        index: u32,
        structure: Option<Ref<dyn MTLAccelerationStructure>>,
    },
    Bytes {
        stage: Stage,
        words: u8,
        index: u32,
        data: [u32; INLINE_WORDS],
    },
    LongBytes(Box<(Stage, u32, Vec<u32>)>),
    /// What the argument buffers of the group point to.
    Use(NonNull<super::BindGroup>),

    // Render state
    RenderPipeline(Ref<dyn MTLRenderPipelineState>),
    Raster(Raster),
    DepthStencil {
        state: Ref<dyn MTLDepthStencilState>,
        bias: [f32; 3],
    },
    Viewport([f32; 6]),
    Scissor([u32; 4]),
    Stencil(u32),
    Blend([f32; 4]),
    Visibility {
        mode: MTLVisibilityResultMode,
        offset: usize,
    },
    TaskMemory {
        length: u32,
        index: u32,
    },

    // Draws
    Draw {
        primitive: u8,
        first: u32,
        count: u32,
        instances: u32,
        base_instance: u32,
    },
    DrawIndexed {
        primitive: u8,
        index_type: u8,
        count: u32,
        base_vertex: i32,
        instances: u32,
        base_instance: u32,
        buffer: Ref<dyn MTLBuffer>,
        offset: usize,
    },
    DrawIndirect {
        primitive: u8,
        times: u32,
        buffer: Ref<dyn MTLBuffer>,
        offset: usize,
    },
    DrawIndexedIndirect {
        primitive: u8,
        index_type: u8,
        times: u32,
        indices: Ref<dyn MTLBuffer>,
        indices_offset: usize,
        buffer: Ref<dyn MTLBuffer>,
        offset: usize,
    },
    DrawMesh {
        count: Size,
        task: Size,
        mesh: Size,
    },
    DrawMeshIndirect {
        times: u32,
        buffer: Ref<dyn MTLBuffer>,
        offset: usize,
        task: Size,
        mesh: Size,
    },

    // Compute
    ComputePipeline(Ref<dyn MTLComputePipelineState>),
    GroupMemory {
        length: u32,
        index: u32,
    },
    Dispatch {
        count: Size,
        group: Size,
    },
    DispatchIndirect {
        buffer: Ref<dyn MTLBuffer>,
        offset: usize,
        group: Size,
    },

    // Copies: few of them, so they hold on to what they use
    Fill {
        buffer: Own<dyn MTLBuffer>,
        start: usize,
        length: usize,
        value: u8,
    },
    CopyBuffer {
        from: Own<dyn MTLBuffer>,
        from_offset: usize,
        to: Own<dyn MTLBuffer>,
        to_offset: usize,
        size: usize,
    },
    CopyTexture(Box<CopyTexture>),
    Upload(Box<CopyBufferTexture>),
    Download(Box<CopyBufferTexture>),
    ResolveCounters(Box<ResolveCounters>),

    // Acceleration structures
    CopyStructure {
        from: Own<dyn MTLAccelerationStructure>,
        to: Own<dyn MTLAccelerationStructure>,
        compact: bool,
    },
    BuildStructure(Box<BuildStructure>),
    StructureSize {
        structure: Own<dyn MTLAccelerationStructure>,
        buffer: Own<dyn MTLBuffer>,
        offset: usize,
    },

    // Any encoder, or the command buffer itself
    SampleCounters {
        counters: Own<dyn MTLCounterSampleBuffer>,
        index: usize,
        barrier: bool,
    },
    Signpost(Retained<NSString>),
    PushGroup(Retained<NSString>),
    PopGroup,
}

const _: () = assert!(
    size_of::<Op>() <= 48,
    "every command of a frame has this size"
);

pub(super) struct CopyTexture {
    from: Own<dyn MTLTexture>,
    from_slice: usize,
    from_level: usize,
    from_origin: MTLOrigin,
    size: MTLSize,
    to: Own<dyn MTLTexture>,
    to_slice: usize,
    to_level: usize,
    to_origin: MTLOrigin,
}

pub(super) struct CopyBufferTexture {
    buffer: Own<dyn MTLBuffer>,
    offset: usize,
    bytes_per_row: usize,
    bytes_per_image: usize,
    size: MTLSize,
    texture: Own<dyn MTLTexture>,
    slice: usize,
    level: usize,
    origin: MTLOrigin,
    options: MTLBlitOption,
}

pub(super) struct ResolveCounters {
    counters: Own<dyn MTLCounterSampleBuffer>,
    range: NSRange,
    to: Own<dyn MTLBuffer>,
    offset: usize,
}

pub(super) struct BuildStructure {
    /// `Some` changes a structure that exists.
    from: Option<Own<dyn MTLAccelerationStructure>>,
    to: Own<dyn MTLAccelerationStructure>,
    descriptor: Retained<MTLAccelerationStructureDescriptor>,
    scratch: Own<dyn MTLBuffer>,
    scratch_offset: usize,
}

struct ComputePass {
    descriptor: Option<Retained<MTLComputePassDescriptor>>,
    label: Option<Retained<NSString>>,
}

/// Where a render pass draws, and what decides if it can go on in the encoder of the pass before it.
#[derive(Default)]
pub(super) struct Targets {
    /// The view, the place of its smoothed copy (0: none) and the depth slice.
    pub colors: SmallVec<[Option<(usize, usize, u32)>; 4]>,
    pub depth: Option<usize>,
    pub extent: (u32, u32),
    /// Every target starts with what it had.
    pub loads: bool,
    /// Every target keeps what was drawn.
    pub stores: bool,
    /// The pass measures time, counts samples, draws many views, or reads a target in a shader.
    pub alone: bool,
}

impl Targets {
    fn has_any(&self) -> bool {
        self.depth.is_some() || self.colors.iter().any(Option::is_some)
    }

    fn can_go_on_with(&self, next: &Targets) -> bool {
        self.stores
            && next.loads
            && !self.alone
            && !next.alone
            && self.has_any()
            && self.colors == next.colors
            && self.depth == next.depth
            && self.extent == next.extent
    }
}

pub(super) struct RenderPass {
    pub descriptor: Retained<MTLRenderPassDescriptor>,
    pub label: Option<Retained<NSString>>,
    /// One for each view of a pass that draws many at once.
    pub views: SmallVec<[MTLVertexAmplificationViewMapping; 2]>,
    pub targets: Targets,
}

/// Commands per block: most recordings of a frame have less than this.
const CHUNK: usize = 64;

/// Empty blocks, waiting for the next recording.
#[derive(Default)]
pub(super) struct Spare(Mutex<Vec<Vec<Op>>>);

/// A frame with 32 thousand commands finds all its blocks here (about 1.5 MB).
const SPARE_CHUNKS: usize = 512;

// The blocks are empty, so nothing of Metal goes from one thread to the other.
unsafe impl Send for Spare {}
unsafe impl Sync for Spare {}

impl fmt::Debug for Spare {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Spare").field(&self.0.lock().len()).finish()
    }
}

/// The commands of a recording.
pub(super) struct Tape {
    chunks: Vec<Vec<Op>>,
    open: Option<Kind>,
    spare: Arc<Spare>,
}

impl fmt::Debug for Tape {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Tape")
            .field("commands", &self.chunks.iter().map(Vec::len).sum::<usize>())
            .field("open", &self.open)
            .finish()
    }
}

impl Tape {
    pub fn new(spare: &Arc<Spare>) -> Self {
        Self {
            chunks: Vec::new(),
            open: None,
            spare: Arc::clone(spare),
        }
    }

    /// Takes what was recorded out and leaves the tape ready for the next recording.
    pub fn take(&mut self) -> Self {
        let empty = Self::new(&self.spare);
        mem::replace(self, empty)
    }

    /// The encoder that is recording now.
    pub fn open(&self) -> Option<Kind> {
        self.open
    }

    pub fn is(&self, kind: Kind) -> bool {
        self.open == Some(kind)
    }

    /// For commands that only exist in an encoder of this kind.
    pub fn inside(&mut self, kind: Kind) -> &mut Self {
        debug_assert_eq!(self.open, Some(kind));
        self
    }

    fn push(&mut self, op: Op) {
        match self.chunks.last_mut() {
            Some(chunk) if chunk.len() < CHUNK => chunk.push(op),
            _ => {
                let spare = self.spare.0.lock().pop();
                let mut chunk = spare.unwrap_or_else(|| Vec::with_capacity(CHUNK));
                chunk.push(op);
                self.chunks.push(chunk);
            }
        }
    }

    pub fn clear(&mut self) {
        self.open = None;
        for chunk in &mut self.chunks {
            chunk.clear();
        }
        let mut spare = self.spare.0.lock();
        let room = SPARE_CHUNKS.saturating_sub(spare.len());
        spare.extend(self.chunks.drain(..).take(room));
    }

    // Start and end of an encoder

    pub fn begin_render(&mut self, pass: RenderPass) {
        debug_assert!(self.open.is_none());
        self.push(Op::Render(Box::new(pass)));
        self.open = Some(Kind::Render);
    }

    pub fn begin_compute(
        &mut self,
        descriptor: Option<Retained<MTLComputePassDescriptor>>,
        label: Option<Retained<NSString>>,
    ) {
        debug_assert!(self.open.is_none());
        self.push(Op::Compute(Box::new(ComputePass { descriptor, label })));
        self.open = Some(Kind::Compute);
    }

    pub fn begin_blit(&mut self, descriptor: Option<Retained<MTLBlitPassDescriptor>>) {
        debug_assert!(self.open.is_none());
        self.push(Op::Blit(descriptor));
        self.open = Some(Kind::Blit);
    }

    pub fn begin_acceleration_structure(&mut self) {
        debug_assert!(self.open.is_none());
        self.push(Op::AccelerationStructure);
        self.open = Some(Kind::AccelerationStructure);
    }

    pub fn endEncoding(&mut self) {
        debug_assert!(self.open.is_some());
        self.push(Op::End);
        self.open = None;
    }

    pub fn fence(&mut self) {
        if !matches!(self.chunks.last().and_then(|c| c.last()), Some(Op::Fence)) {
            self.push(Op::Fence);
        }
    }

    // Bindings

    pub fn set_buffer(
        &mut self,
        stage: Stage,
        buffer: Option<&ProtocolObject<dyn MTLBuffer>>,
        offset: usize,
        index: usize,
    ) {
        self.push(Op::Buffer {
            stage,
            index: index as u32,
            offset,
            buffer: buffer.map(NonNull::from),
        });
    }

    pub fn set_texture(
        &mut self,
        stage: Stage,
        texture: Option<&ProtocolObject<dyn MTLTexture>>,
        index: usize,
    ) {
        self.push(Op::Texture {
            stage,
            index: index as u32,
            texture: texture.map(NonNull::from),
        });
    }

    pub fn set_sampler_state(
        &mut self,
        stage: Stage,
        sampler: Option<&ProtocolObject<dyn MTLSamplerState>>,
        index: usize,
    ) {
        self.push(Op::Sampler {
            stage,
            index: index as u32,
            sampler: sampler.map(NonNull::from),
        });
    }

    pub fn set_acceleration_structure(
        &mut self,
        stage: Stage,
        structure: Option<&ProtocolObject<dyn MTLAccelerationStructure>>,
        index: usize,
    ) {
        self.push(Op::Structure {
            stage,
            index: index as u32,
            structure: structure.map(NonNull::from),
        });
    }

    /// The values are copied now.
    pub fn set_bytes(&mut self, stage: Stage, values: &[u32], index: usize) {
        let index = index as u32;
        if values.len() <= INLINE_WORDS {
            let mut data = [0; INLINE_WORDS];
            data[..values.len()].copy_from_slice(values);
            self.push(Op::Bytes {
                stage,
                words: values.len() as u8,
                index,
                data,
            });
        } else {
            self.push(Op::LongBytes(Box::new((stage, index, values.to_vec()))));
        }
    }

    /// Calls `useResource` for every texture and buffer that the group uses indirectly, so they are there for the card.
    pub fn use_resources(&mut self, group: &super::BindGroup) {
        if !group.resources_to_use.is_empty() {
            self.push(Op::Use(NonNull::from(group)));
        }
    }

    // Render state

    pub fn setRenderPipelineState(&mut self, state: &ProtocolObject<dyn MTLRenderPipelineState>) {
        self.push(Op::RenderPipeline(NonNull::from(state)));
    }

    pub fn set_raster(
        &mut self,
        winding: MTLWinding,
        cull: MTLCullMode,
        fill: MTLTriangleFillMode,
        clip: Option<MTLDepthClipMode>,
    ) {
        self.push(Op::Raster(Raster {
            winding,
            cull,
            fill,
            clip,
        }));
    }

    pub fn set_depth_stencil(
        &mut self,
        state: &ProtocolObject<dyn MTLDepthStencilState>,
        bias: [f32; 3],
    ) {
        self.push(Op::DepthStencil {
            state: NonNull::from(state),
            bias,
        });
    }

    /// Origin, size and depth range.
    pub fn set_viewport(&mut self, viewport: [f32; 6]) {
        self.push(Op::Viewport(viewport));
    }

    pub fn set_scissor(&mut self, rect: [u32; 4]) {
        self.push(Op::Scissor(rect));
    }

    pub fn set_stencil_reference(&mut self, value: u32) {
        self.push(Op::Stencil(value));
    }

    pub fn set_blend_color(&mut self, color: [f32; 4]) {
        self.push(Op::Blend(color));
    }

    pub fn setVisibilityResultMode_offset(&mut self, mode: MTLVisibilityResultMode, offset: usize) {
        self.push(Op::Visibility { mode, offset });
    }

    pub fn set_task_memory(&mut self, length: u32, index: usize) {
        self.push(Op::TaskMemory {
            length,
            index: index as u32,
        });
    }

    // Draws

    pub fn draw(
        &mut self,
        primitive: MTLPrimitiveType,
        first: u32,
        count: u32,
        instances: u32,
        base_instance: u32,
    ) {
        self.push(Op::Draw {
            primitive: primitive.0 as u8,
            first,
            count,
            instances,
            base_instance,
        });
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "the arguments of the Metal method"
    )]
    pub fn draw_indexed(
        &mut self,
        primitive: MTLPrimitiveType,
        count: u32,
        index_type: MTLIndexType,
        buffer: Ref<dyn MTLBuffer>,
        offset: usize,
        instances: u32,
        base_vertex: i32,
        base_instance: u32,
    ) {
        self.push(Op::DrawIndexed {
            primitive: primitive.0 as u8,
            index_type: index_type.0 as u8,
            count,
            base_vertex,
            instances,
            base_instance,
            buffer,
            offset,
        });
    }

    pub fn draw_indirect(
        &mut self,
        primitive: MTLPrimitiveType,
        buffer: &ProtocolObject<dyn MTLBuffer>,
        offset: usize,
        times: u32,
    ) {
        self.push(Op::DrawIndirect {
            primitive: primitive.0 as u8,
            times,
            buffer: NonNull::from(buffer),
            offset,
        });
    }

    pub fn draw_indexed_indirect(
        &mut self,
        primitive: MTLPrimitiveType,
        index_type: MTLIndexType,
        indices: Ref<dyn MTLBuffer>,
        indices_offset: usize,
        buffer: &ProtocolObject<dyn MTLBuffer>,
        offset: usize,
        times: u32,
    ) {
        self.push(Op::DrawIndexedIndirect {
            primitive: primitive.0 as u8,
            index_type: index_type.0 as u8,
            times,
            indices,
            indices_offset,
            buffer: NonNull::from(buffer),
            offset,
        });
    }

    pub fn draw_mesh(&mut self, count: Size, task: MTLSize, mesh: MTLSize) {
        self.push(Op::DrawMesh {
            count,
            task: small(task),
            mesh: small(mesh),
        });
    }

    pub fn draw_mesh_indirect(
        &mut self,
        buffer: &ProtocolObject<dyn MTLBuffer>,
        offset: usize,
        times: u32,
        task: MTLSize,
        mesh: MTLSize,
    ) {
        self.push(Op::DrawMeshIndirect {
            times,
            buffer: NonNull::from(buffer),
            offset,
            task: small(task),
            mesh: small(mesh),
        });
    }

    // Compute

    pub fn setComputePipelineState(&mut self, state: &ProtocolObject<dyn MTLComputePipelineState>) {
        self.push(Op::ComputePipeline(NonNull::from(state)));
    }

    pub fn set_group_memory(&mut self, length: u32, index: usize) {
        self.push(Op::GroupMemory {
            length,
            index: index as u32,
        });
    }

    pub fn dispatch(&mut self, count: Size, group: MTLSize) {
        self.push(Op::Dispatch {
            count,
            group: small(group),
        });
    }

    pub fn dispatch_indirect(
        &mut self,
        buffer: &ProtocolObject<dyn MTLBuffer>,
        offset: usize,
        group: MTLSize,
    ) {
        self.push(Op::DispatchIndirect {
            buffer: NonNull::from(buffer),
            offset,
            group: small(group),
        });
    }

    // Copies

    pub fn fillBuffer_range_value(
        &mut self,
        buffer: &Own<dyn MTLBuffer>,
        range: NSRange,
        value: u8,
    ) {
        self.push(Op::Fill {
            buffer: buffer.clone(),
            start: range.location,
            length: range.length,
            value,
        });
    }

    pub fn copyFromBuffer_sourceOffset_toBuffer_destinationOffset_size(
        &mut self,
        from: &Own<dyn MTLBuffer>,
        from_offset: usize,
        to: &Own<dyn MTLBuffer>,
        to_offset: usize,
        size: usize,
    ) {
        self.push(Op::CopyBuffer {
            from: from.clone(),
            from_offset,
            to: to.clone(),
            to_offset,
            size,
        });
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "the arguments of the Metal method"
    )]
    pub fn copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toTexture_destinationSlice_destinationLevel_destinationOrigin(
        &mut self,
        from: &Own<dyn MTLTexture>,
        from_slice: usize,
        from_level: usize,
        from_origin: MTLOrigin,
        size: MTLSize,
        to: &Own<dyn MTLTexture>,
        to_slice: usize,
        to_level: usize,
        to_origin: MTLOrigin,
    ) {
        self.push(Op::CopyTexture(Box::new(CopyTexture {
            from: from.clone(),
            from_slice,
            from_level,
            from_origin,
            size,
            to: to.clone(),
            to_slice,
            to_level,
            to_origin,
        })));
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "the arguments of the Metal method"
    )]
    pub fn copyFromBuffer_sourceOffset_sourceBytesPerRow_sourceBytesPerImage_sourceSize_toTexture_destinationSlice_destinationLevel_destinationOrigin_options(
        &mut self,
        buffer: &Own<dyn MTLBuffer>,
        offset: usize,
        bytes_per_row: usize,
        bytes_per_image: usize,
        size: MTLSize,
        texture: &Own<dyn MTLTexture>,
        slice: usize,
        level: usize,
        origin: MTLOrigin,
        options: MTLBlitOption,
    ) {
        self.push(Op::Upload(Box::new(CopyBufferTexture {
            buffer: buffer.clone(),
            offset,
            bytes_per_row,
            bytes_per_image,
            size,
            texture: texture.clone(),
            slice,
            level,
            origin,
            options,
        })));
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "the arguments of the Metal method"
    )]
    pub fn copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toBuffer_destinationOffset_destinationBytesPerRow_destinationBytesPerImage_options(
        &mut self,
        texture: &Own<dyn MTLTexture>,
        slice: usize,
        level: usize,
        origin: MTLOrigin,
        size: MTLSize,
        buffer: &Own<dyn MTLBuffer>,
        offset: usize,
        bytes_per_row: usize,
        bytes_per_image: usize,
        options: MTLBlitOption,
    ) {
        self.push(Op::Download(Box::new(CopyBufferTexture {
            buffer: buffer.clone(),
            offset,
            bytes_per_row,
            bytes_per_image,
            size,
            texture: texture.clone(),
            slice,
            level,
            origin,
            options,
        })));
    }

    pub fn resolveCounters_inRange_destinationBuffer_destinationOffset(
        &mut self,
        counters: &Own<dyn MTLCounterSampleBuffer>,
        range: NSRange,
        to: &Own<dyn MTLBuffer>,
        offset: usize,
    ) {
        self.push(Op::ResolveCounters(Box::new(ResolveCounters {
            counters: counters.clone(),
            range,
            to: to.clone(),
            offset,
        })));
    }

    // Acceleration structures

    pub fn copy_structure(
        &mut self,
        from: &Own<dyn MTLAccelerationStructure>,
        to: &Own<dyn MTLAccelerationStructure>,
        compact: bool,
    ) {
        self.push(Op::CopyStructure {
            from: from.clone(),
            to: to.clone(),
            compact,
        });
    }

    pub fn build_structure(
        &mut self,
        from: Option<&Own<dyn MTLAccelerationStructure>>,
        to: &Own<dyn MTLAccelerationStructure>,
        descriptor: Retained<MTLAccelerationStructureDescriptor>,
        scratch: &Own<dyn MTLBuffer>,
        scratch_offset: usize,
    ) {
        self.push(Op::BuildStructure(Box::new(BuildStructure {
            from: from.cloned(),
            to: to.clone(),
            descriptor,
            scratch: scratch.clone(),
            scratch_offset,
        })));
    }

    pub fn writeCompactedAccelerationStructureSize_toBuffer_offset(
        &mut self,
        structure: &Own<dyn MTLAccelerationStructure>,
        buffer: &Own<dyn MTLBuffer>,
        offset: usize,
    ) {
        self.push(Op::StructureSize {
            structure: structure.clone(),
            buffer: buffer.clone(),
            offset,
        });
    }

    // Any encoder

    pub fn sampleCountersInBuffer_atSampleIndex_withBarrier(
        &mut self,
        counters: &Own<dyn MTLCounterSampleBuffer>,
        index: usize,
        barrier: bool,
    ) {
        debug_assert!(self.open.is_some());
        self.push(Op::SampleCounters {
            counters: counters.clone(),
            index,
            barrier,
        });
    }

    pub fn insertDebugSignpost(&mut self, text: &str) {
        if self.open.is_some() {
            self.push(Op::Signpost(NSString::from_str(text)));
        }
    }

    pub fn pushDebugGroup(&mut self, text: &str) {
        self.push(Op::PushGroup(NSString::from_str(text)));
    }

    pub fn popDebugGroup(&mut self) {
        self.push(Op::PopGroup);
    }
}

impl Drop for Tape {
    fn drop(&mut self) {
        if !self.chunks.is_empty() {
            self.clear();
        }
    }
}

enum Encoder {
    None,
    Render(Own<dyn MTLRenderCommandEncoder>),
    Compute(Own<dyn MTLComputeCommandEncoder>),
    Blit(Own<dyn MTLBlitCommandEncoder>),
    AccelerationStructure(Own<dyn MTLAccelerationStructureCommandEncoder>),
}

const BUFFERS: usize = 32;
const TEXTURES: usize = 128;
const SAMPLERS: usize = 16;

/// Not addresses: the place has a structure or long values, or the short values of [`Player::words`] (the second
/// number says how many).
const OTHER: usize = 1;
const WORDS: usize = 2;

/// What each shader has bound, by address (0: nothing). Buffers have their offset too.
struct Bound {
    buffers: [[(usize, usize); BUFFERS]; STAGES],
    textures: [[usize; TEXTURES]; STAGES],
    samplers: [[usize; SAMPLERS]; STAGES],
}

impl Bound {
    const EMPTY: Self = Self {
        buffers: [[(0, 0); BUFFERS]; STAGES],
        textures: [[0; TEXTURES]; STAGES],
        samplers: [[0; SAMPLERS]; STAGES],
    };
}

/// Remembers `new` in `place`. False: it was already there.
fn changes<T: PartialEq>(place: Option<&mut T>, new: T) -> bool {
    match place {
        Some(old) if *old == new => false,
        Some(old) => {
            *old = new;
            true
        }
        None => true,
    }
}

fn address<P: ?Sized>(x: Option<Ref<P>>) -> usize {
    x.map_or(0, |x| x.as_ptr().cast::<c_void>() as usize)
}

/// Sends tapes to a Metal command buffer, one after the other.
pub(super) struct Player<'a> {
    to: &'a ProtocolObject<dyn MTLCommandBuffer>,
    encoder: Encoder,
    /// Between the start and the end of a pass. After the end the encoder waits, as the next pass may go on in it.
    recording: bool,
    /// No other pass goes on in this encoder.
    alone: bool,
    /// Where the render encoder draws.
    targets: Targets,
    fence: bool,

    // What the encoder already has
    bound: Box<Bound>,
    words: Box<[[[u32; INLINE_WORDS]; BUFFERS]; STAGES]>,
    used: hashbrown::HashSet<NonNull<super::BindGroup>>,
    pipeline: usize,
    raster: Option<Raster>,
    depth_stencil: Option<(usize, [f32; 3])>,

    /// Debug groups of the command buffer that ended or started since the encoder was made. The command buffer only
    /// takes them with no encoder open, and they are no reason to close one.
    groups_to_end: usize,
    groups_to_start: Vec<Retained<NSString>>,
}

impl<'a> Player<'a> {
    pub fn new(to: &'a ProtocolObject<dyn MTLCommandBuffer>) -> Self {
        Self {
            to,
            encoder: Encoder::None,
            recording: false,
            alone: false,
            targets: Targets::default(),
            fence: false,
            bound: Box::new(Bound::EMPTY),
            words: Box::new([[[0; INLINE_WORDS]; BUFFERS]; STAGES]),
            used: hashbrown::HashSet::new(),
            pipeline: 0,
            raster: None,
            depth_stencil: None,
            groups_to_end: 0,
            groups_to_start: Vec::new(),
        }
    }

    /// Sends what `tape` has and empties it.
    ///
    /// # Safety
    ///
    /// Everything the commands use is alive.
    pub unsafe fn play(&mut self, tape: &mut Tape) {
        for op in tape.chunks.iter().flatten() {
            unsafe { self.op(op) };
        }
        tape.clear();
    }

    /// Ends the encoder, if there is one. What comes next starts from nothing.
    fn close(&mut self) {
        match mem::replace(&mut self.encoder, Encoder::None) {
            Encoder::None => {}
            Encoder::Render(e) => e.endEncoding(),
            Encoder::Compute(e) => e.endEncoding(),
            Encoder::Blit(e) => e.endEncoding(),
            Encoder::AccelerationStructure(e) => e.endEncoding(),
        }
        self.recording = false;
        self.alone = false;
        self.fence = false;
        *self.bound = Bound::EMPTY;
        self.used.clear();
        self.pipeline = 0;
        self.raster = None;
        self.depth_stencil = None;

        for _ in 0..mem::take(&mut self.groups_to_end) {
            self.to.popDebugGroup();
        }
        for name in self.groups_to_start.drain(..) {
            self.to.pushDebugGroup(&name);
        }
    }

    fn open(&mut self, encoder: Encoder, alone: bool) {
        self.encoder = encoder;
        self.recording = true;
        self.alone = alone;
    }

    fn begin_render(&mut self, pass: &RenderPass) {
        if let Encoder::Render(e) = &self.encoder {
            if !self.fence && self.targets.can_go_on_with(&pass.targets) {
                // The same encoder goes on, with the state that a new one starts with.
                let (width, height) = pass.targets.extent;
                viewport(e, [0.0, 0.0, width as f32, height as f32, 0.0, 1.0]);
                scissor(e, [0, 0, width, height]);
                e.setStencilFrontReferenceValue_backReferenceValue(0, 0);
                e.setBlendColorRed_green_blue_alpha(0.0, 0.0, 0.0, 0.0);
                self.targets.stores = pass.targets.stores;
                self.recording = true;
                return;
            }
        }
        self.close();
        let e = self
            .to
            .renderCommandEncoderWithDescriptor(&pass.descriptor)
            .unwrap();
        if !pass.views.is_empty() {
            unsafe {
                e.setVertexAmplificationCount_viewMappings(pass.views.len(), pass.views.as_ptr())
            };
        }
        if let Some(label) = &pass.label {
            e.setLabel(Some(label));
        }
        self.targets = Targets {
            colors: pass.targets.colors.clone(),
            ..pass.targets
        };
        self.open(Encoder::Render(e), pass.targets.alone);
    }

    fn begin_compute(&mut self, pass: &ComputePass) {
        if matches!(self.encoder, Encoder::Compute(_)) && !self.alone && pass.descriptor.is_none() {
            self.recording = true;
            return;
        }
        self.close();
        let e = match &pass.descriptor {
            Some(descriptor) => self.to.computeCommandEncoderWithDescriptor(descriptor),
            None => self.to.computeCommandEncoder(),
        }
        .unwrap();
        if let Some(label) = &pass.label {
            e.setLabel(Some(label));
        }
        self.open(Encoder::Compute(e), pass.descriptor.is_some());
    }

    fn begin_blit(&mut self, descriptor: Option<&MTLBlitPassDescriptor>) {
        if matches!(self.encoder, Encoder::Blit(_)) && !self.alone && descriptor.is_none() {
            self.recording = true;
            return;
        }
        self.close();
        let e = match descriptor {
            Some(descriptor) => self.to.blitCommandEncoderWithDescriptor(descriptor),
            None => self.to.blitCommandEncoder(),
        }
        .unwrap();
        self.open(Encoder::Blit(e), descriptor.is_some());
    }

    fn begin_acceleration_structure(&mut self) {
        self.close();
        let e = self.to.accelerationStructureCommandEncoder().unwrap();
        self.open(Encoder::AccelerationStructure(e), true);
    }

    /// The encoder of the pass in progress, for debug names.
    fn pass(&self) -> Option<&ProtocolObject<dyn MTLCommandEncoder>> {
        if !self.recording {
            return None;
        }
        match &self.encoder {
            Encoder::None => None,
            Encoder::Render(e) => Some(ProtocolObject::from_ref(&**e)),
            Encoder::Compute(e) => Some(ProtocolObject::from_ref(&**e)),
            Encoder::Blit(e) => Some(ProtocolObject::from_ref(&**e)),
            Encoder::AccelerationStructure(e) => Some(ProtocolObject::from_ref(&**e)),
        }
    }

    unsafe fn op(&mut self, op: &Op) {
        match *op {
            Op::Render(ref pass) => self.begin_render(pass),
            Op::Compute(ref pass) => self.begin_compute(pass),
            Op::Blit(ref descriptor) => self.begin_blit(descriptor.as_deref()),
            Op::AccelerationStructure => self.begin_acceleration_structure(),
            Op::End => self.recording = false,
            Op::Fence => self.fence = true,
            Op::PushGroup(ref text) => match self.pass() {
                Some(e) => e.pushDebugGroup(text),
                None => self.groups_to_start.push(text.clone()),
            },
            Op::PopGroup => {
                if let Some(e) = self.pass() {
                    e.popDebugGroup();
                } else if self.groups_to_start.pop().is_none() {
                    // The last one that started is already in the command buffer.
                    self.groups_to_end += 1;
                }
            }
            Op::Signpost(ref text) => {
                if let Some(e) = self.pass() {
                    e.insertDebugSignpost(text);
                }
            }

            Op::Buffer { stage, .. }
            | Op::Texture { stage, .. }
            | Op::Sampler { stage, .. }
            | Op::Structure { stage, .. }
            | Op::Bytes { stage, .. } => unsafe { self.bind(stage, op) },
            Op::LongBytes(ref bytes) => {
                let (stage, index, values) = &**bytes;
                unsafe { self.bytes(*stage, values, *index) };
            }
            Op::Use(group) => {
                // Once is enough for the rest of the encoder.
                if self.used.insert(group) {
                    for (resource, info) in &unsafe { group.as_ref() }.resources_to_use {
                        let resource = unsafe { resource.as_ref() };
                        match &self.encoder {
                            Encoder::Render(e) => {
                                e.useResource_usage_stages(resource, info.uses, info.stages)
                            }
                            Encoder::Compute(e) if info.visible_in_compute => {
                                e.useResource_usage(resource, info.uses)
                            }
                            _ => {}
                        }
                    }
                }
            }

            Op::ComputePipeline(_)
            | Op::GroupMemory { .. }
            | Op::Dispatch { .. }
            | Op::DispatchIndirect { .. } => {
                let Encoder::Compute(e) = &self.encoder else {
                    unreachable!("a compute command outside of its pass");
                };
                // The memory of a work group stays with the encoder: the next pass starts without it.
                self.alone |= matches!(op, Op::GroupMemory { .. });
                unsafe { compute(e, &mut self.pipeline, op) };
            }

            Op::Fill { .. }
            | Op::CopyBuffer { .. }
            | Op::CopyTexture(_)
            | Op::Upload(_)
            | Op::Download(_)
            | Op::ResolveCounters(_) => {
                let Encoder::Blit(e) = &self.encoder else {
                    unreachable!("a copy outside of its encoder");
                };
                unsafe { copy(e, op) };
            }

            Op::CopyStructure { .. } | Op::BuildStructure(_) | Op::StructureSize { .. } => {
                let Encoder::AccelerationStructure(e) = &self.encoder else {
                    unreachable!("an acceleration structure outside of its encoder");
                };
                unsafe { structure(e, op) };
            }

            Op::SampleCounters {
                ref counters,
                index,
                barrier,
            } => unsafe {
                match &self.encoder {
                    Encoder::None => {}
                    Encoder::Render(e) => {
                        e.sampleCountersInBuffer_atSampleIndex_withBarrier(counters, index, barrier)
                    }
                    Encoder::Compute(e) => {
                        e.sampleCountersInBuffer_atSampleIndex_withBarrier(counters, index, barrier)
                    }
                    Encoder::Blit(e) => {
                        e.sampleCountersInBuffer_atSampleIndex_withBarrier(counters, index, barrier)
                    }
                    Encoder::AccelerationStructure(e) => {
                        e.sampleCountersInBuffer_atSampleIndex_withBarrier(counters, index, barrier)
                    }
                }
            },

            _ => {
                let Encoder::Render(e) = &self.encoder else {
                    unreachable!("a render command outside of its pass");
                };
                unsafe {
                    draw(
                        e,
                        &mut self.pipeline,
                        &mut self.raster,
                        &mut self.depth_stencil,
                        op,
                    )
                };
            }
        }
    }

    unsafe fn bind(&mut self, stage: Stage, op: &Op) {
        let s = stage as usize;
        match *op {
            Op::Buffer {
                index,
                offset,
                buffer,
                ..
            } => {
                let i = index as usize;
                let new = address(buffer);
                let place = self.bound.buffers[s].get_mut(i);
                // The same buffer at another offset costs less.
                let moved = matches!(&place, Some(old) if new != 0 && old.0 == new);
                if !changes(place, (new, offset)) {
                    return;
                }
                let buffer = buffer.map(|b| unsafe { b.as_ref() });
                unsafe {
                    match (&self.encoder, stage) {
                        (Encoder::Render(e), Stage::Vertex) if moved => {
                            e.setVertexBufferOffset_atIndex(offset, i)
                        }
                        (Encoder::Render(e), Stage::Fragment) if moved => {
                            e.setFragmentBufferOffset_atIndex(offset, i)
                        }
                        (Encoder::Compute(e), Stage::Compute) if moved => {
                            e.setBufferOffset_atIndex(offset, i)
                        }
                        (Encoder::Render(e), Stage::Vertex) => {
                            e.setVertexBuffer_offset_atIndex(buffer, offset, i)
                        }
                        (Encoder::Render(e), Stage::Fragment) => {
                            e.setFragmentBuffer_offset_atIndex(buffer, offset, i)
                        }
                        (Encoder::Render(e), Stage::Task) => {
                            e.setObjectBuffer_offset_atIndex(buffer, offset, i)
                        }
                        (Encoder::Render(e), Stage::Mesh) => {
                            e.setMeshBuffer_offset_atIndex(buffer, offset, i)
                        }
                        (Encoder::Compute(e), Stage::Compute) => {
                            e.setBuffer_offset_atIndex(buffer, offset, i)
                        }
                        _ => unreachable!("a buffer for a shader of another pass"),
                    }
                }
            }
            Op::Texture { index, texture, .. } => {
                let i = index as usize;
                if !changes(self.bound.textures[s].get_mut(i), address(texture)) {
                    return;
                }
                let texture = texture.map(|t| unsafe { t.as_ref() });
                unsafe {
                    match (&self.encoder, stage) {
                        (Encoder::Render(e), Stage::Vertex) => {
                            e.setVertexTexture_atIndex(texture, i)
                        }
                        (Encoder::Render(e), Stage::Fragment) => {
                            e.setFragmentTexture_atIndex(texture, i)
                        }
                        (Encoder::Render(e), Stage::Task) => e.setObjectTexture_atIndex(texture, i),
                        (Encoder::Render(e), Stage::Mesh) => e.setMeshTexture_atIndex(texture, i),
                        (Encoder::Compute(e), Stage::Compute) => e.setTexture_atIndex(texture, i),
                        _ => unreachable!("a texture for a shader of another pass"),
                    }
                }
            }
            Op::Sampler { index, sampler, .. } => {
                let i = index as usize;
                if !changes(self.bound.samplers[s].get_mut(i), address(sampler)) {
                    return;
                }
                let sampler = sampler.map(|t| unsafe { t.as_ref() });
                unsafe {
                    match (&self.encoder, stage) {
                        (Encoder::Render(e), Stage::Vertex) => {
                            e.setVertexSamplerState_atIndex(sampler, i)
                        }
                        (Encoder::Render(e), Stage::Fragment) => {
                            e.setFragmentSamplerState_atIndex(sampler, i)
                        }
                        (Encoder::Render(e), Stage::Task) => {
                            e.setObjectSamplerState_atIndex(sampler, i)
                        }
                        (Encoder::Render(e), Stage::Mesh) => {
                            e.setMeshSamplerState_atIndex(sampler, i)
                        }
                        (Encoder::Compute(e), Stage::Compute) => {
                            e.setSamplerState_atIndex(sampler, i)
                        }
                        _ => unreachable!("a sampler for a shader of another pass"),
                    }
                }
            }
            Op::Structure {
                index, structure, ..
            } => {
                let i = index as usize;
                changes(self.bound.buffers[s].get_mut(i), (OTHER, 0));
                let structure = structure.map(|t| unsafe { t.as_ref() });
                unsafe {
                    match (&self.encoder, stage) {
                        (Encoder::Render(e), Stage::Vertex) => {
                            e.setVertexAccelerationStructure_atBufferIndex(structure, i)
                        }
                        (Encoder::Render(e), Stage::Fragment) => {
                            e.setFragmentAccelerationStructure_atBufferIndex(structure, i)
                        }
                        (Encoder::Compute(e), Stage::Compute) => {
                            e.setAccelerationStructure_atBufferIndex(structure, i)
                        }
                        _ => unreachable!("no acceleration structures in task and mesh shaders"),
                    }
                }
            }
            Op::Bytes {
                words, index, data, ..
            } => unsafe { self.bytes(stage, &data[..words as usize], index) },
            _ => unreachable!("not a binding"),
        }
    }

    unsafe fn bytes(&mut self, stage: Stage, values: &[u32], index: u32) {
        let (s, i) = (stage as usize, index as usize);
        if i < BUFFERS {
            if values.len() <= INLINE_WORDS {
                let here = (WORDS, values.len());
                let last = &mut self.words[s][i][..values.len()];
                if !changes(Some(&mut self.bound.buffers[s][i]), here) && last == values {
                    return;
                }
                last.copy_from_slice(values);
            } else {
                self.bound.buffers[s][i] = (OTHER, 0);
            }
        }
        let length = size_of_val(values);
        let values = NonNull::from(values).cast::<c_void>();
        unsafe {
            match (&self.encoder, stage) {
                (Encoder::Render(e), Stage::Vertex) => {
                    e.setVertexBytes_length_atIndex(values, length, i)
                }
                (Encoder::Render(e), Stage::Fragment) => {
                    e.setFragmentBytes_length_atIndex(values, length, i)
                }
                (Encoder::Render(e), Stage::Task) => {
                    e.setObjectBytes_length_atIndex(values, length, i)
                }
                (Encoder::Render(e), Stage::Mesh) => {
                    e.setMeshBytes_length_atIndex(values, length, i)
                }
                (Encoder::Compute(e), Stage::Compute) => {
                    e.setBytes_length_atIndex(values, length, i)
                }
                _ => unreachable!("values for a shader of another pass"),
            }
        }
    }
}

impl Drop for Player<'_> {
    fn drop(&mut self) {
        self.close();
    }
}

fn viewport(e: &ProtocolObject<dyn MTLRenderCommandEncoder>, v: [f32; 6]) {
    e.setViewport(MTLViewport {
        originX: v[0] as _,
        originY: v[1] as _,
        width: v[2] as _,
        height: v[3] as _,
        znear: v[4] as _,
        zfar: v[5] as _,
    });
}

fn scissor(e: &ProtocolObject<dyn MTLRenderCommandEncoder>, r: [u32; 4]) {
    e.setScissorRect(MTLScissorRect {
        x: r[0] as _,
        y: r[1] as _,
        width: r[2] as _,
        height: r[3] as _,
    });
}

unsafe fn draw(
    e: &ProtocolObject<dyn MTLRenderCommandEncoder>,
    pipeline: &mut usize,
    raster: &mut Option<Raster>,
    depth_stencil: &mut Option<(usize, [f32; 3])>,
    op: &Op,
) {
    match *op {
        Op::RenderPipeline(state) => {
            if changes(Some(pipeline), address(Some(state))) {
                e.setRenderPipelineState(unsafe { state.as_ref() });
            }
        }
        Op::Raster(new) => {
            if changes(Some(raster), Some(new)) {
                e.setFrontFacingWinding(new.winding);
                e.setCullMode(new.cull);
                e.setTriangleFillMode(new.fill);
                if let Some(clip) = new.clip {
                    e.setDepthClipMode(clip);
                }
            }
        }
        Op::DepthStencil { state, bias } => {
            if changes(Some(depth_stencil), Some((address(Some(state)), bias))) {
                e.setDepthStencilState(Some(unsafe { state.as_ref() }));
                e.setDepthBias_slopeScale_clamp(bias[0], bias[1], bias[2]);
            }
        }
        Op::Viewport(v) => viewport(e, v),
        Op::Scissor(r) => scissor(e, r),
        Op::Stencil(value) => e.setStencilFrontReferenceValue_backReferenceValue(value, value),
        Op::Blend(c) => e.setBlendColorRed_green_blue_alpha(c[0], c[1], c[2], c[3]),
        Op::Visibility { mode, offset } => e.setVisibilityResultMode_offset(mode, offset),
        Op::TaskMemory { length, index } => unsafe {
            e.setObjectThreadgroupMemoryLength_atIndex(length as usize, index as usize)
        },
        Op::Draw {
            primitive,
            first,
            count,
            instances,
            base_instance,
        } => {
            let primitive = MTLPrimitiveType(primitive as _);
            let (first, count) = (first as usize, count as usize);
            unsafe {
                if base_instance != 0 {
                    e.drawPrimitives_vertexStart_vertexCount_instanceCount_baseInstance(
                        primitive,
                        first,
                        count,
                        instances as usize,
                        base_instance as usize,
                    )
                } else if instances != 1 {
                    e.drawPrimitives_vertexStart_vertexCount_instanceCount(
                        primitive,
                        first,
                        count,
                        instances as usize,
                    )
                } else {
                    e.drawPrimitives_vertexStart_vertexCount(primitive, first, count)
                }
            }
        }
        Op::DrawIndexed {
            primitive,
            index_type,
            count,
            base_vertex,
            instances,
            base_instance,
            buffer,
            offset,
        } => {
            let primitive = MTLPrimitiveType(primitive as _);
            let index_type = MTLIndexType(index_type as _);
            let count = count as usize;
            unsafe {
                let buffer = buffer.as_ref();
                if base_vertex != 0 || base_instance != 0 {
                    e.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset_instanceCount_baseVertex_baseInstance(
                        primitive,
                        count,
                        index_type,
                        buffer,
                        offset,
                        instances as usize,
                        base_vertex as isize,
                        base_instance as usize,
                    )
                } else if instances != 1 {
                    e.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset_instanceCount(
                        primitive,
                        count,
                        index_type,
                        buffer,
                        offset,
                        instances as usize,
                    )
                } else {
                    e.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset(
                        primitive, count, index_type, buffer, offset,
                    )
                }
            }
        }
        Op::DrawIndirect {
            primitive,
            times,
            buffer,
            offset,
        } => {
            for i in 0..times as usize {
                unsafe {
                    e.drawPrimitives_indirectBuffer_indirectBufferOffset(
                        MTLPrimitiveType(primitive as _),
                        buffer.as_ref(),
                        offset + i * size_of::<wgt::DrawIndirectArgs>(),
                    )
                };
            }
        }
        Op::DrawIndexedIndirect {
            primitive,
            index_type,
            times,
            indices,
            indices_offset,
            buffer,
            offset,
        } => {
            for i in 0..times as usize {
                unsafe {
                    e.drawIndexedPrimitives_indexType_indexBuffer_indexBufferOffset_indirectBuffer_indirectBufferOffset(
                        MTLPrimitiveType(primitive as _),
                        MTLIndexType(index_type as _),
                        indices.as_ref(),
                        indices_offset,
                        buffer.as_ref(),
                        offset + i * size_of::<wgt::DrawIndexedIndirectArgs>(),
                    )
                };
            }
        }
        Op::DrawMesh { count, task, mesh } => e
            .drawMeshThreadgroups_threadsPerObjectThreadgroup_threadsPerMeshThreadgroup(
                big(count),
                big(task),
                big(mesh),
            ),
        Op::DrawMeshIndirect {
            times,
            buffer,
            offset,
            task,
            mesh,
        } => {
            for i in 0..times as usize {
                unsafe {
                    e.drawMeshThreadgroupsWithIndirectBuffer_indirectBufferOffset_threadsPerObjectThreadgroup_threadsPerMeshThreadgroup(
                        buffer.as_ref(),
                        offset + i * size_of::<wgt::DispatchIndirectArgs>(),
                        big(task),
                        big(mesh),
                    )
                };
            }
        }
        _ => unreachable!("not a render command"),
    }
}

unsafe fn compute(e: &ProtocolObject<dyn MTLComputeCommandEncoder>, pipeline: &mut usize, op: &Op) {
    match *op {
        Op::ComputePipeline(state) => {
            if changes(Some(pipeline), address(Some(state))) {
                e.setComputePipelineState(unsafe { state.as_ref() });
            }
        }
        Op::GroupMemory { length, index } => unsafe {
            e.setThreadgroupMemoryLength_atIndex(length as usize, index as usize)
        },
        Op::Dispatch { count, group } => {
            e.dispatchThreadgroups_threadsPerThreadgroup(big(count), big(group))
        }
        Op::DispatchIndirect {
            buffer,
            offset,
            group,
        } => unsafe {
            e.dispatchThreadgroupsWithIndirectBuffer_indirectBufferOffset_threadsPerThreadgroup(
                buffer.as_ref(),
                offset,
                big(group),
            )
        },
        _ => unreachable!("not a compute command"),
    }
}

unsafe fn copy(e: &ProtocolObject<dyn MTLBlitCommandEncoder>, op: &Op) {
    match op {
        Op::Fill {
            buffer,
            start,
            length,
            value,
        } => e.fillBuffer_range_value(buffer, NSRange::new(*start, *length), *value),
        Op::CopyBuffer {
            from,
            from_offset,
            to,
            to_offset,
            size,
        } => unsafe {
            e.copyFromBuffer_sourceOffset_toBuffer_destinationOffset_size(
                from,
                *from_offset,
                to,
                *to_offset,
                *size,
            )
        },
        Op::CopyTexture(c) => unsafe {
            e.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toTexture_destinationSlice_destinationLevel_destinationOrigin(
                &c.from,
                c.from_slice,
                c.from_level,
                c.from_origin,
                c.size,
                &c.to,
                c.to_slice,
                c.to_level,
                c.to_origin,
            )
        },
        Op::Upload(c) => unsafe {
            e.copyFromBuffer_sourceOffset_sourceBytesPerRow_sourceBytesPerImage_sourceSize_toTexture_destinationSlice_destinationLevel_destinationOrigin_options(
                &c.buffer,
                c.offset,
                c.bytes_per_row,
                c.bytes_per_image,
                c.size,
                &c.texture,
                c.slice,
                c.level,
                c.origin,
                c.options,
            )
        },
        Op::Download(c) => unsafe {
            e.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toBuffer_destinationOffset_destinationBytesPerRow_destinationBytesPerImage_options(
                &c.texture,
                c.slice,
                c.level,
                c.origin,
                c.size,
                &c.buffer,
                c.offset,
                c.bytes_per_row,
                c.bytes_per_image,
                c.options,
            )
        },
        Op::ResolveCounters(c) => unsafe {
            e.resolveCounters_inRange_destinationBuffer_destinationOffset(
                &c.counters,
                c.range,
                &c.to,
                c.offset,
            )
        },
        _ => unreachable!("not a copy"),
    }
}

unsafe fn structure(e: &ProtocolObject<dyn MTLAccelerationStructureCommandEncoder>, op: &Op) {
    match op {
        Op::CopyStructure {
            from,
            to,
            compact: true,
        } => e.copyAndCompactAccelerationStructure_toAccelerationStructure(from, to),
        Op::CopyStructure { from, to, .. } => unsafe {
            e.copyAccelerationStructure_toAccelerationStructure(from, to)
        },
        Op::BuildStructure(b) => match &b.from {
            None => e.buildAccelerationStructure_descriptor_scratchBuffer_scratchBufferOffset(
                &b.to,
                &b.descriptor,
                &b.scratch,
                b.scratch_offset,
            ),
            Some(from) => unsafe {
                e.refitAccelerationStructure_descriptor_destination_scratchBuffer_scratchBufferOffset(
                    from,
                    &b.descriptor,
                    Some(&b.to),
                    Some(&b.scratch),
                    b.scratch_offset,
                )
            },
        },
        Op::StructureSize {
            structure,
            buffer,
            offset,
        } => e.writeCompactedAccelerationStructureSize_toBuffer_offset(structure, buffer, *offset),
        _ => unreachable!("not an acceleration structure"),
    }
}
