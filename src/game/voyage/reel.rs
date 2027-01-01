//! Optional silent footage of a controller run. The renderer and UI are
//! identical to the stills. The clock here is simulation time, so a slow
//! readback never changes the speed of a jump or a mechanism.
use std::{
    collections::BTreeMap,
    io::Write,
    path::Path,
    process::{Child, Command, Stdio},
};

#[derive(Default)]
struct Windows {
    spans: BTreeMap<String, u32>,
    end: u32,
    next: Option<u32>,
}

impl Windows {
    fn parse(spec: &str) -> Self {
        let mut spans = BTreeMap::new();
        for cut in spec.split(',') {
            let (label, len) = cut.trim().split_once(':').expect("Expected marker:seconds");
            let seconds = len.parse::<u32>().expect("Use whole seconds");
            let ticks = seconds.checked_mul(60).expect("Too many seconds");
            assert!(
                ticks > 0 && !label.is_empty() && spans.insert(label.into(), ticks).is_none(),
                "Invalid or duplicate marker {label}"
            );
        }
        Self {
            spans,
            ..Default::default()
        }
    }
    fn due(&mut self, tick: u32, marker: Option<&str>) -> bool {
        // A named shot follows the anonymous sample of the same tick.
        // Extend a running window without duplicating the first frame.
        if let Some(len) = marker.and_then(|id| self.spans.remove(id)) {
            if tick >= self.end {
                self.next = Some(tick);
            }
            self.end = self.end.max(tick + len);
        }
        if tick < self.end && self.next.is_some_and(|t| t <= tick) {
            self.next = Some(tick + 2);
            return true;
        }
        false
    }
}

pub(super) struct Reel {
    cuts: Windows,
    encoder: Child,
}

impl Reel {
    pub(super) fn open(dir: Option<&Path>, sheet: &str, size: (u32, u32)) -> Option<Self> {
        let spec = std::env::var("VOYAGE_CLIPS").ok()?;
        if spec.is_empty() {
            return None;
        }
        let cuts = Windows::parse(&spec);
        let out = dir
            .expect("Set SHOTS to a fresh directory for video")
            .join(format!("{sheet}-playtest.mp4"));
        let encoder = Command::new("ffmpeg")
            .args([
                "-nostdin",
                "-loglevel",
                "error",
                "-n",
                "-f",
                "rawvideo",
                "-pix_fmt",
                "rgba",
                "-s",
            ])
            .arg(format!("{}x{}", size.0, size.1))
            .args([
                "-framerate",
                "30",
                "-i",
                "pipe:0",
                "-an",
                "-c:v",
                "libx264",
                "-pix_fmt",
                "yuv420p",
                "-threads",
                "3",
                "-crf",
                "16",
                "-preset",
                "veryfast",
                "-movflags",
                "+faststart",
            ])
            .arg(&out)
            .stdin(Stdio::piped())
            .spawn()
            .expect("VOYAGE_CLIPS requires FFmpeg on PATH");
        println!("Video {}", out.display());
        Some(Self { cuts, encoder })
    }
    pub(super) fn due(&mut self, tick: u32, name: Option<&str>) -> bool {
        self.cuts.due(tick, name)
    }
    pub(super) fn send(&mut self, pixels: &[u8]) {
        self.encoder
            .stdin
            .as_mut()
            .unwrap()
            .write_all(pixels)
            .expect("Failed to send video frame");
    }
    pub(super) fn finish(mut self) {
        drop(self.encoder.stdin.take());
        assert!(
            self.encoder.wait().expect("FFmpeg").success(),
            "Encoder failed"
        );
        assert!(
            self.cuts.spans.is_empty(),
            "Unused markers {:?}",
            self.cuts.spans.keys()
        );
    }
}
impl Drop for Reel {
    fn drop(&mut self) {
        // A failed route should still close the pipe and its child.
        if self.encoder.stdin.take().is_some() {
            let _ = self.encoder.wait();
        }
    }
}

#[test]
fn a_marker_and_a_strip_never_duplicate_a_video_frame() {
    let mut cuts = Windows::parse("first:1,last:2");
    assert!(!cuts.due(5, None));
    assert!(cuts.due(5, Some("first")));
    let mut n = 1;
    for t in 6..=185 {
        if cuts.due(t, None) {
            n += 1;
        }
        if t == 45 {
            assert!(!cuts.due(t, Some("last")));
        }
    }
    assert_eq!(n, 80);
    assert!(cuts.spans.is_empty());
}
