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
use windows::{
    Foundation::TypedEventHandler,
    Graphics::Imaging::{BitmapBounds, BitmapPixelFormat, SoftwareBitmap},
    Media::{
        Capture::{
            Frames::{
                MediaFrameArrivedEventArgs, MediaFrameReader, MediaFrameReaderStartStatus,
                MediaFrameSourceKind,
            },
            MediaCapture, MediaCaptureInitializationSettings, MediaCaptureMemoryPreference,
            MediaCaptureSharingMode, MediaStreamType, StreamingCaptureMode,
        },
        FaceAnalysis::FaceDetector,
    },
    Storage::Streams::{Buffer, DataReader, DataWriter},
    Win32::{
        System::WinRT::{RO_INIT_SINGLETHREADED, RoInitialize, RoUninitialize},
        UI::WindowsAndMessaging::{
            DispatchMessageW, MSG, PM_REMOVE, PeekMessageW, TranslateMessage,
        },
    },
};

type Choices = [[u8; 8]; 3];
const UNAVAILABLE: &str = "摄像头不可用，请检查连接、占用和系统权限，或手动捏脸。";
const DETECTION: &str = "此设备暂时无法分析照片，请手动捏脸。";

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

struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        // SAFETY: paired with successful RoInitialize on this worker thread.
        unsafe { RoUninitialize() }
    }
}

// Keep consent prompts and WinRT completions moving without blocking the game's UI.
fn pump() {
    let mut msg = MSG::default();
    // SAFETY: the worker owns this STA and dispatches its own message queue.
    unsafe {
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    thread::sleep(Duration::from_millis(7));
}

// Handles both IAsyncAction and IAsyncOperation<T>. WinRT AsyncStatus::Started == 0.
macro_rules! wait {
    ($control:expr, $start:expr, $error:expr) => {{
        let op = ($start).map_err(|_| $error)?;
        let since = Instant::now();
        while op.Status().map_err(|_| $error)?.0 == 0 {
            if $control.stop.load(Ordering::Acquire) || since.elapsed() > Duration::from_secs(12) {
                let _ = op.Cancel();
                return Err($error.into());
            }
            pump();
        }
        op.GetResults().map_err(|_| $error)?
    }};
}

struct Stream {
    capture: MediaCapture,
    reader: Option<(MediaFrameReader, i64)>,
}

impl Drop for Stream {
    fn drop(&mut self) {
        if let Some((reader, token)) = self.reader.take() {
            if let Ok(stop) = reader.StopAsync() {
                let since = Instant::now();
                while stop.Status().is_ok_and(|s| s.0 == 0)
                    && since.elapsed() < Duration::from_secs(1)
                {
                    pump();
                }
                let _ = stop.GetResults();
            }
            let _ = reader.RemoveFrameArrived(token);
            let _ = reader.Close();
        }
        let _ = self.capture.Close();
    }
}

fn run(control: &Control) -> Result<Choices, String> {
    // SAFETY: this is a dedicated, newly created thread. Capture stays in its STA.
    unsafe { RoInitialize(RO_INIT_SINGLETHREADED) }.map_err(|_| UNAVAILABLE)?;
    let _apartment = Apartment;
    let shot = capture(control)?;
    // The stream has closed before any face analysis begins.
    if control.stop.load(Ordering::Acquire) {
        return Err("已取消拍照。".into());
    }
    let gray = shot.gray_bitmap().map_err(|_| DETECTION)?;
    let detector = wait!(control, FaceDetector::CreateAsync(), DETECTION);
    let faces = wait!(control, detector.DetectFacesAsync(&gray), DETECTION);
    match faces.Size().map_err(|_| DETECTION)? {
        0 => Err("没有找到正脸，请靠近、面向亮处重拍，或手动捏脸。".into()),
        1 => {
            let bounds = faces
                .GetAt(0)
                .and_then(|f| f.FaceBox())
                .map_err(|_| DETECTION)?;
            suggest(&shot, bounds)
        }
        _ => Err("画面中有多个人，请单独入镜后重拍，或手动捏脸。".into()),
    }
}

fn capture(control: &Control) -> Result<Frame, String> {
    let settings = MediaCaptureInitializationSettings::new().map_err(|_| UNAVAILABLE)?;
    settings
        .SetStreamingCaptureMode(StreamingCaptureMode::Video)
        .and_then(|_| settings.SetMemoryPreference(MediaCaptureMemoryPreference::Cpu))
        .and_then(|_| settings.SetSharingMode(MediaCaptureSharingMode::SharedReadOnly))
        .map_err(|_| UNAVAILABLE)?;
    if control.stop.load(Ordering::Acquire) {
        return Err("已取消拍照。".into());
    }
    let mut stream = Stream {
        capture: MediaCapture::new().map_err(|_| UNAVAILABLE)?,
        reader: None,
    };
    wait!(
        control,
        stream.capture.InitializeWithSettingsAsync(&settings),
        UNAVAILABLE
    );
    let source = stream
        .capture
        .FrameSources()
        .map_err(|_| UNAVAILABLE)?
        .into_iter()
        .filter_map(|entry| {
            let src = entry.Value().ok()?;
            let info = src.Info().ok()?;
            if info.SourceKind().ok()? != MediaFrameSourceKind::Color {
                return None;
            }
            match info.MediaStreamType().ok()? {
                MediaStreamType::VideoPreview => Some((0, src)),
                MediaStreamType::VideoRecord => Some((1, src)),
                _ => None,
            }
        })
        .min_by_key(|(order, _)| *order)
        .ok_or(UNAVAILABLE)?
        .1;
    let reader = wait!(
        control,
        stream.capture.CreateFrameReaderAsync(&source),
        UNAVAILABLE
    );
    // Acquire inside the Windows callback. Keep just the latest CPU bitmap and
    // release superseded buffers immediately, even if the UI stops repainting.
    let available = Arc::new(Mutex::new(None::<SoftwareBitmap>));
    let pending = available.clone();
    let on_frame =
        TypedEventHandler::<MediaFrameReader, MediaFrameArrivedEventArgs>::new(move |sender, _| {
            let Ok(reference) = sender.ok()?.TryAcquireLatestFrame() else {
                return Ok(());
            };
            let image = reference.VideoMediaFrame().and_then(|v| v.SoftwareBitmap());
            let _ = reference.Close();
            if let Ok(image) = image {
                let old = pending
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .replace(image);
                if let Some(old) = old {
                    let _ = old.Close();
                }
            }
            Ok(())
        });
    let token = reader.FrameArrived(&on_frame).map_err(|_| UNAVAILABLE)?;
    stream.reader = Some((reader.clone(), token));
    if wait!(control, reader.StartAsync(), UNAVAILABLE) != MediaFrameReaderStartStatus::Success {
        return Err(UNAVAILABLE.into());
    }
    let started = Instant::now();
    let mut last = started;
    loop {
        pump();
        if control.stop.load(Ordering::Acquire) {
            return Err("已取消拍照。".into());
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
        let Some(bitmap) = available.lock().map_err(|_| UNAVAILABLE)?.take() else {
            continue;
        };
        let next = Frame::from_bitmap(&bitmap);
        let _ = bitmap.Close();
        let next = next.map_err(|_| "无法读取相机画面，请更换摄像头或手动捏脸。")?;
        last = Instant::now();
        if control.snap.load(Ordering::Acquire) {
            return Ok(next);
        }
        *control.latest.lock().map_err(|_| UNAVAILABLE)? = Some(next);
    }
}

impl Frame {
    fn from_bitmap(bitmap: &SoftwareBitmap) -> windows::core::Result<Self> {
        let image = if bitmap.BitmapPixelFormat()? == BitmapPixelFormat::Bgra8 {
            bitmap.clone()
        } else {
            SoftwareBitmap::Convert(bitmap, BitmapPixelFormat::Bgra8)?
        };
        let w = image.PixelWidth()? as u32;
        let h = image.PixelHeight()? as u32;
        if !(1..=8192).contains(&w) || !(1..=8192).contains(&h) {
            return Err(windows::core::Error::empty());
        }
        let len = w * h * 4;
        let buffer = Buffer::Create(len)?;
        image.CopyToBuffer(&buffer)?;
        let mut bytes = vec![0; len as usize];
        DataReader::FromBuffer(&buffer)?.ReadBytes(&mut bytes)?;
        Ok(Self::mirror_bgra(w, h, &bytes))
    }

    fn mirror_bgra(w: u32, h: u32, bytes: &[u8]) -> Self {
        let edge = w.max(h);
        let width = (w * edge.min(640) / edge).max(1);
        let height = (h * edge.min(640) / edge).max(1);
        let mut rgba = Vec::with_capacity((width * height * 4) as usize);
        for y in 0..height {
            let row = (y * h / height) * w;
            for x in (0..width).rev() {
                let i = ((row + x * w / width) * 4) as usize;
                rgba.extend_from_slice(&[bytes[i + 2], bytes[i + 1], bytes[i], 255]);
            }
        }
        Self {
            width,
            height,
            rgba,
        }
    }

    fn gray_bitmap(&self) -> windows::core::Result<SoftwareBitmap> {
        let gray: Vec<u8> = self
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .map(|rgb| luma(rgb) as u8)
            .collect();
        let writer = DataWriter::new()?;
        writer.WriteBytes(&gray)?;
        SoftwareBitmap::CreateCopyFromBuffer(
            &writer.DetachBuffer()?,
            BitmapPixelFormat::Gray8,
            self.width as i32,
            self.height as i32,
        )
    }
}

fn luma(rgb: &[u8]) -> f32 {
    0.299 * rgb[0] as f32 + 0.587 * rgb[1] as f32 + 0.114 * rgb[2] as f32
}

// Windows supplies a face rectangle, not landmarks. Read small regions in
// percentages of that rectangle so guesses scale with distance to the camera.
struct Portrait<'a> {
    image: &'a Frame,
    face: BitmapBounds,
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
            let py = self.face.Y as i32 + (j * self.face.Height as i32) / 100;
            if !(0..self.image.height as i32).contains(&py) {
                continue;
            }
            for i in x..x + w {
                let px = self.face.X as i32 + (i * self.face.Width as i32) / 100;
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

fn suggest(shot: &Frame, face: BitmapBounds) -> Result<Choices, String> {
    if face.Width.min(face.Height) < 60
        || face.X.saturating_add(face.Width) > shot.width
        || face.Y.saturating_add(face.Height) > shot.height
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

    fn synthetic() -> (Frame, BitmapBounds) {
        let mut frame = Frame {
            width: 160,
            height: 180,
            rgba: vec![255; 160 * 180 * 4],
        };
        let face = BitmapBounds {
            X: 30,
            Y: 40,
            Width: 100,
            Height: 100,
        };
        paint(&mut frame, 30, 40, 100, 100, [191, 156, 124]);
        paint(&mut frame, 40, 25, 80, 17, [28, 28, 28]);
        paint(&mut frame, 50, 75, 14, 6, [12, 13, 19]);
        paint(&mut frame, 96, 75, 14, 6, [12, 13, 19]);
        paint(&mut frame, 52, 157, 56, 18, [20, 80, 205]);
        (frame, face)
    }

    #[test]
    fn mirror_converts_and_preserves_aspect() {
        let frame = Frame::mirror_bgra(2, 1, &[1, 2, 3, 0, 4, 5, 6, 0]);
        assert_eq!(frame.rgba, [6, 5, 4, 255, 3, 2, 1, 255]);
        let frame = Frame::mirror_bgra(1280, 720, &vec![0; 1280 * 720 * 4]);
        assert_eq!(
            (frame.width, frame.height, frame.rgba.len()),
            (640, 360, 640 * 360 * 4)
        );
    }

    #[test]
    fn winrt_can_process_a_synthetic_frame_without_a_camera() -> Result<(), String> {
        // SAFETY: the test thread balances its own successful WinRT initialization.
        unsafe { RoInitialize(RO_INIT_SINGLETHREADED) }.map_err(|_| DETECTION)?;
        let _apartment = Apartment;
        let mut blank = synthetic().0;
        blank.rgba.fill(140);
        let gray = blank.gray_bitmap().map_err(|_| DETECTION)?;
        let round_trip = Frame::from_bitmap(&gray).map_err(|_| DETECTION)?;
        assert_eq!(round_trip.rgba.len(), blank.rgba.len());
        if FaceDetector::IsSupported().unwrap_or(false) {
            let control = Control::default();
            let detector = wait!(control, FaceDetector::CreateAsync(), DETECTION);
            let faces = wait!(control, detector.DetectFacesAsync(&gray), DETECTION);
            assert_eq!(faces.Size().map_err(|_| DETECTION)?, 0);
        }
        Ok(())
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
                BitmapBounds {
                    Width: 18,
                    ..bounds
                }
            )
            .is_err()
        );
        assert!(
            suggest(
                &frame,
                BitmapBounds {
                    X: u32::MAX,
                    ..bounds
                }
            )
            .is_err()
        );
        frame.rgba.fill(0);
        assert!(suggest(&frame, bounds).is_err());
    }
}
