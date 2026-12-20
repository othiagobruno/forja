//! (Forja) What the driver compiled, kept in a file from one run of the program to the next.
//!
//! On the Mac, on the iPhone and on most computers the system or the driver does this by itself. On Android nobody does it
//! for Vulkan: each time a game opens, the driver compiles every pipeline from the start, and each object waits for its own
//! to appear.
//!
//! Every pipeline that does not name a cache uses the one here. Some seconds after the last new pipeline, another thread
//! writes it to the file and takes it out of the memory; the next pipeline that somebody asks for reads the file again. On
//! Android the file is in the `code_cache` of the app, which the system empties when the app or the system is updated. On
//! other systems there is a file only if `WGPU_SAVED_PIPELINES` says which one.

use alloc::sync::Arc;
use core::time::Duration;
use std::{fs, path::PathBuf, thread, time::Instant};

use ash::vk;
use parking_lot::Mutex;

/// How long without a new pipeline until the file is written.
const QUIET: Duration = Duration::from_secs(5);
/// A file this big is not used: it starts again.
const MOST: usize = 128 << 20;
/// Before what the driver gave: which card and driver, how many bytes, and their sum.
const HEAD: usize = 32;

pub(super) struct Saved {
    device: ash::Device,
    card: [u32; 3],
    /// Where it is, and how many bytes of the driver it has. Whoever reads or writes the file holds this, always taken
    /// before `open`.
    file: Mutex<(PathBuf, usize)>,
    open: Mutex<Open>,
}

#[derive(Default)]
struct Open {
    cache: Option<Arc<Cache>>,
    /// When the last pipeline was made with it.
    last: Option<Instant>,
}

struct Cache {
    device: ash::Device,
    raw: vk::PipelineCache,
}

impl Drop for Cache {
    fn drop(&mut self) {
        unsafe { self.device.destroy_pipeline_cache(self.raw, None) };
    }
}

/// The cache, while a pipeline is being made with it.
pub(super) struct Using<'a> {
    saved: &'a Saved,
    cache: Arc<Cache>,
}

impl Using<'_> {
    pub(super) fn raw(&self) -> vk::PipelineCache {
        self.cache.raw
    }
}

impl Drop for Using<'_> {
    fn drop(&mut self) {
        self.saved.open.lock().last = Some(Instant::now());
    }
}

impl Saved {
    pub(super) fn new(device: &ash::Device, card: &vk::PhysicalDeviceProperties) -> Option<Self> {
        Some(Self {
            device: device.clone(),
            card: [card.vendor_id, card.device_id, card.driver_version],
            file: Mutex::new((place()?, 0)),
            open: Mutex::default(),
        })
    }

    pub(super) fn using(&self) -> Option<Using<'_>> {
        let ready = self.open.lock().cache.clone();
        let cache = ready.or_else(|| {
            let mut file = self.file.lock();
            let mut open = self.open.lock();
            if open.cache.is_none() {
                open.cache = self.read(&mut file).map(Arc::new);
            }
            open.cache.clone()
        })?;
        Some(Using { saved: self, cache })
    }

    fn read(&self, file: &mut (PathBuf, usize)) -> Option<Cache> {
        let bytes = fs::read(&file.0).ok();
        let make = |data: &[u8]| {
            let info = vk::PipelineCacheCreateInfo::default().initial_data(data);
            unsafe { self.device.create_pipeline_cache(&info, None) }.ok()
        };
        let old = bytes
            .as_deref()
            .and_then(|bytes| check(bytes, self.card))
            .and_then(|data| Some((make(data)?, data.len())));
        let (raw, size) = match old {
            Some(old) => old,
            None => (make(&[])?, 0),
        };
        file.1 = size;
        log::info!("Pipelines of the last time: {} KB", size / 1024);
        Some(Cache {
            device: self.device.clone(),
            raw,
        })
    }

    /// Answers true once, some seconds after the last new pipeline.
    fn rests(&self) -> bool {
        let mut open = self.open.lock();
        let alone = matches!(open.cache, Some(ref cache) if Arc::strong_count(cache) == 1);
        let quiet = matches!(open.last, Some(last) if last.elapsed() >= QUIET);
        if alone && quiet {
            open.last = None;
        }
        alone && quiet
    }

    /// Writes what is new, and gives the memory back.
    fn close(&self) {
        let mut file = self.file.lock();
        let Some(cache) = self.open.lock().cache.take() else {
            return;
        };
        let data = unsafe { self.device.get_pipeline_cache_data(cache.raw) };
        drop(cache);
        let Ok(data) = data else { return };
        if data.len() == file.1 {
            return;
        }
        // All or nothing: a program that closes in the middle leaves the old file.
        let new = file.0.with_extension("new");
        let done = fs::write(&new, [&head(&data, self.card)[..], &data].concat())
            .and_then(|()| fs::rename(&new, &file.0));
        match done {
            Ok(()) => {
                file.1 = data.len();
                log::info!("Pipelines for the next time: {} KB", data.len() / 1024);
            }
            Err(error) => log::warn!("The pipelines were not saved in {}: {error}", new.display()),
        }
    }
}

/// Called for each submit: some seconds after the last new pipeline, another thread writes the file.
pub(super) fn keep(device: &Arc<super::DeviceShared>) {
    if !matches!(device.saved, Some(ref saved) if saved.rests()) {
        return;
    }
    let device = Arc::clone(device);
    let work = move || {
        if let Some(ref saved) = device.saved {
            saved.close();
        }
    };
    let _ = thread::Builder::new().name("pipelines".into()).spawn(work);
}

fn place() -> Option<PathBuf> {
    if let Some(file) = std::env::var_os("WGPU_SAVED_PIPELINES") {
        return Some(file.into());
    }
    #[cfg(target_os = "android")]
    {
        let process = fs::read("/proc/self/cmdline").ok()?;
        let folder = folder(&process, unsafe { libc::getuid() })?;
        folder.is_dir().then(|| folder.join("pipelines.bin"))
    }
    #[cfg(not(target_os = "android"))]
    None
}

/// The process has the name of the app, and each person who uses the phone has 100,000 numbers for their apps.
#[cfg(any(test, target_os = "android"))]
fn folder(process: &[u8], number: u32) -> Option<PathBuf> {
    let name = process.split(|b| matches!(b, 0 | b':')).next()?;
    let name = core::str::from_utf8(name).ok()?;
    let app = !name.is_empty() && !name.contains('/');
    app.then(|| std::format!("/data/user/{}/{name}/code_cache", number / 100_000).into())
}

fn head(data: &[u8], card: [u32; 3]) -> [u8; HEAD] {
    let mut head = [0; HEAD];
    head[..4].copy_from_slice(b"pipe");
    for (n, place) in card.into_iter().zip([4, 8, 12]) {
        head[place..place + 4].copy_from_slice(&n.to_le_bytes());
    }
    head[16..24].copy_from_slice(&(data.len() as u64).to_le_bytes());
    head[24..].copy_from_slice(&sum(data).to_le_bytes());
    head
}

/// What the driver gave, if the file is whole and comes from the same card and driver.
fn check(bytes: &[u8], card: [u32; 3]) -> Option<&[u8]> {
    if bytes.len() < HEAD || bytes.len() > MOST {
        return None;
    }
    let (first, data) = bytes.split_at(HEAD);
    (first == head(data, card)).then_some(data)
}

fn sum(data: &[u8]) -> u64 {
    let words = data.chunks(8).map(|chunk| {
        let mut word = [0; 8];
        word[..chunk.len()].copy_from_slice(chunk);
        u64::from_le_bytes(word)
    });
    words.fold(0, |sum: u64, word| {
        (sum.rotate_left(5) ^ word).wrapping_mul(0x517c_c1b7_2722_0a95)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;

    #[test]
    fn only_a_whole_file_of_the_same_card_is_used() {
        let card = [0x13b5, 0x9080, 7];
        let data: Vec<u8> = (0..1_003u32).map(|n| (n * 7) as u8).collect();
        let file = [&head(&data, card)[..], &data].concat();
        assert_eq!(check(&file, card), Some(&data[..]));
        assert_eq!(check(&file, [0x13b5, 0x9080, 8]), None, "another driver");
        assert_eq!(check(&file[..900], card), None, "cut");
        assert_eq!(check(&[], card), None);
        for at in [0, 5, 20, 30, 40, 1_034] {
            let mut wrong = file.clone();
            wrong[at] ^= 1;
            assert_eq!(check(&wrong, card), None, "byte {at}");
        }
    }

    #[test]
    fn the_folder_is_the_one_of_the_app() {
        let at = |process: &[u8], number| folder(process, number).map(|p| p.display().to_string());
        let own = Some("/data/user/0/com.example.game/code_cache".into());
        assert_eq!(at(b"com.example.game\0", 10_234), own);
        assert_eq!(at(b"com.example.game:render\0", 10_234), own);
        let other = Some("/data/user/10/com.example.game/code_cache".into());
        assert_eq!(at(b"com.example.game\0\0\0", 1_010_234), other, "second person of the phone");
        assert_eq!(at(b"/system/bin/app_process64\0-Xzygote", 0), None);
        assert_eq!(at(b"", 10_234), None);
    }
}
