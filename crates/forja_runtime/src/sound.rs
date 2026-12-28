//! Som do jogo: um misturador so para tudo que toca. Cada som tem volume, tom, abafamento e lugar proprios, mudados com o
//! jogo rodando sem estalo (todo valor anda em rampa). Efeito curto fica na memoria ja decodificado e serve a todas as
//! copias; som longo e musica sao lidos do arquivo aos poucos, numa thread. Quem esta longe ou sobra do limite de vozes so
//! anda no tempo, sem ser somado. Parado, o misturador dorme. No `forja run` o mesmo misturador roda sem caixa de som, no
//! relogio do video: o script le posicao e nivel de verdade, e o video sai com o som certo.
use crate::*;
use bevy::audio::{AddAudioSource, AudioPlayer, AudioPlugin, AudioSink, AudioSinkPlayback, ChannelCount, Decodable, PlaybackSettings, Sample, SampleRate, Source};
use std::{collections::{BTreeMap, VecDeque}, io::{BufReader, Read, Seek}, path::PathBuf,
    sync::{Arc, Mutex, atomic::{AtomicBool, AtomicU32, Ordering::Relaxed}, mpsc::{Receiver, Sender, SyncSender, TryRecvError, channel, sync_channel}}, time::{Duration, SystemTime}};
use bevy::platform::time::Instant;

/// Amostras por segundo da mistura: a mesma do iPhone e de quase todo Android e Mac.
const RATE: u32 = 48_000;
/// Os parametros andam a cada tantas amostras; entre elas o ganho e reto, sem degrau.
const STEP: usize = 64;
const BLOCK: usize = 512;
/// Vozes somadas ao mesmo tempo. As mais baixas alem disso ficam mudas e seguem andando.
const VOICES: usize = 32;
/// Acima disto o som e lido do arquivo aos poucos, em segundos.
const SHORT: f32 = 12.0;
/// Memoria dos efeitos ja decodificados que ninguem esta tocando.
const CACHE: usize = 24 << 20;
const SAVED: &str = "_volumes";

/// Pasta de onde os sons sao lidos. Sem isto e sem DiskRoot: a pasta assets do app.
#[derive(Resource, Clone)]
pub struct SoundRoot(pub PathBuf);
/// Silenciar o jogo so no editor (alto-falante, como o "Mute Audio" do Unity). Fica por cima do volume que o script pediu e
/// nao muda o projeto. O editor liga com `world.insert_resource(Mute(true))`.
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub struct Mute(pub bool);

/// Como um som toca.
#[derive(Clone, Debug)]
pub struct Spec { pub path: String, pub volume: f32, pub pitch: f32, pub looped: bool, pub channel: String, pub place: Place, pub near: f32, pub far: f32, pub falloff: f32, pub muffle: f32, pub far_muffle: f32, pub bpm: Option<f32>, pub fade: f32, pub start: f32,
    /// Doppler (0 = none, 1 = as in real life) and how much goes into the echo of the place (None = all with a place)
    pub doppler: f32, pub reverb: Option<f32> }
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Place { #[default] Everywhere, Object(Entity), Point(Vec3) }
impl Spec {
    pub fn new(path: &str) -> Spec { Spec { path: path.into(), volume: 1.0, pitch: 1.0, looped: false, channel: "effects".into(), place: Place::Everywhere, near: 1.0, far: 0.0, falloff: 1.0, muffle: 0.0, far_muffle: 0.0, bpm: None, fade: 0.0, start: 0.0, doppler: 0.0, reverb: None } }
    fn patch(&mut self, c: &Change) {
        self.volume = c.volume.unwrap_or(self.volume);
        self.pitch = c.pitch.unwrap_or(self.pitch);
        self.muffle = c.muffle.unwrap_or(self.muffle);
    }
    pub fn of(a: &core::Audio, e: Entity) -> Spec {
        Spec { path: a.path.clone(), volume: a.volume, pitch: a.pitch, looped: a.looped, channel: channel_name(&a.channel), place: Place::Object(e), near: a.near, far: a.far, falloff: a.falloff, muffle: 0.0, far_muffle: a.far_muffle, bpm: a.bpm, fade: a.fade_in, start: 0.0, doppler: a.doppler, reverb: a.reverb }
    }
}
/// Mudanca num som que ja toca; None = fica como esta.
#[derive(Clone, Copy, Debug, Default)]
pub struct Change { pub volume: Option<f32>, pub pitch: Option<f32>, pub muffle: Option<f32>, pub paused: Option<bool>, pub secs: f32 }
/// Nome do canal, com os apelidos em portugues.
pub fn channel_name(n: &str) -> String {
    match n.trim().to_lowercase().as_str() { "" | "efeitos" | "efeito" => "effects".into(), "musica" | "música" => "music".into(), "voz" | "vozes" => "voice".into(), "geral" | "tudo" => "master".into(), x => x.into() }
}

// ---------------------------------------------------------------- arquivo

trait File: Read + Seek + Send + Sync {}
impl<T: Read + Seek + Send + Sync> File for T {}
/// De onde os arquivos saem: a pasta do projeto ou, no Android, o pacote do app.
#[derive(Clone)]
struct Disk(Option<PathBuf>);
impl Disk {
    fn of(world: &World) -> Disk {
        if let Some(r) = world.get_resource::<DiskRoot>() { return Disk(Some(r.0.clone())); }
        if let Some(r) = world.get_resource::<SoundRoot>() { return Disk(Some(r.0.clone())); }
        // Android: o pacote do app. Web: os sons baixados no comeco (sound_web.rs).
        #[cfg(any(target_os = "android", target_arch = "wasm32"))]
        { Disk(None) }
        #[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
        { Disk(Some(bevy::asset::io::file::FileAssetReader::get_base_path().join("assets"))) }
    }
    fn open(&self, path: &str) -> Result<Box<dyn File>, String> {
        match &self.0 {
            // iPhone: a sound of a downloaded pack is outside the app (packs.rs).
            Some(root) => std::fs::File::open(match crate::packs::find(path) { Some(f) => f, None => core::ops::inside(root, path)? }).map(|f| Box::new(BufReader::with_capacity(32 << 10, f)) as Box<dyn File>).map_err(|_| format!("sound '{path}' doesn't exist")),
            #[cfg(target_os = "android")]
            None => {
                // Musica num pacote baixado (fast_follow, on_demand) mora fora do APK (packs.rs).
                if let Some(f) = crate::packs::find(path) {
                    return std::fs::File::open(f).map(|f| Box::new(BufReader::with_capacity(32 << 10, f)) as Box<dyn File>).map_err(|_| format!("sound '{path}' doesn't exist"));
                }
                let name = std::ffi::CString::new(path).map_err(|e| e.to_string())?;
                let mut a = bevy::android::ANDROID_APP.get().and_then(|a| a.asset_manager().open(&name)).ok_or_else(|| format!("sound '{path}' doesn't exist"))?;
                // Som fica sem compactar no APK: le direto de la. Compactado, so da para ler inteiro.
                if let Ok(d) = a.open_file_descriptor() {
                    let mut r = Range { file: std::fs::File::from(d.fd), from: d.offset as u64, size: d.size as u64, at: 0 };
                    r.rewind().map_err(|e| e.to_string())?;
                    return Ok(Box::new(BufReader::with_capacity(32 << 10, r)));
                }
                let mut all = vec![];
                a.read_to_end(&mut all).map_err(|e| e.to_string())?;
                Ok(Box::new(std::io::Cursor::new(all)))
            }
            #[cfg(target_arch = "wasm32")]
            None => web::get(path).map(|b| Box::new(std::io::Cursor::new(b)) as Box<dyn File>).ok_or_else(|| format!("sound '{path}' doesn't exist or hasn't downloaded yet")),
            #[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
            None => Err(format!("sound '{path}' doesn't exist")),
        }
    }
    /// Quando o arquivo mudou: o som salvo de novo toca na versao nova.
    fn stamp(&self, path: &str) -> Option<SystemTime> { self.0.as_ref().and_then(|r| std::fs::metadata(r.join(path)).ok()?.modified().ok()) }
}
/// Pedaco de um arquivo: o som dentro do APK.
#[cfg(any(target_os = "android", test))]
struct Range { file: std::fs::File, from: u64, size: u64, at: u64 }
#[cfg(any(target_os = "android", test))]
impl Read for Range {
    fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
        let n = b.len().min((self.size - self.at.min(self.size)) as usize);
        let n = self.file.read(&mut b[..n])?;
        self.at += n as u64;
        Ok(n)
    }
}
#[cfg(any(target_os = "android", test))]
impl Seek for Range {
    fn seek(&mut self, p: std::io::SeekFrom) -> std::io::Result<u64> {
        use std::io::SeekFrom::*;
        let to = match p { Start(x) => x as i64, End(x) => self.size as i64 + x, Current(x) => self.at as i64 + x };
        if to < 0 { return Err(std::io::ErrorKind::InvalidInput.into()); }
        self.at = to as u64;
        self.file.seek(Start(self.from + self.at))?;
        Ok(self.at)
    }
}

enum Decoder { Ogg(Box<lewton::inside_ogg::OggStreamReader<Box<dyn File>>>), Wav(hound::WavReader<Box<dyn File>>) }
/// Trecho decodificado: 1 ou 2 canais intercalados.
struct Pcm { data: Vec<i16>, channels: usize, rate: u32 }
impl Decoder {
    fn open(disk: &Disk, path: &str) -> Result<Decoder, String> {
        let f = disk.open(path)?;
        let bad = |e: String| format!("sound '{path}' didn't open ({e}); use .ogg (Vorbis) or .wav");
        match path.rsplit('.').next().unwrap_or("").to_lowercase().as_str() {
            "ogg" | "oga" => lewton::inside_ogg::OggStreamReader::new(f).map(|d| Decoder::Ogg(Box::new(d))).map_err(|e| bad(format!("{e:?}"))),
            "wav" => hound::WavReader::new(f).map(Decoder::Wav).map_err(|e| bad(e.to_string())),
            x => Err(bad(format!("formato .{x}"))),
        }
    }
    fn rate(&self) -> u32 { match self { Decoder::Ogg(d) => d.ident_hdr.audio_sample_rate, Decoder::Wav(d) => d.spec().sample_rate }.max(1) }
    /// Batidas por minuto escritas no arquivo (etiqueta BPM do OGG).
    fn bpm(&self) -> Option<f32> { match self { Decoder::Ogg(d) => d.comment_hdr.comment_list.iter().find(|(k, _)| k.eq_ignore_ascii_case("bpm") || k.eq_ignore_ascii_case("tbpm")).and_then(|(_, v)| v.trim().parse().ok()), Decoder::Wav(_) => None } }
    fn seek(&mut self, secs: f32) {
        let at = (secs.max(0.0) * self.rate() as f32) as u64;
        if at == 0 { return; }
        match self { Decoder::Ogg(d) => { let _ = d.seek_absgp_pg(at); } Decoder::Wav(d) => { let _ = d.seek(at as u32); } }
    }
    /// Proximo trecho; None = acabou. Arquivo estragado no meio acaba ali.
    fn next(&mut self) -> Option<Pcm> {
        let rate = self.rate();
        let (data, n) = match self {
            Decoder::Ogg(d) => loop {
                let b = d.read_dec_packet_itl().ok()??;
                if !b.is_empty() { break (b, d.ident_hdr.audio_channels as usize); }
            },
            Decoder::Wav(d) => {
                let s = d.spec();
                let n = s.channels.max(1) as usize;
                let shift = s.bits_per_sample as i32 - 16;
                let data: Vec<i16> = match s.sample_format {
                    hound::SampleFormat::Float => d.samples::<f32>().take(4096 * n).map_while(Result::ok).map(|v| (v.clamp(-1.0, 1.0) * 32767.0) as i16).collect(),
                    hound::SampleFormat::Int => d.samples::<i32>().take(4096 * n).map_while(Result::ok).map(|v| if shift >= 0 { v >> shift } else { v << -shift } as i16).collect(),
                };
                if data.len() < n { return None; }
                (data, n)
            }
        };
        if n <= 2 { return Some(Pcm { data, channels: n.max(1), rate }); }
        // Som de cinema (5.1): os dois da frente.
        Some(Pcm { data: data.chunks_exact(n).flat_map(|f| [f[0], f[1]]).collect(), channels: 2, rate })
    }
}
/// Efeito curto inteiro, decodificado uma vez.
struct Clip { pcm: Pcm, bpm: Option<f32> }
impl Clip { fn bytes(&self) -> usize { self.pcm.data.len() * 2 } fn frames(&self) -> usize { self.pcm.data.len() / self.pcm.channels } }
enum Loaded { Clip(Arc<Clip>), /// Comprido demais para a memoria: le aos poucos
    Long }
fn load(disk: &Disk, path: &str) -> Result<Loaded, String> {
    let mut d = Decoder::open(disk, path)?;
    let (bpm, rate) = (d.bpm(), d.rate());
    let mut all = Pcm { data: vec![], channels: 1, rate };
    while let Some(p) = d.next() {
        all.channels = p.channels;
        all.data.extend(p.data);
        // Na Web nao ha thread para ler aos poucos: o arquivo ja esta na memoria e o som longo vira inteiro (~10 MB por
        // minuto de musica em estereo).
        if cfg!(not(target_arch = "wasm32")) && all.data.len() / all.channels > (SHORT * rate as f32) as usize { return Ok(Loaded::Long); }
    }
    if all.data.is_empty() { return Err(format!("sound '{path}' is empty")); }
    all.data.shrink_to_fit();
    Ok(Loaded::Clip(Arc::new(Clip { pcm: all, bpm })))
}
/// Trecho de um som lido aos poucos, e em que quadro do arquivo ele comeca.
struct Piece { pcm: Pcm, at: u64 }
/// Le o arquivo numa thread, sempre menos de 1 s adiantada. Termina sozinha quando o som para (o outro lado some).
fn stream(disk: &Disk, path: &str, looped: bool, start: f32) -> Result<(Receiver<Piece>, Option<f32>), String> {
    let mut d = Decoder::open(disk, path)?;
    let bpm = d.bpm();
    let (tx, rx): (SyncSender<Piece>, _) = sync_channel(8);
    let (disk, path) = (disk.clone(), path.to_string());
    d.seek(start);
    std::thread::Builder::new().name("forja-som".into()).spawn(move || {
        let mut at = (start.max(0.0) * d.rate() as f32) as u64;
        loop {
            // Junta os pacotes pequenos do OGG: menos trocas com a thread do som.
            let Some(mut p) = d.next() else {
                if !looped || at == 0 { return; }
                match Decoder::open(&disk, &path) { Ok(n) => d = n, Err(_) => return }
                at = 0;
                continue;
            };
            while p.data.len() / p.channels < 4096 { match d.next() { Some(q) if q.channels == p.channels && q.rate == p.rate => p.data.extend(q.data), Some(_) | None => break } }
            let n = (p.data.len() / p.channels) as u64;
            if tx.send(Piece { pcm: p, at }).is_err() { return; }
            at += n;
        }
    }).map_err(|e| e.to_string())?;
    Ok((rx, bpm))
}

// ---------------------------------------------------------------- misturador

/// Valor que anda ate o pedido em linha reta.
#[derive(Clone, Copy)]
struct Ramp { now: f32, to: f32, per: f32 }
impl Ramp {
    fn at(v: f32) -> Ramp { Ramp { now: v, to: v, per: 0.0 } }
    fn go(&mut self, to: f32, secs: f32) { self.to = to; self.per = (to - self.now).abs() / (secs.max(0.02) * RATE as f32); }
    fn step(&mut self, n: usize) -> f32 { let d = self.per * n as f32; self.now += (self.to - self.now).clamp(-d, d); self.now }
    fn idle(&self) -> bool { self.now == self.to }
}
/// O que o jogo le de um som que toca.
#[derive(Default)]
pub struct Status { pos: AtomicU32, level: AtomicU32, done: AtomicBool, started: AtomicBool }
impl Status {
    fn get(a: &AtomicU32) -> f32 { f32::from_bits(a.load(Relaxed)) }
    fn set(a: &AtomicU32, v: f32) { a.store(v.to_bits(), Relaxed); }
}
enum Input { Clip(Arc<Clip>), Stream { rx: Receiver<Piece>, buf: VecDeque<i16>, marks: VecDeque<(u64, u64)>, /// Quadros que ja sairam de buf
        gone: u64, channels: usize, rate: u32, ended: bool } }
struct Voice {
    id: i64, input: Input, looped: bool,
    /// Quadro do arquivo (Clip) ou da fila (Stream) que toca agora
    pos: f64,
    volume: Ramp, pitch: Ramp, muffle: Ramp, space: Ramp, pan: Ramp, fade: Ramp, hold: Ramp, cull: Ramp,
    /// Doppler: the pitch times this, by how the sound and the ear move
    shift: Ramp,
    bus: usize,
    /// How much of it goes into the echo of the place
    send: f32,
    /// Parar quando o fade chegar a zero
    ending: bool,
    low: [[f32; 2]; 2], energy: f32, status: Arc<Status>,
}
enum Order {
    Add(Box<Voice>), Change(i64, Change), Space(i64, f32, f32, f32, f32), Stop(i64, f32), Bus(usize, f32, f32), Master(f32), Pause(bool),
    /// The echo of the place where the ear is: room size, damping and volume (0 = none)
    Echo(f32, f32, f32),
}
/// Resultado geral da mistura, para o relatorio.
#[derive(Default)]
struct Meter { peak: AtomicU32, voices: AtomicU32, starved: AtomicU32, /// The echo still sounds after the last voice
    ringing: AtomicBool }
struct Mixer { rx: Receiver<Order>, voices: Vec<Voice>, buses: Vec<Ramp>, master: Ramp, pause: Ramp, meter: Arc<Meter>, /// Espera o arquivo em vez de pular (sem caixa de som)
    patient: bool, out: Vec<f32>, next: usize, gains: Vec<(f32, usize)>,
    /// The echo of the place, only while it is heard, with its room size, damping and volume, and what the voices send to it
    echo: Option<Box<Echo>>, room: Ramp, damp: Ramp, wet: Ramp, sends: Vec<f32> }

/// The echo of a place: Jezar's Freeverb (public domain), 8 combs and 4 all-passes on each side. About 110 KB, only while
/// the ear is in a `reverb_zone`.
struct Echo { combs: [[Comb; 8]; 2], passes: [[Pass; 4]; 2], /// Nothing comes in and the tail has died out
    quiet: bool }
struct Comb { buf: Vec<f32>, at: usize, store: f32 }
struct Pass { buf: Vec<f32>, at: usize }
impl Echo {
    fn new() -> Echo {
        // Freeverb's lengths at 44.1 kHz, longer at 48 kHz; the right side is 23 samples longer, so the two sides differ.
        let len = |l: usize, side: usize| (l + side * 23) * RATE as usize / 44_100;
        let combs = [0, 1].map(|s| [1116, 1188, 1277, 1356, 1422, 1491, 1557, 1617].map(|l| Comb { buf: vec![0.0; len(l, s)], at: 0, store: 0.0 }));
        let passes = [0, 1].map(|s| [556, 441, 341, 225].map(|l| Pass { buf: vec![0.0; len(l, s)], at: 0 }));
        Echo { combs, passes, quiet: true }
    }
    /// Adds the echo of `input` (one channel) to `out` (stereo), at a volume going from `wet.0` to `wet.1`.
    fn run(&mut self, input: &[f32], out: &mut [f32], wet: (f32, f32), room: f32, damp: f32) {
        let (feedback, damp) = (0.7 + 0.28 * room.clamp(0.0, 1.0), 0.4 * damp.clamp(0.0, 1.0));
        let k = 1.0 / input.len().max(1) as f32;
        let (mut sum, mut fed) = (0.0, false);
        for (i, x) in input.iter().enumerate() {
            let x = x * 0.015;
            fed |= x != 0.0;
            let mut side = [0.0f32; 2];
            for (s, v) in side.iter_mut().enumerate() {
                for c in &mut self.combs[s] { *v += c.run(x, feedback, damp); }
                for p in &mut self.passes[s] { *v = p.run(*v); }
            }
            let w = wet.0 + (wet.1 - wet.0) * i as f32 * k;
            out[i * 2] += side[0] * w;
            out[i * 2 + 1] += side[1] * w;
            sum += side[0] * side[0] + side[1] * side[1];
        }
        self.quiet = !fed && sum < 1e-9;
    }
}
impl Comb {
    fn run(&mut self, x: f32, feedback: f32, damp: f32) -> f32 {
        let y = self.buf[self.at];
        self.store = y * (1.0 - damp) + self.store * damp;
        // Numbers too small to hear are slow on some processors.
        if self.store.abs() < 1e-20 { self.store = 0.0; }
        self.buf[self.at] = x + self.store * feedback;
        self.at = if self.at + 1 == self.buf.len() { 0 } else { self.at + 1 };
        y
    }
}
impl Pass {
    fn run(&mut self, x: f32) -> f32 {
        let b = self.buf[self.at];
        self.buf[self.at] = x + b * 0.5;
        self.at = if self.at + 1 == self.buf.len() { 0 } else { self.at + 1 };
        b - x
    }
}

fn cubic(a: f32, b: f32, c: f32, d: f32, t: f32) -> f32 { b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a))) }
/// Perto do limite a onda encosta em curva, em vez de cortar e chiar.
fn soft(x: f32) -> f32 { let a = x.abs(); if a <= 0.85 { x } else { x.signum() * (0.85 + 0.15 * ((a - 0.85) / 0.15).tanh()) } }

impl Voice {
    fn rate(&self) -> f32 { match &self.input { Input::Clip(c) => c.pcm.rate as f32, Input::Stream { rate, .. } => *rate as f32 } }
    /// Soma `n` quadros em out (estereo), ou so anda no tempo. Devolve false quando acabou.
    fn mix(&mut self, out: &mut [f32], echo: Option<&mut [f32]>, bus: (f32, f32), patient: bool, meter: &Meter) -> bool {
        let n = out.len() / 2;
        if self.hold.now == 0.0 && self.hold.idle() { return true; }
        // Som lido do arquivo que ainda nao chegou: espera sem gastar o fade.
        if let Input::Stream { rx, buf, marks, channels, rate, ended, gone } = &mut self.input {
            let need = ((self.pitch.now.max(self.pitch.to) * self.shift.now.max(self.shift.to) * *rate as f32 / RATE as f32 * n as f32) as usize + 8) * *channels;
            let from = self.pos as usize * *channels;
            while !*ended && buf.len() < from + need {
                let got = if patient { rx.recv().map_err(|_| TryRecvError::Disconnected) } else { rx.try_recv() };
                match got {
                    Ok(p) => { (*channels, *rate) = (p.pcm.channels, p.pcm.rate); marks.push_back((*gone + (buf.len() / *channels) as u64, p.at)); buf.extend(p.pcm.data); }
                    Err(TryRecvError::Disconnected) => *ended = true,
                    Err(TryRecvError::Empty) => { if self.status.started.load(Relaxed) { meter.starved.fetch_add(1, Relaxed); } return true; }
                }
            }
        }
        self.status.started.store(true, Relaxed);
        let gain = |v: &Voice, b: f32| v.volume.now * v.space.now * (v.fade.now * std::f32::consts::FRAC_PI_2).sin() * v.hold.now * v.cull.now * b;
        let (g0, s0, m0, p0) = (gain(self, bus.0), self.pitch.now * self.shift.now, self.muffle.now, self.pan.now);
        for r in [&mut self.volume, &mut self.pitch, &mut self.muffle, &mut self.space, &mut self.pan, &mut self.fade, &mut self.hold, &mut self.cull, &mut self.shift] { r.step(n); }
        let (g1, s1, m1, p1) = (gain(self, bus.1), self.pitch.now * self.shift.now, self.muffle.now, self.pan.now);
        // The echo gets both sides together, without the side the sound comes from.
        let sent = 0.5 * self.send;
        let mut echo = echo.filter(|_| sent > 0.0);
        let step = self.rate() / RATE as f32;
        let deaf = g0.max(g1) < 1e-4;
        // Abafado: 20 kHz abertos ate 500 Hz.
        let cut = |m: f32| if m < 0.005 { 1.0 } else { 1.0 - (-std::f32::consts::TAU * 20_000.0 * (0.025f32).powf(m) / RATE as f32).exp() };
        let (a0, a1) = (cut(m0), cut(m1));
        let side = |p: f32| [(1.0 - p).min(1.0), (1.0 + p).min(1.0)];
        let (l0, l1) = (side(p0), side(p1));
        let mut sum = 0.0;
        let mut over = false;
        let k = 1.0 / n as f32;
        macro_rules! run { ($get:expr, $len:expr, $wrap:expr, $stereo:expr) => {{
            let (get, len, wrap): (_, usize, bool) = ($get, $len, $wrap);
            // Mudo: so anda no tempo, numa conta.
            if deaf {
                self.pos += (n as f32 * s0 + (s1 - s0) * (n as f32 - 1.0) * 0.5) as f64 * step as f64;
                if self.pos >= len as f64 { if wrap { self.pos %= len as f64; } else { over = true; } }
            }
            for i in 0..if deaf { 0 } else { n } {
                let t = i as f32 * k;
                if self.pos >= len as f64 { if wrap { self.pos %= len as f64; } else { over = true; break; } }
                let b = self.pos as usize;
                let x = (self.pos - b as f64) as f32;
                // Perto das pontas a curva olha do outro lado do laco; no meio le direto.
                let inside = b >= 1 && b + 2 < len;
                let at = |d: isize, c: usize| -> f32 {
                    let j = b as isize + d;
                    let j = if wrap { j.rem_euclid(len as isize) as usize } else if j < 0 { 0 } else if j as usize >= len { return 0.0 } else { j as usize };
                    get(j, c)
                };
                let one = |c: usize| (if inside { cubic(get(b - 1, c), get(b, c), get(b + 1, c), get(b + 2, c), x) } else { cubic(at(-1, c), at(0, c), at(1, c), at(2, c), x) }) * (1.0 / 32768.0);
                let l = one(0);
                let mut f = [l, if $stereo { one(1) } else { l }];
                sum += f[0] * f[0] + f[1] * f[1];
                let a = a0 + (a1 - a0) * t;
                if a < 1.0 { for (c, v) in f.iter_mut().enumerate() { let z = &mut self.low[c]; z[0] += (*v - z[0]) * a; z[1] += (z[0] - z[1]) * a; *v = z[1]; } } else { for (z, v) in self.low.iter_mut().zip(f) { *z = [v; 2]; } }
                let g = g0 + (g1 - g0) * t;
                out[i * 2] += f[0] * g * (l0[0] + (l1[0] - l0[0]) * t);
                out[i * 2 + 1] += f[1] * g * (l0[1] + (l1[1] - l0[1]) * t);
                if let Some(e) = echo.as_deref_mut() { e[i] += (f[0] + f[1]) * sent * g; }
                self.pos += ((s0 + (s1 - s0) * t) * step) as f64;
            }
        }}; }
        match &mut self.input {
            Input::Clip(c) => { let (d, ch) = (&c.pcm.data, c.pcm.channels); run!(|j: usize, c: usize| d[j * ch + c] as f32, d.len() / ch, self.looped, ch == 2); Status::set(&self.status.pos, (self.pos % (d.len() / ch) as f64) as f32 / c.pcm.rate as f32); }
            Input::Stream { buf, channels, marks, gone, rate, .. } => {
                let ch = *channels;
                { let b = &*buf; run!(|j: usize, c: usize| b[j * ch + c] as f32, b.len() / ch, false, ch == 2); }
                // Guarda um quadro atras para a curva.
                let old = (self.pos as usize).saturating_sub(2).min(buf.len() / ch);
                buf.drain(..old * ch);
                self.pos -= old as f64;
                *gone += old as u64;
                let now = *gone as f64 + self.pos;
                while marks.len() > 1 && marks[1].0 as f64 <= now { marks.pop_front(); }
                if let Some((q, f)) = marks.front() { Status::set(&self.status.pos, ((now - *q as f64) as f32 + *f as f32) / *rate as f32); }
            }
        }
        if !deaf { self.energy += (sum / (2 * n) as f32 - self.energy) * (n as f32 / (RATE as f32 * 0.05)).min(1.0); } else { self.energy *= 0.98; }
        Status::set(&self.status.level, (self.energy * 2.0).sqrt().min(1.0));
        !over && !(self.ending && self.fade.now == 0.0)
    }
}
impl Mixer {
    fn new(rx: Receiver<Order>, patient: bool) -> Mixer {
        Mixer { rx, voices: vec![], buses: vec![], master: Ramp::at(1.0), pause: Ramp::at(1.0), meter: default(), patient, out: vec![], next: 0, gains: vec![],
            echo: None, room: Ramp::at(0.5), damp: Ramp::at(0.5), wet: Ramp::at(0.0), sends: vec![] }
    }
    fn orders(&mut self) {
        while let Ok(o) = self.rx.try_recv() {
            let find = |v: &mut Vec<Voice>, id: i64| v.iter().position(|v| v.id == id);
            match o {
                Order::Add(v) => { while self.buses.len() <= v.bus { self.buses.push(Ramp::at(1.0)); } self.voices.push(*v); }
                Order::Change(id, c) => if let Some(i) = find(&mut self.voices, id) {
                    let v = &mut self.voices[i];
                    if let Some(x) = c.volume { v.volume.go(x, c.secs); }
                    if let Some(x) = c.pitch { v.pitch.go(x, c.secs); }
                    if let Some(x) = c.muffle { v.muffle.go(x, c.secs); }
                    if let Some(p) = c.paused { v.hold.go(if p { 0.0 } else { 1.0 }, c.secs); }
                },
                Order::Space(id, g, p, m, d) => if let Some(i) = find(&mut self.voices, id) { let v = &mut self.voices[i]; v.space.go(g, 0.05); v.pan.go(p, 0.05); v.muffle.go(m, 0.05); v.shift.go(d, 0.05); },
                Order::Echo(room, damp, level) => {
                    if level > 0.0 && self.echo.is_none() { self.echo = Some(Box::new(Echo::new())); }
                    self.room.go(room, 0.3); self.damp.go(damp, 0.3); self.wet.go(level, 0.3);
                }
                Order::Stop(id, secs) => if let Some(i) = find(&mut self.voices, id) {
                    let v = &mut self.voices[i];
                    // Parado na pausa ou antes de comecar: nao ha o que baixar.
                    if v.hold.now == 0.0 || !v.status.started.load(Relaxed) { v.status.done.store(true, Relaxed); self.voices.swap_remove(i); } else { v.ending = true; v.fade.go(0.0, secs); }
                },
                Order::Bus(b, v, secs) => { while self.buses.len() <= b { self.buses.push(Ramp::at(1.0)); } self.buses[b].go(v, secs); }
                Order::Master(v) => self.master.go(v, 0.03),
                Order::Pause(p) => self.pause.go(if p { 0.0 } else { 1.0 }, 0.03),
            }
        }
    }
    /// Escreve `out` (estereo intercalado, multiplo de STEP quadros).
    fn render(&mut self, out: &mut [f32]) {
        out.fill(0.0);
        self.orders();
        self.meter.voices.fetch_max(self.voices.len() as u32, Relaxed);
        // The echo of the place keeps sounding a little after the last voice.
        let ringing = self.echo.as_ref().is_some_and(|e| !e.quiet) && (self.wet.now > 0.0 || self.wet.to > 0.0);
        self.meter.ringing.store(ringing, Relaxed);
        if (self.voices.is_empty() && !ringing) || (self.pause.now == 0.0 && self.pause.idle()) {
            let n = out.len() / 2;
            for b in &mut self.buses { b.step(n); }
            self.master.step(n);
            for r in [&mut self.wet, &mut self.room, &mut self.damp] { r.step(n); }
            if self.wet.now == 0.0 && self.wet.idle() { self.echo = None; }
            return;
        }
        // Limite de vozes: calam as mais baixas.
        if self.voices.len() > VOICES {
            self.gains.clear();
            for (i, v) in self.voices.iter().enumerate() { self.gains.push((v.volume.to * v.space.to * v.hold.to * self.buses[v.bus].to, i)); }
            self.gains.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
            for (k, (_, i)) in self.gains.iter().enumerate() { let to = if k < VOICES { 1.0 } else { 0.0 }; let c = &mut self.voices[*i].cull; if c.to != to { c.go(to, 0.03); } }
        } else { for v in &mut self.voices { if v.cull.to != 1.0 { v.cull.go(1.0, 0.03); } } }
        let mut levels: [(f32, f32); 16] = [(1.0, 1.0); 16];
        let mut sends = std::mem::take(&mut self.sends);
        for part in out.chunks_mut(STEP * 2) {
            let n = part.len() / 2;
            for (i, b) in self.buses.iter_mut().enumerate() { let a = b.now; b.step(n); levels[i.min(15)] = (a, b.now); }
            let (m0, p0) = (self.master.now, self.pause.now);
            let (g0, g1) = (m0 * p0, self.master.step(n) * self.pause.step(n));
            let (patient, meter) = (self.patient, self.meter.clone());
            let heard = self.echo.is_some() && (self.wet.now > 0.0 || self.wet.to > 0.0);
            if heard { sends.clear(); sends.resize(n, 0.0); }
            self.voices.retain_mut(|v| { let on = v.mix(part, heard.then_some(&mut sends[..]), levels[v.bus.min(15)], patient, &meter); if !on { v.status.done.store(true, Relaxed); } on });
            let (w0, r0, d0) = (self.wet.now, self.room.now, self.damp.now);
            let (w1, r1, d1) = (self.wet.step(n), self.room.step(n), self.damp.step(n));
            if heard && let Some(e) = &mut self.echo { e.run(&sends, part, (w0, w1), (r0 + r1) * 0.5, (d0 + d1) * 0.5); }
            if w1 == 0.0 && self.wet.idle() { self.echo = None; }
            let mut peak = 0f32;
            for (i, f) in part.iter_mut().enumerate() { let t = (i / 2) as f32 / n as f32; *f *= g0 + (g1 - g0) * t; peak = peak.max(f.abs()); *f = soft(*f); }
            if peak > Status::get(&self.meter.peak) { Status::set(&self.meter.peak, peak); }
        }
        self.sends = sends;
    }
}
impl Iterator for Mixer {
    type Item = Sample;
    fn next(&mut self) -> Option<Sample> {
        if self.next >= self.out.len() { let mut o = std::mem::take(&mut self.out); o.resize(BLOCK * 2, 0.0); self.render(&mut o); self.out = o; self.next = 0; }
        self.next += 1;
        Some(self.out[self.next - 1])
    }
}
impl Source for Mixer {
    fn current_span_len(&self) -> Option<usize> { None }
    fn channels(&self) -> ChannelCount { ChannelCount::new(2).expect("2") }
    fn sample_rate(&self) -> SampleRate { SampleRate::new(RATE).expect("48000") }
    fn total_duration(&self) -> Option<Duration> { None }
}
/// Entrega o misturador para a caixa de som do Bevy, uma vez.
#[derive(Asset, TypePath)]
struct Speaker(Mutex<Option<Mixer>>);
impl Decodable for Speaker {
    type Decoder = Mixer;
    fn decoder(&self) -> Mixer { self.0.lock().unwrap_or_else(|e| e.into_inner()).take().unwrap_or_else(|| Mixer::new(channel().1, false)) }
}
#[derive(Component)]
struct Output;

// ---------------------------------------------------------------- lado do jogo

struct Live { spec: Spec, status: Arc<Status>, /// Ultimo lugar mandado: ganho, lado, abafado e Doppler
    sent: Option<(f32, f32, f32, f32)>, length: Option<f32>, bpm: Option<f32>, music: bool, stopping: bool,
    /// Doppler: where it was last frame and how fast it goes (smoothed)
    moving: Option<(Vec3, Vec3)> }

/// The echo of a `reverb_zone` in the game.
#[derive(Component)]
pub struct EchoZone(pub core::ReverbZone);

/// Speed of sound in the air, in m/s.
const SOUND_SPEED: f32 = 343.0;
/// Faster than this in one frame is a jump (a cut of the camera, a teleport), not a movement.
const JUMP: f32 = 200.0;
/// Seconds over which the speed of a sound is smoothed: objects that move in the physics steps go in little jerks.
const SMOOTH: f32 = 0.1;

/// A speed smoothed from where something was last frame; a jump keeps the speed it had.
fn speed(was: Option<(Vec3, Vec3)>, at: Vec3, dt: f32) -> Vec3 {
    match was {
        Some((p, v)) if dt > 0.0 => { let raw = (at - p) / dt; if raw.length() > JUMP { v } else { v + (raw - v) * (1.0 - (-dt / SMOOTH).exp()) } }
        Some((_, v)) => v,
        None => Vec3::ZERO,
    }
}

/// How much the pitch changes for a sound at `at` going at `v`, heard by an ear at `ear` going at `ear_v`: higher while
/// they come closer, lower while they go apart. `k` = 1 as in real life.
fn doppler(at: Vec3, v: Vec3, ear: Vec3, ear_v: Vec3, k: f32) -> f32 {
    let u = (at - ear).normalize_or_zero();
    let half = 0.5 * SOUND_SPEED;
    let (toward, away) = ((ear_v.dot(u) * k).clamp(-half, half), (v.dot(u) * k).clamp(-half, half));
    ((SOUND_SPEED + toward) / (SOUND_SPEED + away)).clamp(0.5, 2.0)
}

/// The echo of the place where the ear is: room size, damping and volume. Where zones meet, each one counts by how far
/// inside it the ear is; the volume is the strongest one's.
fn place_echo(world: &mut World, ear: Vec3) -> (f32, f32, f32) {
    let (mut sum, mut room, mut damp, mut level, mut most) = (0.0, 0.0, 0.0, 0.0, 0.0f32);
    for (z, t) in world.query::<(&EchoZone, &GlobalTransform)>().iter(world) {
        let z = &z.0;
        let out = match z.area {
            Some(a) => { let p = t.affine().inverse().transform_point3(ear); (p.abs() - Vec3::from(a) * 0.5).max(Vec3::ZERO).length() }
            None => (ear - t.translation()).length() - z.radius,
        };
        let w = if out <= 0.0 { 1.0 } else if z.fade > 0.0 { (1.0 - out / z.fade).max(0.0) } else { 0.0 };
        if w <= 0.0 { continue; }
        (sum, room, damp, level, most) = (sum + w, room + w * z.room, damp + w * z.damping, level + w * z.level, most.max(w));
    }
    if sum == 0.0 { return (0.5, 0.5, 0.0); }
    (room / sum, damp / sum, level / sum * most)
}
enum Out { /// Nenhum som tocou ainda
    Off(Option<Receiver<Order>>), Speaker(Handle<Speaker>, Instant), /// Sem caixa de som: o jogo anda o misturador
    Silent(Box<Mixer>, u64) }
type Kept = (Option<SystemTime>, Option<Arc<Clip>>, u64);
type Arrived = (String, Result<Loaded, String>);
#[derive(Resource)]
pub struct Sounds {
    tx: Sender<Order>, out: Mutex<Out>, meter: Arc<Meter>,
    live: HashMap<i64, Live>,
    /// Data do arquivo, efeito (None = longo) e quando foi usado
    cache: HashMap<String, Kept>,
    /// Sons que esperam o arquivo ser lido noutra thread.
    waiting: Vec<(i64, Spec, bool)>,
    loading: std::collections::HashSet<String>,
    loads: (Sender<Arrived>, Mutex<Receiver<Arrived>>),
    channels: BTreeMap<String, f32>, buses: Vec<String>,
    music: Option<i64>, tick: u64, muted: f32, paused: (bool, bool), /// Segundos sem som nenhum, e se a caixa de som ja descansa
    idle: f32, rested: bool,
    /// Som da partida gravado para o video (`forja run`).
    tape: Option<hound::WavWriter<std::io::BufWriter<std::fs::File>>>,
    cost: Duration,
    /// The ear (the camera): where it was last frame and how fast it goes. The echo of the place last sent.
    ear: Option<(Vec3, Vec3)>, echo: (f32, f32, f32),
}
impl Default for Sounds {
    fn default() -> Self {
        let (tx, rx) = channel();
        let (a, b) = channel();
        Sounds { tx, out: Mutex::new(Out::Off(Some(rx))), meter: default(), live: default(), cache: default(), waiting: vec![], loading: default(), loads: (a, Mutex::new(b)), channels: default(), buses: vec![], music: None, tick: 0, muted: 1.0, paused: (false, false), idle: 0.0, rested: true, tape: None, cost: Duration::ZERO, ear: None, echo: (0.5, 0.5, 0.0) }
    }
}

#[cfg(target_arch = "wasm32")]
#[path = "sound_web.rs"]
mod web;

pub fn plugin(app: &mut App) {
    #[cfg(target_arch = "wasm32")]
    web::preload();
    app.init_resource::<Sounds>().init_resource::<Mute>().add_systems(Last, tend);
    if app.is_plugin_added::<AudioPlugin>() { app.add_audio_source::<Speaker>(); }
}

/// Toca. `id` e o numero que o script ja recebeu; `music` sobrevive a troca de cena.
pub fn play(world: &mut World, id: i64, spec: Spec, music: bool) {
    if world.contains_resource::<EditMode>() { return; }
    let sandbox = world.contains_resource::<Sandbox>();
    let disk = Disk::of(world);
    if sandbox {
        let at = auto::clock(world);
        let all = world.resource::<Sounds>().loudness(&spec.channel);
        script::with(world, |s| { s.sounds.push(spec.path.clone()); s.sound_log.push((at.unwrap_or(s.time), spec.path.clone(), spec.volume * all, spec.looped)); });
    }
    let mut s = world.resource_mut::<Sounds>();
    s.tick += 1;
    let tick = s.tick;
    if music {
        s.music = Some(id);
        if let Err(e) = s.start(&disk, id, spec, true, None) { s.music = None; script::error(world, e); }
        return;
    }
    // Som salvo de novo no disco: le outra vez.
    let stamp = disk.stamp(&spec.path);
    let hit = match s.cache.get_mut(&spec.path) { Some(c) if c.0 == stamp => { c.2 = tick; Some(c.1.clone()) } _ => None };
    match hit {
        Some(clip) => if let Err(e) = s.start(&disk, id, spec, false, clip) { script::error(world, e); },
        None if sandbox => { let path = spec.path.clone(); s.waiting.push((id, spec, false)); let r = load(&disk, &path); loaded(world, &disk, path, r); }
        None => {
            let path = spec.path.clone();
            s.waiting.push((id, spec, false));
            if s.loading.insert(path.clone()) {
                let tx = s.loads.0.clone();
                bevy::tasks::AsyncComputeTaskPool::get().spawn(async move { let r = load(&disk, &path); let _ = tx.send((path, r)); }).detach();
            }
        }
    }
}
fn loaded(world: &mut World, disk: &Disk, path: String, r: Result<Loaded, String>) {
    let mut s = world.resource_mut::<Sounds>();
    s.loading.remove(&path);
    let (ready, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut s.waiting).into_iter().partition(|w| w.1.path == path);
    s.waiting = rest;
    let clip = match r { Ok(Loaded::Clip(c)) => Some(c), Ok(Loaded::Long) => None, Err(e) => { script::error(world, e); return; } };
    s.tick += 1;
    let tick = s.tick;
    s.cache.insert(path.clone(), (disk.stamp(&path), clip.clone(), tick));
    s.sweep();
    let mut bad = vec![];
    for (id, spec, music) in ready { if let Err(e) = s.start(disk, id, spec, music, clip.clone()) { bad.push(e); } }
    for e in bad { script::error(world, e); }
}

impl Sounds {
    /// Bytes of the sounds kept in memory (decoded), with their file paths. Long sounds are read in pieces and
    /// don't count.
    /// Esquece os sons guardados destes arquivos (pacote solto); o que esta tocando segue ate o fim.
    pub fn forget(&mut self, gone: impl Fn(&str) -> bool) { self.cache.retain(|p, _| !gone(p)); }
    pub fn kept(&self) -> impl Iterator<Item = (&str, usize)> { self.cache.iter().filter_map(|(p, k)| Some((p.as_str(), k.1.as_ref()?.bytes()))) }
    fn bus(&mut self, name: &str) -> usize {
        if let Some(i) = self.buses.iter().position(|b| b == name) { return i; }
        // 16 canais bastam; os de mais dividem o ultimo.
        if self.buses.len() >= 16 { return 15; }
        self.buses.push(name.into());
        let (i, v) = (self.buses.len() - 1, self.channels.get(name).copied().unwrap_or(1.0));
        let _ = self.tx.send(Order::Bus(i, v, 0.0));
        i
    }
    fn start(&mut self, disk: &Disk, id: i64, spec: Spec, music: bool, clip: Option<Arc<Clip>>) -> Result<(), String> {
        let (input, length, own) = match clip {
            Some(c) => { let l = c.frames() as f32 / c.pcm.rate as f32; let b = c.bpm; (Input::Clip(c), Some(l), b) }
            None => { let (rx, bpm) = stream(disk, &spec.path, spec.looped, spec.start)?; (Input::Stream { rx, buf: default(), marks: default(), gone: 0, channels: 2, rate: RATE, ended: false }, None, bpm) }
        };
        let bus = self.bus(&spec.channel);
        let status: Arc<Status> = default();
        let pos = if let Input::Clip(c) = &input { (spec.start.max(0.0) * c.pcm.rate as f32) as f64 } else { 0.0 };
        let mut fade = Ramp::at(if spec.fade > 0.0 { 0.0 } else { 1.0 });
        fade.go(1.0, spec.fade);
        // Som com lugar comeca mudo ate o primeiro calculo da distancia, no mesmo quadro.
        let space = if spec.far > 0.0 && spec.place != Place::Everywhere { 0.0 } else { 1.0 };
        let one = Ramp::at(1.0);
        // A sound in the world echoes in the place; music and screens do not, unless asked.
        let send = spec.reverb.unwrap_or(if space == 0.0 { 1.0 } else { 0.0 }).clamp(0.0, 1.0);
        let v = Voice { id, input, looped: spec.looped, pos, volume: Ramp::at(spec.volume), pitch: Ramp::at(spec.pitch), muffle: Ramp::at(spec.muffle), space: Ramp::at(space), pan: Ramp::at(0.0), fade, hold: one, cull: one, shift: one, bus, send, ending: false, low: [[0.0; 2]; 2], energy: 0.0, status: status.clone() };
        let bpm = spec.bpm.or(own);
        self.live.insert(id, Live { spec, status, sent: None, length, bpm, music, stopping: false, moving: None });
        let _ = self.tx.send(Order::Add(Box::new(v)));
        (self.idle, self.rested) = (0.0, false);
        Ok(())
    }
    /// Solta da memoria os efeitos que ninguem toca, do mais antigo ao mais novo, quando passam do limite.
    fn sweep(&mut self) {
        let mut free: Vec<(u64, usize, String)> = self.cache.iter().filter_map(|(k, (_, c, t))| c.as_ref().filter(|c| Arc::strong_count(c) == 1).map(|c| (*t, c.bytes(), k.clone()))).collect();
        let mut total: usize = free.iter().map(|f| f.1).sum();
        free.sort_unstable();
        for (_, b, k) in free { if total <= CACHE { break; } total -= b; self.cache.remove(&k); }
    }
    fn loudness(&self, channel: &str) -> f32 { self.volume(channel) * self.volume("master") }
    pub fn volume(&self, channel: &str) -> f32 { self.channels.get(channel).copied().unwrap_or(1.0) }
    /// Numero do som do objeto.
    pub fn of(&self, e: Entity) -> Option<i64> { self.live.iter().filter(|(_, l)| l.spec.place == Place::Object(e) && !l.stopping).map(|(i, _)| *i).min() }
    pub fn music(&self) -> Option<(i64, String)> { self.music.and_then(|i| self.live.get(&i).map(|l| (i, l.spec.path.clone()))) }
    pub fn info(&self, id: i64) -> Option<Info> {
        if let Some((_, s, _)) = self.waiting.iter().find(|w| w.0 == id) { return Some(Info { file: s.path.clone(), playing: true, volume: s.volume, pitch: s.pitch, doppler: 1.0, ..default() }); }
        let l = self.live.get(&id)?;
        let position = Status::get(&l.status.pos);
        let beat = l.bpm.map_or(0.0, |b| position * b / 60.0);
        Some(Info { file: l.spec.path.clone(), playing: !l.stopping && !l.status.done.load(Relaxed), position, length: l.length.unwrap_or(0.0), volume: l.spec.volume, pitch: l.spec.pitch, level: Status::get(&l.status.level), beat, doppler: l.sent.map_or(1.0, |s| s.3) })
    }
    pub fn change(&mut self, id: i64, c: Change) {
        if let Some(w) = self.waiting.iter_mut().find(|w| w.0 == id) { w.1.patch(&c); return; }
        let Some(l) = self.live.get_mut(&id) else { return };
        let was = (l.spec.volume, l.spec.pitch, l.spec.muffle);
        l.spec.patch(&c);
        // Repetir o mesmo a cada quadro nao custa nada.
        if was == (l.spec.volume, l.spec.pitch, l.spec.muffle) && c.paused.is_none() { return; }
        // Com distancia, o abafado final sai do calculo do lugar.
        let c = if l.sent.is_some() { l.sent = Some((-1.0, 0.0, 0.0, 1.0)); Change { muffle: None, ..c } } else { c };
        let _ = self.tx.send(Order::Change(id, c));
    }
    pub fn stop(&mut self, id: i64, secs: f32) {
        self.waiting.retain(|w| w.0 != id);
        if self.music == Some(id) { self.music = None; }
        if let Some(l) = self.live.get_mut(&id) && !l.stopping { l.stopping = true; let _ = self.tx.send(Order::Stop(id, secs)); }
    }
    pub fn set_channel(&mut self, name: &str, v: f32, secs: f32) {
        self.channels.insert(name.into(), v);
        if name == "master" { let _ = self.tx.send(Order::Master(v * self.muted)); } else { let b = self.bus(name); let _ = self.tx.send(Order::Bus(b, v, secs)); }
    }
    /// Grava o som da partida neste arquivo (`forja run` com video ou `audio`).
    pub fn record(&mut self, path: &std::path::Path) -> Result<(), String> {
        let spec = hound::WavSpec { channels: 2, sample_rate: RATE, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
        self.tape = Some(hound::WavWriter::create(path, spec).map_err(|e| e.to_string())?);
        Ok(())
    }
    /// Numeros para o relatorio do `forja run`.
    pub fn report(&mut self) -> Option<serde_json::Value> {
        if let Some(t) = self.tape.take() { let _ = t.finalize(); }
        let (voices, peak) = (self.meter.voices.load(Relaxed), Status::get(&self.meter.peak));
        (voices > 0).then(|| serde_json::json!({"peak": (peak * 100.0).round() / 100.0, "voices_max": voices, "playing": self.live.values().filter(|l| !l.stopping).count(), "music": self.music().map(|m| m.1), "music_volume": (self.music.and_then(|i| self.live.get(&i)).map_or(0.0, |l| l.spec.volume * self.loudness(&l.spec.channel)) * 100.0).round() / 100.0,
            "memory_kb": self.cache.values().filter_map(|c| c.1.as_ref()).map(|c| c.bytes()).sum::<usize>() / 1024, "mix_ms_total": (self.cost.as_secs_f64() * 1e4).round() / 10.0,
            "echo": (self.echo.2 * 100.0).round() / 100.0}))
    }
}
#[derive(Default)]
pub struct Info { pub file: String, pub playing: bool, pub position: f32, pub length: f32, pub volume: f32, pub pitch: f32, pub level: f32, pub beat: f32, /// Pitch from the Doppler now (1 = none)
    pub doppler: f32 }

/// Som do componente `audio`.
pub fn start(world: &mut World, e: Entity, a: &core::Audio) {
    let id = script::with(world, |s| s.voice());
    play(world, id, Spec::of(a, e), false);
}
/// O objeto foi guardado (pool) ou voltou: o som dele espera junto.
pub fn pause(world: &mut World, e: Entity, paused: bool) {
    let mut s = world.resource_mut::<Sounds>();
    if let Some(i) = s.of(e) { s.change(i, Change { paused: Some(paused), ..default() }); return; }
    // Voltou do pool com o som ja terminado: toca de novo, como um objeto novo.
    if !paused && let Some(a) = world.get::<Obj>(e).and_then(|o| o.def.components.audio.clone()) { start(world, e, &a); }
}
/// Troca a musica abaixando a atual e subindo a nova. A mesma musica segue sem recomecar.
pub fn music(world: &mut World, id: i64, spec: Spec) {
    let mut s = world.resource_mut::<Sounds>();
    if let Some((i, p)) = s.music() {
        if p == spec.path { s.change(i, Change { volume: Some(spec.volume), secs: spec.fade, ..default() }); return; }
        s.stop(i, spec.fade);
    }
    play(world, id, spec, true);
}
/// A cena saiu: param os sons dela. A musica continua.
pub fn clear(world: &mut World) {
    let Some(mut s) = world.get_resource_mut::<Sounds>() else { return };
    s.waiting.clear();
    let gone: Vec<i64> = s.live.iter().filter(|(_, l)| !l.music).map(|(i, _)| *i).collect();
    for i in gone { s.stop(i, 0.05); }
}
/// A partida comeca de novo: para tudo e volta aos volumes salvos.
pub fn restart(world: &mut World) {
    clear(world);
    let saved = script::with(world, |s| s.saves.get(SAVED).cloned());
    let mut s = world.resource_mut::<Sounds>();
    if let Some(i) = s.music { s.stop(i, 0.05); }
    let old: Vec<String> = s.channels.keys().cloned().collect();
    for c in old { s.set_channel(&c, 1.0, 0.0); }
    s.paused.0 = false;
    let saved: BTreeMap<String, f32> = saved.and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default();
    for (k, v) in &saved { s.set_channel(k, *v, 0.0); }
    script::with(world, |s| s.volumes = saved);
}
/// Volume do canal pedido pelo script. Sem segundos fica salvo para a proxima vez que o jogo abrir.
pub fn channel_volume(world: &mut World, name: &str, v: f32, secs: Option<f32>) {
    world.resource_mut::<Sounds>().set_channel(name, v, secs.unwrap_or(0.0));
    if secs.is_none() { script::with(world, |s| s.remember(SAVED, name, v)); }
}
pub fn pause_all(world: &mut World, on: bool) { world.resource_mut::<Sounds>().paused.0 = on; }

/// Distancia, lado e abafado de um som com lugar.
fn heard(spec: &Spec, ear: &GlobalTransform, at: Vec3) -> (f32, f32, f32) {
    let d = at - ear.translation();
    let far = d.length();
    let t = ((far - spec.near) / (spec.far - spec.near).max(0.01)).clamp(0.0, 1.0);
    // Bem perto o som vem de todo lado.
    let pan = d.normalize_or_zero().dot(*ear.right()) * 0.7 * (far / spec.near.max(0.5)).min(1.0);
    ((1.0 - t).powf(spec.falloff.max(0.05)), pan, t)
}

/// Uma vez por quadro: o que carregou comeca, quem tem lugar muda com a camera, o que acabou sai.
pub(crate) fn tend(world: &mut World) {
    // Sem som nenhum o custo e so esta conta.
    let s = world.resource::<Sounds>();
    if s.live.is_empty() && s.waiting.is_empty() && s.rested && s.tape.is_none() && !world.contains_resource::<Sandbox>() {
        // Where the ear was before the silence does not say how fast it goes after it.
        if s.ear.is_some() { world.resource_mut::<Sounds>().ear = None; }
        return;
    }
    let dt = world.resource::<Time<Real>>().delta_secs();
    let disk = Disk::of(world);
    let done: Vec<_> = { let s = world.resource::<Sounds>(); let r = s.loads.1.lock().unwrap_or_else(|e| e.into_inner()); r.try_iter().collect() };
    for (p, r) in done { loaded(world, &disk, p, r); }
    // Editor parado: nada toca.
    if world.contains_resource::<EditMode>() && !world.resource::<Sounds>().live.is_empty() { clear(world); let mut s = world.resource_mut::<Sounds>(); if let Some(i) = s.music { s.stop(i, 0.05); } }

    let mute = world.resource::<Mute>().0;
    let frozen = matches!(*world.resource::<Flow>(), Flow::Running) && world.resource::<Time<Virtual>>().is_paused();
    // The camera that hears: the one in use. `forja run` turns the cameras off on the frames it does not draw (auto.rs); the
    // sounds still move, fade and echo there, as the game would play them.
    let mut cams = world.query_filtered::<(&GlobalTransform, &Camera), With<IsDefaultUiCamera>>();
    let active = cams.iter(world).find(|c| c.1.is_active).map(|c| *c.0);
    let ear = active.or_else(|| world.contains_resource::<Sandbox>().then(|| cams.iter(world).next().map(|c| *c.0)).flatten());
    // Movement counts in the time of the game: paused, nothing moves.
    let step = world.resource::<Time<Virtual>>().delta_secs();
    world.resource_scope(|world, mut s: Mut<Sounds>| {
        let s = &mut *s;
        let ear_v = ear.map_or(Vec3::ZERO, |e| speed(s.ear, e.translation(), step));
        s.ear = ear.map(|e| (e.translation(), ear_v));
        // The echo of the place where the ear is.
        let echo = ear.map_or((0.5, 0.5, 0.0), |e| place_echo(world, e.translation()));
        if (s.echo.0 - echo.0).abs() > 0.002 || (s.echo.1 - echo.1).abs() > 0.002 || (s.echo.2 - echo.2).abs() > 0.002 { s.echo = echo; let _ = s.tx.send(Order::Echo(echo.0, echo.1, echo.2)); }
        let muted = if mute { 0.0 } else { 1.0 };
        if s.muted != muted { s.muted = muted; let _ = s.tx.send(Order::Master(s.volume("master") * muted)); }
        // Anuncio ou outra tela por cima do jogo no celular (device::away): a musica pausa e volta igual.
        let hold = s.paused.0 || frozen || crate::device::away();
        if hold != s.paused.1 { s.paused.1 = hold; let _ = s.tx.send(Order::Pause(hold)); }
        let mut gone = vec![];
        for (id, l) in &mut s.live {
            if l.status.done.load(Relaxed) { gone.push((*id, true)); continue; }
            let at = match l.spec.place { Place::Everywhere => continue, Place::Point(p) => p, Place::Object(e) => match world.get::<GlobalTransform>(e) { Some(t) => t.translation(), None => { if !l.stopping { gone.push((*id, false)); } continue; } } };
            if l.spec.far <= 0.0 { continue; }
            let Some(ear) = &ear else { continue };
            let (g, p, t) = heard(&l.spec, ear, at);
            // O abafado do script e o da distancia se somam sem passar de 1.
            let m = 1.0 - (1.0 - l.spec.muffle) * (1.0 - l.spec.far_muffle * t);
            let d = if l.spec.doppler > 0.0 {
                let v = speed(l.moving, at, step);
                l.moving = Some((at, v));
                doppler(at, v, ear.translation(), ear_v, l.spec.doppler)
            } else { 1.0 };
            let near = |a: f32, b: f32| (a - b).abs() < 0.004;
            if l.sent.is_none_or(|o| !near(o.0, g) || !near(o.1, p) || !near(o.2, m) || !near(o.3, d)) { l.sent = Some((g, p, m, d)); let _ = s.tx.send(Order::Space(*id, g, p, m, d)); }
        }
        for (id, over) in gone { if over { s.live.remove(&id); if s.music == Some(id) { s.music = None; } } else { s.stop(id, 0.05); } }
        s.idle = if s.live.is_empty() && !s.meter.ringing.load(Relaxed) { s.idle + dt } else { 0.0 };

        // Liga a saida no primeiro som.
        let sandbox = world.contains_resource::<Sandbox>();
        let wants = !s.live.is_empty() || s.tape.is_some();
        let out = s.out.get_mut().unwrap_or_else(|e| e.into_inner());
        if wants && let Out::Off(rx) = out && let Some(rx) = rx.take() {
            let mut m = Mixer::new(rx, sandbox);
            m.meter = s.meter.clone();
            *out = match world.get_resource_mut::<Assets<Speaker>>() {
                Some(mut a) if !sandbox => { let h = a.add(Speaker(Mutex::new(Some(m)))); world.spawn((AudioPlayer(h.clone()), PlaybackSettings::ONCE, Output, Name::new("som"))); Out::Speaker(h, Instant::now()) }
                _ => Out::Silent(Box::new(m), if s.tape.is_some() { 0 } else { (auto::clock(world).unwrap_or(0.0) as f64 * RATE as f64) as u64 }),
            };
        }
        match out {
            Out::Speaker(h, since) => {
                let sink = world.query_filtered::<&AudioSink, With<Output>>().iter(world).next();
                match sink {
                    // Sem nada para tocar, a caixa de som descansa.
                    Some(k) => { let rest = s.idle > 1.0; if rest != k.is_paused() && (rest || s.idle == 0.0) { if rest { k.pause(); } else { k.play(); } } s.rested = rest; }
                    // Aparelho sem caixa de som: o tempo dos sons anda mesmo assim.
                    None if since.elapsed() > Duration::from_secs(3) => {
                        let m = world.get_resource::<Assets<Speaker>>().and_then(|a| a.get(h)).and_then(|p| p.0.lock().unwrap_or_else(|e| e.into_inner()).take());
                        if let Some(m) = m { *out = Out::Silent(Box::new(m), 0); }
                    }
                    None => {}
                }
            }
            Out::Silent(m, made) => {
                s.rested = s.idle > 1.0;
                let n = if sandbox { let want = (auto::clock(world).unwrap_or(0.0) as f64 * RATE as f64) as u64; want.saturating_sub(*made) } else { (dt * RATE as f32) as u64 };
                let t = Instant::now();
                let blocks = (n as usize / STEP).min(RATE as usize / STEP);
                *made += (blocks * STEP) as u64;
                let mut buf = vec![0.0; blocks * STEP * 2];
                for b in buf.chunks_mut(BLOCK * 2) { m.render(b); }
                s.cost += t.elapsed();
                if let Some(w) = &mut s.tape { for x in &buf { let _ = w.write_sample((x * 32767.0) as i16); } }
            }
            Out::Off(_) => {}
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Onda pura, so para medir: um estalo aparece na hora na diferenca entre amostras vizinhas.
    fn wave(hz: f32, secs: f32) -> Arc<Clip> {
        let n = (secs * RATE as f32) as usize;
        Arc::new(Clip { pcm: Pcm { data: (0..n).map(|i| ((i as f32 * hz / RATE as f32 * std::f32::consts::TAU).sin() * 20000.0) as i16).collect(), channels: 1, rate: RATE }, bpm: None })
    }
    fn voice(id: i64, input: Input, looped: bool) -> Box<Voice> {
        let one = Ramp::at(1.0);
        Box::new(Voice { id, input, looped, pos: 0.0, volume: one, pitch: one, muffle: Ramp::at(0.0), space: one, pan: Ramp::at(0.0), fade: one, hold: one, cull: one, shift: one, bus: 0, send: 0.0, ending: false, low: [[0.0; 2]; 2], energy: 0.0, status: default() })
    }
    fn mixer() -> (Sender<Order>, Mixer) { let (tx, rx) = channel(); (tx, Mixer::new(rx, true)) }
    /// Canal esquerdo de `blocks` blocos, chamando `each` antes de cada um.
    fn listen(m: &mut Mixer, blocks: usize, mut each: impl FnMut(usize)) -> Vec<f32> {
        let mut all = vec![];
        for b in 0..blocks { each(b); let mut o = vec![0.0; BLOCK * 2]; m.render(&mut o); all.extend(o.iter().step_by(2)); }
        all
    }
    /// Maior quebra da curva: pequena numa onda lisa, grande num estalo.
    fn kink(x: &[f32]) -> f32 { x.windows(3).map(|w| (w[0] - 2.0 * w[1] + w[2]).abs()).fold(0.0, f32::max) }

    #[test]
    fn volume_tom_e_abafado_mudam_a_cada_quadro_sem_estalo() {
        let (tx, mut m) = mixer();
        // 1 s de laco com numero inteiro de voltas: a emenda tambem tem de ser lisa.
        tx.send(Order::Add(voice(1, Input::Clip(wave(200.0, 1.0)), true))).unwrap();
        let clean = kink(&listen(&mut m, 200, |_| {}));
        let x = listen(&mut m, 400, |b| {
            let r = |k: usize| ((b * k) % 17) as f32 / 16.0;
            tx.send(Order::Change(1, Change { volume: Some(0.2 + 0.8 * r(7)), pitch: Some(0.7 + 0.3 * r(5)), ..default() })).unwrap();
            if b % 10 == 0 { tx.send(Order::Change(1, Change { muffle: Some(0.5 * r(3)), paused: Some(b % 50 == 10), ..default() })).unwrap(); }
            if b % 40 == 0 { tx.send(Order::Bus(0, 0.3 + r(11) * 0.7, 0.0)).unwrap(); }
        });
        assert!(clean < 0.0006 && kink(&x) < clean * 4.0, "liso {clean}, mexendo {}", kink(&x));
        assert!(x.iter().any(|v| v.abs() > 0.1));
    }

    #[test]
    fn parar_abaixa_e_o_tom_dobra_a_velocidade() {
        let (tx, mut m) = mixer();
        let v = voice(1, Input::Clip(wave(200.0, 2.0)), false);
        let st = v.status.clone();
        tx.send(Order::Add(v)).unwrap();
        tx.send(Order::Change(1, Change { pitch: Some(2.0), ..default() })).unwrap();
        listen(&mut m, 47, |_| {}); // 0,5 s
        assert!((Status::get(&st.pos) - 1.0).abs() < 0.03, "{}", Status::get(&st.pos));
        // Onda de pico 0,61: a forca lida e perto disso.
        assert!((Status::get(&st.level) - 0.61).abs() < 0.03, "{}", Status::get(&st.level));
        tx.send(Order::Stop(1, 0.05)).unwrap();
        let x = listen(&mut m, 10, |_| {});
        assert!(kink(&x) < 0.004 && x[x.len() - 100..].iter().all(|v| *v == 0.0) && st.done.load(Relaxed), "{}", kink(&x));
    }

    /// Com mais vozes que o limite, soma so as mais altas; as outras seguem no tempo e voltam no lugar certo.
    #[test]
    fn duzentas_vozes_somam_so_as_mais_altas() {
        let (tx, mut m) = mixer();
        let clip = wave(200.0, 1.0);
        let mut all = vec![];
        for i in 0..200 { let mut v = voice(i, Input::Clip(clip.clone()), true); v.volume = Ramp::at(if i < 10 { 0.02 } else { 0.0001 }); all.push(v.status.clone()); tx.send(Order::Add(v)).unwrap(); }
        listen(&mut m, 40, |_| {});
        assert_eq!(m.voices.iter().filter(|v| v.cull.now > 0.0).count(), VOICES);
        assert!(m.voices.iter().filter(|v| v.id < 10).all(|v| v.cull.now == 1.0));
        let p: Vec<f32> = all.iter().map(|s| Status::get(&s.pos)).collect();
        assert!(p.iter().all(|x| (x - p[0]).abs() < 1e-4));
    }

    /// Lido aos poucos, sai igual ao arquivo inteiro na memoria, da a volta sem buraco e nunca guarda mais que um pedaco.
    #[test]
    fn musica_lida_aos_poucos_e_igual_a_da_memoria() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/sound");
        let disk = Disk(Some(root));
        let mut d = Decoder::open(&disk, "sounds/upbeat.ogg").unwrap();
        let mut all = Pcm { data: vec![], channels: 2, rate: 44100 };
        while let Some(p) = d.next() { all.data.extend(p.data); }
        let secs = all.data.len() as f32 / 2.0 / 44100.0;
        assert!((secs - 24.0).abs() < 0.01, "{secs}");
        let whole = all.data.len() * 2;
        let (rx, _) = stream(&disk, "sounds/upbeat.ogg", true, 0.0).unwrap();
        let (tx, mut a) = mixer();
        tx.send(Order::Add(voice(1, Input::Clip(Arc::new(Clip { pcm: all, bpm: None })), true))).unwrap();
        let (tx, mut b) = mixer();
        tx.send(Order::Add(voice(1, Input::Stream { rx, buf: default(), marks: default(), gone: 0, channels: 2, rate: 44100, ended: false }, false))).unwrap();
        let mut most = 0;
        let (mut oa, mut ob) = (vec![0.0; BLOCK * 2], vec![0.0; BLOCK * 2]);
        // 30 s: passa da volta, aos 24.
        for k in 0..(30 * RATE as usize / BLOCK) {
            a.render(&mut oa); b.render(&mut ob);
            let d = oa.iter().zip(&ob).map(|(x, y)| (x - y).abs()).fold(0.0, f32::max);
            assert!(d < 0.02, "bloco {k}: {d}");
            let Input::Stream { buf, .. } = &b.voices[0].input else { panic!() };
            most = most.max(buf.capacity() * 2);
        }
        let (at, want) = (Status::get(&b.voices[0].status.pos), Status::get(&a.voices[0].status.pos));
        assert!((at - want).abs() < 0.02 && at < 7.0, "{at} {want}");
        // Fila entre as threads: ate 9 pedacos de 4 a 6 mil quadros.
        let queue = most + 9 * 6144 * 4;
        println!("memoria: aos poucos ate {} KB, inteira decodificada {} KB", queue / 1024, whole / 1024);
        assert!(queue < 400 << 10, "{queue}");
    }

    /// O som dentro do APK e um pedaco de um arquivo maior.
    #[test]
    fn som_no_meio_de_outro_arquivo_abre_igual() {
        let ogg = std::fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/sound/sounds/engine_slow.ogg")).unwrap();
        let p = std::env::temp_dir().join(format!("forja-som-pedaco-{}", std::process::id()));
        std::fs::write(&p, [&[7u8; 1234][..], &ogg, &[9u8; 500]].concat()).unwrap();
        let mut r = Range { file: std::fs::File::open(&p).unwrap(), from: 1234, size: ogg.len() as u64, at: 0 };
        r.rewind().unwrap();
        let mut d = Decoder::Ogg(Box::new(lewton::inside_ogg::OggStreamReader::new(Box::new(BufReader::new(r)) as Box<dyn File>).unwrap()));
        let mut n = 0;
        while let Some(x) = d.next() { n += x.data.len(); }
        let _ = std::fs::remove_file(&p);
        assert!((n as f32 / 44100.0 - 3.97).abs() < 0.01, "{n}");
    }

    #[test]
    fn distancia_diminui_e_poe_do_lado_certo() {
        let ear = GlobalTransform::from(Transform::from_xyz(0.0, 0.0, 0.0));
        let s = Spec { near: 2.0, far: 22.0, ..Spec::new("x.ogg") };
        let (near, far, gone) = (heard(&s, &ear, Vec3::new(1.0, 0.0, 0.0)), heard(&s, &ear, Vec3::new(12.0, 0.0, 0.0)), heard(&s, &ear, Vec3::new(-30.0, 0.0, 0.0)));
        assert!(near.0 == 1.0 && (far.0 - 0.5).abs() < 0.01 && gone.0 == 0.0);
        assert!(far.1 > 0.6 && gone.1 < -0.6 && near.1 < far.1 && far.2 == 0.5);
    }

    /// Na caixa de som de verdade, mudo: o tempo do som anda como o relogio. Precisa de saida de som:
    /// `cargo test -p forja_runtime na_caixa_de_som -- --ignored`.
    #[test]
    #[ignore = "precisa de saida de som"]
    fn na_caixa_de_som_o_tempo_anda() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), AudioPlugin::default())).init_resource::<Flow>().init_resource::<Assets<Image>>();
        app.insert_resource(SoundRoot(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/sound"))).insert_resource(Mute(true));
        app.add_plugins(plugin);
        script::plugin(&mut app);
        play(app.world_mut(), 1, Spec { looped: true, ..Spec::new("sounds/engine_slow.ogg") }, false);
        play(app.world_mut(), 2, Spec { looped: true, channel: "music".into(), ..Spec::new("sounds/upbeat.ogg") }, true);
        let run = |app: &mut App, secs: f32| { let t = Instant::now(); while t.elapsed().as_secs_f32() < secs { app.update(); std::thread::sleep(Duration::from_millis(10)); } };
        run(&mut app, 2.0);
        let at = |app: &App, i: i64| app.world().resource::<Sounds>().info(i).unwrap().position;
        let (a, b) = (at(&app, 1), at(&app, 2));
        run(&mut app, 1.0);
        let (c, d) = (at(&app, 1) - a, at(&app, 2) - b);
        let s = app.world().resource::<Sounds>();
        println!("andou {c} e {d} s em 1 s; faltou musica {} vezes", s.meter.starved.load(Relaxed));
        assert!((c - 1.0).abs() < 0.15 && (d - 1.0).abs() < 0.15 && s.meter.starved.load(Relaxed) == 0);
    }

    /// Doppler: higher while the sound and the ear come closer, lower while they go apart, nothing sideways or at 0.
    #[test]
    fn doppler_rises_coming_closer_and_drops_going_away() {
        let (at, ear, v) = (Vec3::new(10.0, 0.0, 0.0), Vec3::ZERO, Vec3::new(34.3, 0.0, 0.0));
        assert!((doppler(at, -v, ear, Vec3::ZERO, 1.0) - 343.0 / 308.7).abs() < 1e-4);
        assert!((doppler(at, v, ear, Vec3::ZERO, 1.0) - 343.0 / 377.3).abs() < 1e-4);
        assert!((doppler(at, Vec3::ZERO, ear, v, 1.0) - 377.3 / 343.0).abs() < 1e-4);
        assert_eq!(doppler(at, Vec3::new(0.0, 0.0, 50.0), ear, Vec3::ZERO, 1.0), 1.0);
        assert_eq!(doppler(at, -v, ear, Vec3::ZERO, 0.0), 1.0);
        // Faster than sound: a limit, not a jump to the infinite.
        assert_eq!(doppler(at, Vec3::new(-1000.0, 0.0, 0.0), ear, Vec3::ZERO, 1.0), 2.0);
        // The speed is smoothed; a jump of the camera keeps the speed it had.
        let mut s = None;
        for k in 0..60 { let p = Vec3::new(k as f32 * 0.5, 0.0, 0.0); let v = speed(s, p, 1.0 / 60.0); s = Some((p, v)); }
        let v = s.unwrap().1;
        assert!((v.x - 30.0).abs() < 0.1, "{v}");
        assert_eq!(speed(s, Vec3::new(500.0, 0.0, 0.0), 1.0 / 60.0), v);
    }

    /// The echo of the place sounds after a short sound, only with a zone; it dies out by itself and leaves the memory.
    #[test]
    fn the_echo_sounds_after_the_sound_and_dies_out() {
        let run = |level: f32| {
            let (tx, mut m) = mixer();
            let mut v = voice(1, Input::Clip(wave(300.0, 0.05)), false);
            v.send = 1.0;
            tx.send(Order::Echo(0.8, 0.3, level)).unwrap();
            tx.send(Order::Add(v)).unwrap();
            let x = listen(&mut m, 40, |_| {});
            // From 0.1 s to 0.4 s: the sound ended at 0.05 s.
            let after = &x[(0.1 * RATE as f32) as usize..(0.4 * RATE as f32) as usize];
            ((after.iter().map(|v| v * v).sum::<f32>() / after.len() as f32).sqrt(), tx, m)
        };
        assert_eq!(run(0.0).0, 0.0);
        let (wet, tx, mut m) = run(0.5);
        assert!(wet > 0.001, "{wet}");
        assert!(m.echo.is_some() && m.meter.ringing.load(Relaxed));
        listen(&mut m, 600, |_| {});
        assert!(!m.meter.ringing.load(Relaxed) && m.echo.is_some());
        tx.send(Order::Echo(0.8, 0.3, 0.0)).unwrap();
        listen(&mut m, 40, |_| {});
        assert!(m.echo.is_none());
    }

    /// The echo of the place: whole inside a zone, half in the middle of its edge, none past it; a box turns with its object.
    #[test]
    fn zones_blend_by_how_far_inside_the_ear_is() {
        let mut w = World::new();
        w.spawn((EchoZone(core::ReverbZone { radius: 5.0, fade: 2.0, level: 0.4, room: 0.9, ..default() }), GlobalTransform::default()));
        let turned = Transform::from_xyz(20.0, 0.0, 0.0).with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2));
        w.spawn((EchoZone(core::ReverbZone { area: Some([10.0, 4.0, 2.0]), fade: 2.0, level: 0.6, damping: 0.1, ..default() }), GlobalTransform::from(turned)));
        let mut at = |x: f32, z: f32| place_echo(&mut w, Vec3::new(x, 0.0, z));
        assert_eq!(at(0.0, 0.0), (0.9, 0.5, 0.4));
        let (room, _, level) = at(6.0, 0.0);
        assert!((room - 0.9).abs() < 1e-5 && (level - 0.2).abs() < 1e-5, "{room} {level}");
        assert_eq!(at(8.0, 0.0).2, 0.0);
        // After the turn the box is 10 m long along z: 4 m along z is inside, 4 m along x is 3 m out.
        assert_eq!(at(20.0, 4.0), (0.5, 0.1, 0.6));
        assert_eq!(at(24.0, 0.0).2, 0.0);
    }
}
