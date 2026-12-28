//! What this device is: memory, processors and the name of the graphics card, and the quality that fits it. A script reads it with
//! `device_info()`.
//!
//! A phone used to open on medium, whatever it was. The weak ones now open on low. It is only the start: the quality that the game
//! asks for (`set_quality`) comes first, now and in the next openings.
//!
//! The rule never says high: a phone that can hold it gets hot, and that is a choice for the player.
//!
//! To see a game like that on a computer: `"device": {"memory_mb": 3700, "cores": 8, "gpu": "Mali-G52"}` in the plan of a run.
//!
//! LEVE: read once, when the game opens.
use crate::{core::{PhoneLike, PhoneSystem, Quality}, *};
use bevy::render::renderer::RenderAdapterInfo;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind { #[default] Computer, Android, Apple }

/// android, ios, macos, windows, linux or web.
fn platform() -> &'static str { if cfg!(target_arch = "wasm32") { "web" } else { std::env::consts::OS } }

#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct Hardware {
    pub kind: Kind,
    pub platform: String,
    /// Name that the maker gives, such as "SM-A155M" or "iPhone12,1"; empty = unknown.
    pub model: String,
    /// Memory of the device, in MB; 0 = unknown.
    pub memory_mb: u32,
    pub cores: u32,
    /// Name that the driver gives, such as "Adreno (TM) 640"; empty = unknown.
    pub gpu: String,
    /// What draws: vulkan, metal, dx12, gl or webgpu; empty = this run has no graphics card.
    pub api: String,
}
impl From<PhoneLike> for Hardware {
    fn from(p: PhoneLike) -> Self { Self { kind: if p.platform == PhoneSystem::Ios { Kind::Apple } else { Kind::Android }, platform: if p.platform == PhoneSystem::Ios { "ios" } else { "android" }.into(), model: p.model, memory_mb: p.memory_mb, cores: p.cores, gpu: p.gpu, api: if p.platform == PhoneSystem::Ios { "metal" } else { "vulkan" }.into() } }
}
impl Hardware {
    fn read(world: &World) -> Self {
        let kind = if cfg!(target_os = "android") { Kind::Android } else if cfg!(target_os = "ios") { Kind::Apple } else { Kind::Computer };
        let card = world.get_resource::<RenderAdapterInfo>();
        Self { kind, platform: platform().into(), model: model().unwrap_or_default(), memory_mb: memory_mb().unwrap_or(0), cores: std::thread::available_parallelism().map_or(0, |n| n.get() as u32),
            gpu: card.map(|i| i.name.clone()).unwrap_or_default(), api: card.map(|i| i.backend.to_str().into()).unwrap_or_default() }
    }
    pub fn phone(&self) -> bool { self.kind != Kind::Computer }

    /// The quality that a game opens with here when nobody chose one.
    pub fn quality(&self) -> Quality {
        let good = match self.kind {
            Kind::Computer => return Quality::High,
            // The system counts a bit less than what is on the box: a phone of 6 GB says about 5,600 MB, and one of 4 GB about 3,700.
            Kind::Android => !(1..5000).contains(&self.memory_mb) && !(1..6).contains(&self.cores) && android_gpu(&self.gpu, self.memory_mb),
            // iPhone X (A11) and older. An unknown name is a newer one.
            Kind::Apple => number(&self.gpu, "Apple A").is_none_or(|n| n >= 12),
        };
        if good { Quality::Medium } else { Quality::Low }
    }
}

/// The digits right after `before`. Spaces and dashes between them do not matter.
fn number(name: &str, before: &str) -> Option<u32> {
    let rest = name.split_once(before)?.1.trim_start_matches([' ', '-']);
    rest[..rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len())].parse().ok()
}

/// This Android graphics card is strong enough for medium.
fn android_gpu(name: &str, memory_mb: u32) -> bool {
    let n = name.to_ascii_lowercase().replace("(tm)", "");
    if let Some(n) = number(&n, "adreno") { return n >= 640; }
    if n.contains("immortalis") || n.contains("xclipse") { return true; }
    if n.contains("mali") {
        // Two digits up to G78, then three: G310 and G510 are the small ones. The newest is G1.
        return match number(&n, "mali-g") {
            Some(68) => memory_mb >= 7000,
            Some(n @ 10..=99) => n >= 76,
            Some(n @ 100..) => n >= 610,
            Some(_) => true,
            None => false,
        };
    }
    if n.contains("powervr") { return false; }
    // A name that nobody knows: the memory says how strong the phone is.
    memory_mb >= 7000
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
unsafe extern "C" { fn sysctlbyname(name: *const std::ffi::c_char, old: *mut std::ffi::c_void, len: *mut usize, new: *mut std::ffi::c_void, new_len: usize) -> i32; }

/// Which device it is.
fn model() -> Option<String> {
    #[cfg(target_os = "android")]
    {
        unsafe extern "C" { fn __system_property_get(name: *const std::ffi::c_char, value: *mut std::ffi::c_char) -> i32; }
        // PROP_VALUE_MAX = 92.
        let mut text = [0u8; 92];
        // SAFETY: the system writes at most 92 bytes, with a zero at the end, and answers how many are the text.
        let n = unsafe { __system_property_get(c"ro.product.model".as_ptr(), text.as_mut_ptr().cast()) };
        (n > 0).then(|| String::from_utf8_lossy(&text[..(n as usize).min(91)]).into_owned())
    }
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    {
        let name = if cfg!(target_os = "ios") { c"hw.machine" } else { c"hw.model" };
        let (mut text, mut len) = ([0u8; 64], 64usize);
        // SAFETY: the system writes at most `len` bytes, the size of `text`, and nothing is written to the system.
        let r = unsafe { sysctlbyname(name.as_ptr(), text.as_mut_ptr().cast(), &mut len, std::ptr::null_mut(), 0) };
        (r == 0).then(|| String::from_utf8_lossy(&text[..len.min(64)]).trim_end_matches('\0').to_string())
    }
    #[cfg(not(any(target_os = "android", target_os = "macos", target_os = "ios")))]
    { None }
}

/// Memory of the whole device.
fn memory_mb() -> Option<u32> {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    { total_kb(&std::fs::read_to_string("/proc/meminfo").ok()?).map(|kb| (kb / 1024) as u32) }
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    {
        let (mut bytes, mut len) = (0u64, size_of::<u64>());
        // SAFETY: `bytes` has the `len` bytes that this name answers with, and nothing is written to the system.
        let r = unsafe { sysctlbyname(c"hw.memsize".as_ptr(), (&raw mut bytes).cast(), &mut len, std::ptr::null_mut(), 0) };
        (r == 0).then_some((bytes / (1024 * 1024)) as u32)
    }
    #[cfg(not(any(target_os = "linux", target_os = "android", target_os = "macos", target_os = "ios")))]
    { None }
}
/// `MemTotal` of /proc/meminfo.
#[cfg(any(target_os = "linux", target_os = "android", test))]
fn total_kb(text: &str) -> Option<u64> { text.lines().find_map(|l| l.strip_prefix("MemTotal:"))?.split_whitespace().next()?.parse().ok() }

/// When the game opens, before the first scene. A run that acts like a phone has already said which one.
pub(crate) fn read(world: &mut World) {
    let h = world.get_resource::<Hardware>().cloned().unwrap_or_else(|| Hardware::read(world));
    if world.contains_resource::<script::Scripts>() { script::with(world, |s| s.hardware = h.clone()); }
    world.insert_resource(h);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn android(memory_mb: u32, cores: u32, gpu: &str) -> Quality { Hardware { kind: Kind::Android, memory_mb, cores, gpu: gpu.into(), ..default() }.quality() }

    #[test]
    fn each_phone_opens_with_what_it_holds() {
        use Quality::{High, Low, Medium};
        for gpu in ["Adreno (TM) 640", "Adreno (TM) 730", "Adreno (TM) 830", "Mali-G76", "Mali-G78 MC14", "Mali-G610 MC6", "Mali-G715-Immortalis MC11", "Mali-G1-Ultra MC12", "Samsung Xclipse 920", "a new one"] {
            assert_eq!(android(7500, 8, gpu), Medium, "{gpu}");
        }
        for gpu in ["Adreno (TM) 506", "Adreno (TM) 610", "Adreno (TM) 619", "Mali-G52 MC2", "Mali-G57", "Mali-G310", "Mali-G510", "Mali-T830", "PowerVR Rogue GE8320"] {
            assert_eq!(android(7500, 8, gpu), Low, "{gpu}");
        }
        assert_eq!((android(5600, 8, "Mali-G68"), android(7500, 8, "Mali-G68")), (Low, Medium));
        assert_eq!(android(5600, 8, "a new one"), Low);
        // Little memory or few processors, with a good card.
        assert_eq!((android(3700, 8, "Adreno (TM) 640"), android(7500, 4, "Adreno (TM) 640")), (Low, Low));
        // What the system does not say does not count against the phone.
        assert_eq!(android(0, 0, "Adreno (TM) 640"), Medium);
        let apple = |gpu: &str| Hardware { kind: Kind::Apple, gpu: gpu.into(), ..default() }.quality();
        assert_eq!((apple("Apple A11 GPU"), apple("Apple A12 GPU"), apple("Apple A18 Pro GPU"), apple("Apple M2")), (Low, Medium, Medium, Medium));
        assert_eq!(Hardware::default().quality(), High);
    }

    #[test]
    fn memory_of_the_device() {
        if cfg!(target_os = "macos") { assert!(model().unwrap().contains("Mac"), "{:?}", model()); }
        assert_eq!(total_kb("MemTotal:        3792840 kB\nMemFree:  98 kB\n"), Some(3792840));
        if cfg!(any(target_os = "macos", target_os = "linux")) { assert!(memory_mb().unwrap() > 1000); }
    }
}
