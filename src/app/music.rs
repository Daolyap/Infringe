//! Music output. Tracks stream from disk (OGG through lewton, WAV through hound) and are mixed on
//! their own thread, so a track costs a few hundred KB however long it is and starting one never
//! stalls a frame. macroquad's audio can't stream (it decodes a whole file on the main thread, about
//! 0.4 s for a five-minute track), and rodio/cpal can't be linked beside it (both claim `alsa`), so on
//! Windows this has its own small WASAPI output, modelled on quad-snd's. Elsewhere it falls back to
//! macroquad, loading a whole track when it starts.

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

pub type Id = u64;

/// One open music file, read a packet at a time and reopened at the end, so it loops.
enum Src {
    Ogg(lewton::inside_ogg::OggStreamReader<BufReader<File>>),
    Wav(hound::WavReader<BufReader<File>>),
}

pub struct Track {
    path: PathBuf,
    src: Src,
    ch: usize,
    pub rate: u32,
}

impl Track {
    pub fn open(path: &Path) -> Option<Track> {
        let f = BufReader::new(File::open(path).ok()?);
        let ext = path.extension().and_then(|x| x.to_str()).unwrap_or("").to_ascii_lowercase();
        let (src, ch, rate) = if ext == "wav" {
            let r = hound::WavReader::new(f).ok()?;
            let s = r.spec();
            (Src::Wav(r), s.channels as usize, s.sample_rate)
        } else {
            let r = lewton::inside_ogg::OggStreamReader::new(f).ok()?;
            let (ch, rate) = (r.ident_hdr.audio_channels as usize, r.ident_hdr.audio_sample_rate);
            (Src::Ogg(r), ch, rate)
        };
        if ch == 0 || rate == 0 {
            return None;
        }
        Some(Track { path: path.to_path_buf(), src, ch, rate })
    }

    /// Append the next chunk as interleaved stereo frames. At the end, start over. False on a
    /// broken file.
    pub fn next(&mut self, out: &mut Vec<f32>) -> bool {
        let mut reopened = false;
        // A few tries: Vorbis packets can decode to nothing (the first one always does).
        for _ in 0..16 {
            let mut got = Vec::new();
            let ended = match &mut self.src {
                Src::Ogg(r) => match r.read_dec_packet_itl() {
                    Ok(Some(p)) => {
                        got.extend(p.iter().map(|&s| s as f32 / 32768.0));
                        false
                    }
                    Ok(None) => true,
                    Err(_) => return false,
                },
                Src::Wav(r) => {
                    let s = r.spec();
                    let n = 4096 * self.ch;
                    if s.sample_format == hound::SampleFormat::Float {
                        got.extend(r.samples::<f32>().take(n).map(|x| x.unwrap_or(0.0)));
                    } else {
                        let k = 1.0 / (1u64 << (s.bits_per_sample - 1)) as f32;
                        got.extend(r.samples::<i32>().take(n).map(|x| x.unwrap_or(0) as f32 * k));
                    }
                    got.is_empty()
                }
            };
            if !got.is_empty() {
                for f in got.chunks_exact(self.ch) {
                    let (l, r) = if self.ch == 1 { (f[0], f[0]) } else { (f[0], f[1]) };
                    out.push(l);
                    out.push(r);
                }
                return true;
            }
            if ended {
                // The end: start over (an empty file would loop forever, so only once).
                if reopened {
                    return false;
                }
                match Track::open(&self.path) {
                    Some(t) => *self = t,
                    None => return false,
                }
                reopened = true;
            }
        }
        false
    }
}

#[cfg(windows)]
pub use wasapi::Out;

#[cfg(windows)]
mod wasapi {
    use super::{Id, Track};
    use std::path::Path;
    use std::sync::{Arc, Mutex};

    const RATE: u32 = 44100;
    const BUFFER_FRAMES: u32 = 4096;

    struct Voice {
        id: Id,
        track: Track,
        /// Decoded stereo frames not yet played, from `pos` on.
        buf: Vec<f32>,
        pos: f64,
        step: f64,
        gain: f32,
        target: f32,
        dead: bool,
    }

    #[derive(Default)]
    pub(super) struct Mix {
        voices: Vec<Voice>,
    }

    impl Mix {
        pub(super) fn fill(&mut self, out: &mut [f32]) {
            out.fill(0.0);
            let frames = out.len() / 2;
            for v in self.voices.iter_mut() {
                // Ramp the gain over the buffer, so volume changes don't click.
                let g0 = v.gain;
                let dg = (v.target - g0) / frames as f32;
                for i in 0..frames {
                    let i0 = v.pos as usize;
                    while (i0 + 1) * 2 + 1 >= v.buf.len() {
                        if !v.track.next(&mut v.buf) {
                            v.dead = true;
                            break;
                        }
                    }
                    if v.dead {
                        break;
                    }
                    let t = (v.pos - i0 as f64) as f32;
                    let g = g0 + dg * i as f32;
                    let a = &v.buf[i0 * 2..i0 * 2 + 4];
                    out[i * 2] += (a[0] + (a[2] - a[0]) * t) * g;
                    out[i * 2 + 1] += (a[1] + (a[3] - a[1]) * t) * g;
                    v.pos += v.step;
                }
                v.gain = v.target;
                // Drop what's been played.
                let used = v.pos as usize;
                if used > 0 && used * 2 <= v.buf.len() {
                    v.buf.drain(..used * 2);
                    v.pos -= used as f64;
                }
            }
            self.voices.retain(|v| !v.dead);
        }
    }

    #[cfg(test)]
    pub(super) fn test_mix(path: &Path) -> Mix {
        let track = Track::open(path).unwrap();
        Mix { voices: vec![Voice { id: 1, step: track.rate as f64 / RATE as f64, track, buf: Vec::new(), pos: 0.0, gain: 0.0, target: 0.0, dead: false }] }
    }

    #[cfg(test)]
    impl Mix {
        pub(super) fn set_all(&mut self, g: f32) {
            for v in self.voices.iter_mut() {
                v.target = g;
            }
        }
    }

    pub struct Out {
        mix: Arc<Mutex<Mix>>,
        next: Id,
    }

    impl Out {
        /// Open the default output device. None if there isn't one.
        pub fn new() -> Option<Out> {
            let mix = Arc::new(Mutex::new(Mix::default()));
            let (tx, rx) = std::sync::mpsc::channel();
            let m = mix.clone();
            std::thread::Builder::new()
                .name("music".into())
                .spawn(move || unsafe { run(m, tx) })
                .ok()?;
            match rx.recv_timeout(std::time::Duration::from_secs(2)) {
                Ok(true) => Some(Out { mix, next: 1 }),
                _ => None,
            }
        }

        /// Start a track looping, silent.
        pub fn play(&mut self, path: &Path) -> Option<Id> {
            let track = Track::open(path)?;
            let id = self.next;
            self.next += 1;
            let step = track.rate as f64 / RATE as f64;
            let v = Voice { id, track, buf: Vec::with_capacity(16384), pos: 0.0, step, gain: 0.0, target: 0.0, dead: false };
            self.mix.lock().ok()?.voices.push(v);
            Some(id)
        }

        pub fn set_volume(&mut self, id: Id, vol: f32) {
            if let Ok(mut m) = self.mix.lock() {
                if let Some(v) = m.voices.iter_mut().find(|v| v.id == id) {
                    v.target = vol;
                }
            }
        }

        pub fn stop(&mut self, id: Id) {
            if let Ok(mut m) = self.mix.lock() {
                m.voices.retain(|v| v.id != id);
            }
        }
    }

    use winapi::shared::guiddef::{CLSID, IID};
    use winapi::shared::ksmedia;
    use winapi::shared::minwindef::FALSE;
    use winapi::shared::mmreg::{WAVEFORMATEX, WAVEFORMATEXTENSIBLE, WAVE_FORMAT_EXTENSIBLE};
    use winapi::um::audioclient::{IAudioClient, IAudioRenderClient};
    use winapi::um::audiosessiontypes::{AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_EVENTCALLBACK};
    use winapi::um::combaseapi::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL};
    use winapi::um::mmdeviceapi::{eConsole, eRender, IMMDevice, IMMDeviceEnumerator};
    use winapi::um::objbase::COINIT_MULTITHREADED;
    use winapi::um::synchapi::{CreateEventA, WaitForSingleObject};

    static IID_IAUDIO_CLIENT: IID = IID { Data1: 0x1cb9ad4c, Data2: 0xdbfa, Data3: 0x4c32, Data4: [0xb1, 0x78, 0xc2, 0xf5, 0x68, 0xa7, 0x03, 0xb2] };
    static IID_IMM_DEVICE_ENUMERATOR: IID = IID { Data1: 0xa95664d2, Data2: 0x9614, Data3: 0x4f35, Data4: [0xa7, 0x46, 0xde, 0x8d, 0xb6, 0x36, 0x17, 0xe6] };
    static CLSID_MM_DEVICE_ENUMERATOR: CLSID = CLSID { Data1: 0xbcde0395, Data2: 0xe52f, Data3: 0x467c, Data4: [0x8e, 0x3d, 0xc4, 0x57, 0x92, 0x91, 0x69, 0x2e] };
    static IID_IAUDIO_RENDER_CLIENT: IID = IID { Data1: 0xf294acfc, Data2: 0x3146, Data3: 0x4483, Data4: [0xa7, 0xbf, 0xad, 0xdc, 0xa7, 0xc2, 0x60, 0xe2] };

    /// The output thread: shared-mode WASAPI, 44.1 kHz float stereo (Windows converts to the
    /// device's own rate), woken each time the device wants more.
    unsafe fn run(mix: Arc<Mutex<Mix>>, ready: std::sync::mpsc::Sender<bool>) {
        let fail = |ready: &std::sync::mpsc::Sender<bool>| {
            let _ = ready.send(false);
        };
        CoInitializeEx(std::ptr::null_mut(), COINIT_MULTITHREADED);
        let event = CreateEventA(std::ptr::null_mut(), FALSE, FALSE, std::ptr::null());
        if event.is_null() {
            return fail(&ready);
        }
        let mut en: *mut IMMDeviceEnumerator = std::ptr::null_mut();
        if CoCreateInstance(&CLSID_MM_DEVICE_ENUMERATOR, std::ptr::null_mut(), CLSCTX_ALL, &IID_IMM_DEVICE_ENUMERATOR, &mut en as *mut _ as _) < 0 {
            return fail(&ready);
        }
        let mut dev: *mut IMMDevice = std::ptr::null_mut();
        if (*en).GetDefaultAudioEndpoint(eRender, eConsole, &mut dev) < 0 {
            return fail(&ready);
        }
        let mut client: *mut IAudioClient = std::ptr::null_mut();
        if (*dev).Activate(&IID_IAUDIO_CLIENT, CLSCTX_ALL, std::ptr::null_mut(), &mut client as *mut _ as _) < 0 {
            return fail(&ready);
        }
        let format = WAVEFORMATEX {
            nChannels: 2,
            nSamplesPerSec: RATE,
            wFormatTag: WAVE_FORMAT_EXTENSIBLE,
            wBitsPerSample: 32,
            nBlockAlign: 8,
            nAvgBytesPerSec: RATE * 8,
            cbSize: (std::mem::size_of::<WAVEFORMATEXTENSIBLE>() - std::mem::size_of::<WAVEFORMATEX>()) as _,
        };
        let fmt = WAVEFORMATEXTENSIBLE { Format: format, Samples: 32, dwChannelMask: 0b11, SubFormat: ksmedia::KSDATAFORMAT_SUBTYPE_IEEE_FLOAT };
        const AUTOCONVERTPCM: u32 = 0x8000_0000;
        const SRC_DEFAULT_QUALITY: u32 = 0x0800_0000;
        let dur = BUFFER_FRAMES as f64 * 10_000_000.0 / RATE as f64;
        if (*client).Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_EVENTCALLBACK | AUTOCONVERTPCM | SRC_DEFAULT_QUALITY, dur as _, 0, &fmt as *const _ as _, std::ptr::null()) < 0 {
            return fail(&ready);
        }
        let mut frames_cap = 0;
        if (*client).GetBufferSize(&mut frames_cap) < 0 {
            return fail(&ready);
        }
        let mut render: *mut IAudioRenderClient = std::ptr::null_mut();
        if (*client).GetService(&IID_IAUDIO_RENDER_CLIENT, &mut render as *mut _ as _) < 0 {
            return fail(&ready);
        }
        if (*client).SetEventHandle(event) < 0 || (*client).Start() < 0 {
            return fail(&ready);
        }
        let _ = ready.send(true);
        loop {
            WaitForSingleObject(event, winapi::um::winbase::INFINITE);
            let mut padding = 0;
            if (*client).GetCurrentPadding(&mut padding) < 0 {
                continue;
            }
            let n = frames_cap - padding;
            if n == 0 {
                continue;
            }
            let mut ptr: *mut u8 = std::ptr::null_mut();
            if (*render).GetBuffer(n, &mut ptr) < 0 || ptr.is_null() {
                continue;
            }
            let buf = std::slice::from_raw_parts_mut(ptr as *mut f32, n as usize * 2);
            match mix.lock() {
                Ok(mut m) => m.fill(buf),
                Err(_) => buf.fill(0.0),
            }
            (*render).ReleaseBuffer(n, 0);
        }
    }
}

/// Elsewhere: macroquad, loading a whole track when it starts.
#[cfg(not(windows))]
pub struct Out {
    sounds: Vec<(Id, macroquad::audio::Sound)>,
    next: Id,
}

#[cfg(not(windows))]
impl Out {
    pub fn new() -> Option<Out> {
        Some(Out { sounds: Vec::new(), next: 1 })
    }

    pub fn play(&mut self, path: &Path) -> Option<Id> {
        use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams};
        use std::future::Future;
        let bytes = std::fs::read(path).ok()?;
        // Ready at once on desktop.
        let mut f = std::pin::pin!(load_sound_from_bytes(&bytes));
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        let std::task::Poll::Ready(Ok(s)) = f.as_mut().poll(&mut cx) else { return None };
        play_sound(&s, PlaySoundParams { looped: true, volume: 0.0 });
        let id = self.next;
        self.next += 1;
        self.sounds.push((id, s));
        Some(id)
    }

    pub fn set_volume(&mut self, id: Id, vol: f32) {
        if let Some((_, s)) = self.sounds.iter().find(|(i, _)| *i == id) {
            macroquad::audio::set_sound_volume(s, vol);
        }
    }

    pub fn stop(&mut self, id: Id) {
        if let Some(k) = self.sounds.iter().position(|(i, _)| *i == id) {
            macroquad::audio::stop_sound(&self.sounds[k].1);
            self.sounds.remove(k);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tracks() -> Vec<PathBuf> {
        let mut v = Vec::new();
        for l in ["ship", "explore", "chase", "boss"] {
            if let Ok(rd) = std::fs::read_dir(Path::new("assets/music").join(l)) {
                v.extend(rd.flatten().map(|e| e.path()).filter(|p| p.extension().map(|x| x == "ogg" || x == "wav").unwrap_or(false)));
            }
        }
        v
    }

    #[test]
    fn every_track_streams_and_loops() {
        for p in tracks() {
            let mut t = Track::open(&p).unwrap_or_else(|| panic!("{p:?} won't open"));
            assert_eq!(t.rate, 44100, "{p:?} isn't 44.1 kHz");
            let mut buf = Vec::new();
            let mut frames = 0usize;
            // 400 s is longer than any track, so this must come round again.
            while frames < 44100 * 400 {
                buf.clear();
                assert!(t.next(&mut buf), "{p:?} stopped decoding");
                frames += buf.len() / 2;
            }
            let mut peak = 0.0f32;
            for _ in 0..200 {
                buf.clear();
                assert!(t.next(&mut buf), "{p:?} didn't loop");
                peak = buf.iter().fold(peak, |a, &x| a.max(x.abs()));
            }
            assert!(peak > 0.01, "{p:?} is silent after looping");
        }
    }

    #[cfg(windows)]
    #[test]
    fn the_mix_ramps_and_falls_silent() {
        let Some(p) = tracks().into_iter().next() else { return };
        let mut m = wasapi::test_mix(&p);
        let mut out = vec![0.0f32; 4096 * 2];
        m.fill(&mut out);
        assert!(out.iter().all(|&x| x == 0.0), "a voice at gain 0 is heard");
        m.set_all(0.8);
        let mut loud = 0.0f32;
        for _ in 0..20 {
            m.fill(&mut out);
            loud = out.iter().fold(loud, |a, &x| a.max(x.abs()));
        }
        assert!(loud > 0.01, "a voice at gain 0.8 is silent");
        // The first sample of a ramp starts from the old gain, so turning down doesn't click.
        m.set_all(0.0);
        m.fill(&mut out);
        m.fill(&mut out);
        assert!(out.iter().all(|&x| x == 0.0), "a voice at gain 0 is still heard");
    }
}
