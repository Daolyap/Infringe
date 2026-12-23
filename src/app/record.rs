//! Trailer capture: F6 records the game's own 640x360 frames (no HUD, no cursor) as numbered
//! PNGs, written on a background thread so the game keeps its frame rate. F2 hides the HUD on
//! screen too. Turn a take into a video with
//!   ffmpeg -framerate 60 -i f_%05d.png -vf scale=1920:1080:flags=neighbor -pix_fmt yuv420p take.mp4

use std::path::PathBuf;
use std::sync::mpsc::{sync_channel, SyncSender, TrySendError};
use std::thread::JoinHandle;

pub struct Recorder {
    tx: Option<SyncSender<Vec<u8>>>,
    worker: Option<JoinHandle<()>>,
    pub frames: u32,
    pub dropped: u32,
    pub dir: PathBuf,
}

impl Recorder {
    pub fn new() -> Recorder {
        Recorder { tx: None, worker: None, frames: 0, dropped: 0, dir: PathBuf::new() }
    }

    pub fn on(&self) -> bool {
        self.tx.is_some()
    }

    /// Start a new take in `trailer/take_<n>/` beside where the game was started.
    pub fn start(&mut self, w: u32, h: u32) {
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        self.dir = PathBuf::from("trailer").join(format!("take_{}", stamp));
        if std::fs::create_dir_all(&self.dir).is_err() {
            return;
        }
        let (tx, rx) = sync_channel::<Vec<u8>>(240);
        let dir = self.dir.clone();
        self.worker = Some(std::thread::spawn(move || {
            let mut i = 0u32;
            for buf in rx {
                let _ = image::save_buffer(dir.join(format!("f_{:05}.png", i)), &buf, w, h, image::ExtendedColorType::Rgba8);
                i += 1;
            }
        }));
        self.tx = Some(tx);
        self.frames = 0;
        self.dropped = 0;
    }

    /// Queue one frame (RGBA bytes). If the writer falls behind, the frame is dropped and counted.
    pub fn push(&mut self, rgba: &[u8]) {
        let Some(tx) = &self.tx else { return };
        match tx.try_send(rgba.to_vec()) {
            Ok(()) => self.frames += 1,
            Err(TrySendError::Full(_)) => self.dropped += 1,
            Err(TrySendError::Disconnected(_)) => self.tx = None,
        }
    }

    /// Stop; the writer finishes what is queued in the background.
    pub fn stop(&mut self) {
        self.tx = None;
        self.worker = None;
    }
}
