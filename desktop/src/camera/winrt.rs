use super::*;
use windows::{
    Foundation::TypedEventHandler,
    Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap},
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

pub(super) fn run(control: &Control) -> Result<Choices, String> {
    // SAFETY: this is a dedicated, newly created thread. Capture stays in its STA.
    unsafe { RoInitialize(RO_INIT_SINGLETHREADED) }.map_err(|_| UNAVAILABLE)?;
    let _apartment = Apartment;
    let shot = capture(control)?;
    // The stream has closed before any face analysis begins.
    if control.stop.load(Ordering::Acquire) {
        return Err(CANCELLED.into());
    }
    let gray = shot.gray_bitmap().map_err(|_| DETECTION)?;
    let detector = wait!(control, FaceDetector::CreateAsync(), DETECTION);
    let faces = wait!(control, detector.DetectFacesAsync(&gray), DETECTION);
    match faces.Size().map_err(|_| DETECTION)? {
        0 => Err(NO_FACE.into()),
        1 => {
            let bounds = faces
                .GetAt(0)
                .and_then(|f| f.FaceBox())
                .map_err(|_| DETECTION)?;
            suggest(
                &shot,
                Bounds {
                    x: bounds.X,
                    y: bounds.Y,
                    width: bounds.Width,
                    height: bounds.Height,
                },
            )
        }
        _ => Err(MANY_FACES.into()),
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
        return Err(CANCELLED.into());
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
    preview(control, pump, || {
        let Some(bitmap) = available.lock().map_err(|_| UNAVAILABLE)?.take() else {
            return Ok(None);
        };
        let next = Frame::from_bitmap(&bitmap);
        let _ = bitmap.Close();
        next.map(Some)
            .map_err(|_| "无法读取相机画面，请更换摄像头或手动捏脸。".into())
    })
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
        Ok(Self::mirror_bgra(w, h, w as usize * 4, &bytes))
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

#[test]
fn winrt_can_process_a_synthetic_frame_without_a_camera() -> Result<(), String> {
    // SAFETY: the test thread balances its own successful WinRT initialization.
    unsafe { RoInitialize(RO_INIT_SINGLETHREADED) }.map_err(|_| DETECTION)?;
    let _apartment = Apartment;
    let mut blank = super::tests::synthetic().0;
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
