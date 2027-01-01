//! Optional, local camera session. No recording, image files or face identifiers.
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, TryRecvError},
    },
    thread,
    time::{Duration, Instant},
};
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod winrt;
#[cfg(target_os = "macos")]
use macos::run;
#[cfg(windows)]
use winrt::run;

#[cfg(not(any(windows, target_os = "macos")))]
fn run(_: &Control) -> Result<Choices, String> {
    Err(UNAVAILABLE.into())
}

type Choices = [[u8; 8]; 3];
const UNAVAILABLE: &str = "摄像头不可用，请检查连接、占用和系统权限，或手动捏脸。";
const DETECTION: &str = "此设备暂时无法分析照片，请手动捏脸。";
const CANCELLED: &str = "已取消拍照。";
const NO_FACE: &str = "没有找到正脸，请靠近、面向亮处重拍，或手动捏脸。";
const MANY_FACES: &str = "画面中有多个人，请单独入镜后重拍，或手动捏脸。";

#[derive(Clone)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

#[derive(Default)]
struct Control {
    latest: Mutex<Option<Frame>>,
    snap: AtomicBool,
    stop: AtomicBool,
}

pub struct Camera {
    control: Arc<Control>,
    result: Receiver<Result<Choices, String>>,
}

impl Camera {
    /// Call only in response to the student's explicit camera button.
    pub fn open() -> Self {
        let control = Arc::new(Control::default());
        let state = control.clone();
        let (tx, result) = mpsc::channel();
        let _ = thread::Builder::new()
            .name("avatar-preview".into())
            .spawn(move || {
                let answer = run(&state);
                if let Ok(mut frame) = state.latest.lock() {
                    *frame = None;
                }
                let _ = tx.send(answer);
            });
        Self { control, result }
    }

    /// Most recent mirrored image, or None when no new frame has arrived.
    pub fn preview(&self) -> Option<Frame> {
        self.control.latest.try_lock().ok()?.take()
    }

    pub fn snap(&self) {
        self.control.snap.store(true, Ordering::Release);
    }

    /// Poll while previewing, including before snap, to catch startup errors.
    pub fn result(&self) -> Option<Result<Choices, String>> {
        match self.result.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err(UNAVAILABLE.into())),
        }
    }
}

impl Drop for Camera {
    fn drop(&mut self) {
        self.control.stop.store(true, Ordering::Release);
    }
}

fn preview(
    control: &Control,
    pump: impl Fn(),
    mut read: impl FnMut() -> Result<Option<Frame>, String>,
) -> Result<Frame, String> {
    let started = Instant::now();
    let mut last = started;
    loop {
        pump();
        if control.stop.load(Ordering::Acquire) {
            return Err(CANCELLED.into());
        }
        if started.elapsed() > Duration::from_secs(90) {
            return Err("取景超时，摄像头已关闭。请重新开始或手动捏脸。".into());
        }
        if last.elapsed() > Duration::from_secs(6) {
            return Err(UNAVAILABLE.into());
        }
        if last.elapsed() < Duration::from_millis(65) {
            continue;
        }
        let Some(next) = read()? else {
            continue;
        };
        last = Instant::now();
        if control.snap.load(Ordering::Acquire) {
            return Ok(next);
        }
        *control.latest.lock().map_err(|_| UNAVAILABLE)? = Some(next);
    }
}

impl Frame {
    fn mirror_bgra(w: u32, h: u32, stride: usize, bytes: &[u8]) -> Self {
        let edge = w.max(h);
        let width = (w * edge.min(640) / edge).max(1);
        let height = (h * edge.min(640) / edge).max(1);
        let mut rgba = Vec::with_capacity((width * height * 4) as usize);
        for y in 0..height {
            let row = (y * h / height) as usize * stride;
            for x in (0..width).rev() {
                let i = row + (x * w / width) as usize * 4;
                rgba.extend_from_slice(&[bytes[i + 2], bytes[i + 1], bytes[i], 255]);
            }
        }
        Self {
            width,
            height,
            rgba,
        }
    }
}

fn luma(rgb: &[u8]) -> f32 {
    0.299 * rgb[0] as f32 + 0.587 * rgb[1] as f32 + 0.114 * rgb[2] as f32
}

#[derive(Clone, Copy)]
struct Bounds {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
}

// Read small regions in percentages of the face rectangle so guesses scale with distance.
struct Portrait<'a> {
    image: &'a Frame,
    face: Bounds,
}

#[derive(Default)]
struct Patch {
    rgb: [f32; 3],
    dark: f32,
    light: f32,
}

impl Portrait<'_> {
    fn patch(&self, x: i32, y: i32, w: i32, h: i32, reference: f32) -> Patch {
        let mut sample = Patch::default();
        let mut n = 0.0;
        for j in y..y + h {
            let py = self.face.y as i32 + (j * self.face.height as i32) / 100;
            if !(0..self.image.height as i32).contains(&py) {
                continue;
            }
            for i in x..x + w {
                let px = self.face.x as i32 + (i * self.face.width as i32) / 100;
                if !(0..self.image.width as i32).contains(&px) {
                    continue;
                }
                let start = 4 * (py as usize * self.image.width as usize + px as usize);
                let pixel = &self.image.rgba[start..start + 3];
                for (total, value) in sample.rgb.iter_mut().zip(pixel) {
                    *total += *value as f32;
                }
                let brightness = luma(pixel);
                if brightness < reference * 0.72 {
                    sample.dark += 1.0;
                }
                if brightness > (reference + 24.0).min(232.0) {
                    sample.light += 1.0;
                }
                n += 1.0;
            }
        }
        if n > 0.0 {
            for channel in &mut sample.rgb {
                *channel /= n;
            }
            sample.dark /= n;
            sample.light /= n;
        }
        sample
    }
}

fn suggest(shot: &Frame, face: Bounds) -> Result<Choices, String> {
    if face.width.min(face.height) < 60
        || face.x.saturating_add(face.width) > shot.width
        || face.y.saturating_add(face.height) > shot.height
    {
        return Err("请靠近镜头，让头部完整入镜，再拍一次。".into());
    }
    let portrait = Portrait { image: shot, face };
    let cheek = |x| {
        let [r, g, b] = portrait.patch(x, 50, 15, 15, 0.0).rgb;
        0.299 * r + 0.587 * g + 0.114 * b
    };
    let skin = (cheek(17) + cheek(68)) / 2.0;
    if !(36.0..=245.0).contains(&skin) {
        return Err("面部过暗或过亮，请调整光线后重拍，或手动捏脸。".into());
    }
    let area = |x, y, w, h| portrait.patch(x, y, w, h, skin);
    let dark = |x, y, w, h| area(x, y, w, h).dark;
    let fringe = dark(20, 0, 60, 17);
    let sides = (dark(-12, 34, 18, 48) + dark(94, 34, 18, 48)) / 2.0;
    let crown = area(24, -16, 52, 18);
    let hair = if fringe > 0.55 {
        1
    } else if sides > 0.5 {
        3
    } else if dark(34, -34, 32, 15) > 0.6 && sides < 0.18 {
        2
    } else {
        0
    };
    let [r, g, b] = crown.rgb;
    let color = if crown.dark < 0.15 {
        if (r - b).abs() < 10.0 { 4 } else { 3 }
    } else if b > r + 7.0 {
        2
    } else if r > g + 20.0 {
        3
    } else if r > b + 11.0 {
        1
    } else {
        0
    };

    let ink = (dark(14, 32, 26, 15) + dark(60, 32, 26, 15)) / 2.0;
    let eye = if ink > 0.33 {
        0
    } else if ink > 0.16 {
        1
    } else if ink > 0.06 {
        2
    } else {
        3
    };
    let bridge = dark(42, 34, 16, 10);
    let glasses = if bridge > 0.32 && ink > 0.16 { 1 } else { 0 };
    let tip = dark(39, 56, 22, 10);
    let nose = if tip > 0.28 {
        3
    } else if tip > 0.13 {
        4
    } else if dark(46, 47, 8, 12) > 0.15 {
        1
    } else {
        0
    };
    let lips = area(32, 70, 36, 16);
    let mouth = if lips.light > 0.09 {
        1
    } else if lips.dark > 0.39 {
        3
    } else if lips.dark > 0.17 {
        4
    } else if lips.dark < 0.055 {
        2
    } else {
        0
    };
    let [r, g, b] = area(22, 117, 56, 18).rgb;
    let shirt = if g > r && g > b {
        2
    } else if b > r {
        1
    } else if r > g + 20.0 && b > g + 10.0 {
        3
    } else {
        0
    };
    let shade = if skin < 87.0 {
        3
    } else if skin < 136.0 {
        2
    } else if skin > 198.0 {
        1
    } else {
        0
    };

    // These are deliberately editable suggestions. The alternate combinations
    // keep the inferred palette but vary ambiguous shapes and expression.
    Ok([
        [hair, eye, nose, mouth, glasses, shirt, color, shade],
        [
            hair + 4,
            eye + 4,
            (nose + 1) % 6,
            mouth,
            glasses,
            shirt,
            color,
            shade,
        ],
        [
            hair + 8,
            eye,
            nose,
            if mouth == 0 { 5 } else { 0 },
            0,
            shirt,
            color,
            shade,
        ],
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paint(frame: &mut Frame, x: u32, y: u32, w: u32, h: u32, rgb: [u8; 3]) {
        for j in y..y + h {
            for i in x..x + w {
                let start = (4 * (j * frame.width + i)) as usize;
                frame.rgba[start..start + 3].copy_from_slice(&rgb);
            }
        }
    }

    pub(super) fn synthetic() -> (Frame, Bounds) {
        let mut frame = Frame {
            width: 160,
            height: 180,
            rgba: vec![255; 160 * 180 * 4],
        };
        let face = Bounds {
            x: 30,
            y: 40,
            width: 100,
            height: 100,
        };
        paint(&mut frame, 30, 40, 100, 100, [191, 156, 124]);
        paint(&mut frame, 40, 25, 80, 17, [28, 28, 28]);
        paint(&mut frame, 50, 75, 14, 6, [12, 13, 19]);
        paint(&mut frame, 96, 75, 14, 6, [12, 13, 19]);
        paint(&mut frame, 52, 157, 56, 18, [20, 80, 205]);
        (frame, face)
    }

    #[test]
    fn mirror_skips_padding_between_bgra_rows() {
        let frame = Frame::mirror_bgra(1, 2, 8, &[1, 2, 3, 0, 9, 9, 9, 9, 4, 5, 6, 0, 9, 9, 9, 9]);
        assert_eq!(frame.rgba, [3, 2, 1, 255, 6, 5, 4, 255]);
    }

    #[test]
    fn mirror_converts_and_preserves_aspect() {
        let frame = Frame::mirror_bgra(2, 1, 8, &[1, 2, 3, 0, 4, 5, 6, 0]);
        assert_eq!(frame.rgba, [6, 5, 4, 255, 3, 2, 1, 255]);
        let frame = Frame::mirror_bgra(1280, 720, 1280 * 4, &vec![0; 1280 * 720 * 4]);
        assert_eq!(
            (frame.width, frame.height, frame.rgba.len()),
            (640, 360, 640 * 360 * 4)
        );
    }

    #[test]
    fn matches_synthetic_regions_and_produces_three_editable_looks() {
        let (mut frame, bounds) = synthetic();
        let first = suggest(&frame, bounds).unwrap();
        assert_eq!(first[0], [0, 1, 0, 2, 0, 1, 0, 0]);
        paint(&mut frame, 45, 40, 70, 17, [28, 28, 28]);
        paint(&mut frame, 44, 72, 26, 15, [14, 17, 20]);
        paint(&mut frame, 69, 96, 22, 10, [35, 15, 12]);
        paint(&mut frame, 62, 110, 36, 8, [255; 3]);
        let next = suggest(&frame, bounds).unwrap();
        assert_eq!(next[0], [1, 0, 3, 1, 0, 1, 0, 0]);
        assert_ne!(next[0], next[1]);
        assert_ne!(next[1], next[2]);
        assert_ne!(next[2], next[0]);
        for choice in next {
            for (index, max) in choice.into_iter().zip([16, 10, 6, 8, 5, 6, 5, 4]) {
                assert!(index < max);
            }
        }
    }

    #[test]
    fn rejects_tiny_or_out_of_bounds_or_black_input() {
        let (mut frame, bounds) = synthetic();
        assert!(
            suggest(
                &frame,
                Bounds {
                    width: 18,
                    ..bounds
                }
            )
            .is_err()
        );
        assert!(
            suggest(
                &frame,
                Bounds {
                    x: u32::MAX,
                    ..bounds
                }
            )
            .is_err()
        );
        frame.rgba.fill(0);
        assert!(suggest(&frame, bounds).is_err());
    }
}
