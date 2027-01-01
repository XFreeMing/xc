//! The Objective-C bridge delivers at most one frame per read, on this worker thread.
use super::*;
use std::{ffi::c_void, ptr::NonNull};

unsafe extern "C" {
    fn wa_camera_permission(request: bool) -> i32;
    fn wa_camera_open() -> *mut c_void;
    fn wa_camera_close(handle: *mut c_void);
    fn wa_camera_read(
        handle: *mut c_void,
        context: *mut c_void,
        read: unsafe extern "C" fn(*mut c_void, u32, u32, usize, *const u8),
    ) -> bool;
    fn wa_camera_detect(pixels: *const u8, width: u32, height: u32, rect: *mut f64) -> i32;
}

struct Stream(NonNull<c_void>);

impl Drop for Stream {
    fn drop(&mut self) {
        // SAFETY: this is the unique retained handle returned by wa_camera_open.
        unsafe { wa_camera_close(self.0.as_ptr()) }
    }
}

impl Stream {
    fn read(&self) -> Result<Option<Frame>, String> {
        unsafe extern "C" fn copy(
            context: *mut c_void,
            w: u32,
            h: u32,
            stride: usize,
            data: *const u8,
        ) {
            // SAFETY: the bridge validates and locks the entire BGRA buffer for this
            // synchronous callback. The caller exclusively lends its Option<Frame>.
            unsafe {
                let bytes = std::slice::from_raw_parts(data, stride * h as usize);
                *context.cast::<Option<Frame>>() = Some(Frame::mirror_bgra(w, h, stride, bytes));
            }
        }
        let mut frame: Option<Frame> = None;
        // SAFETY: the stream is live, the bridge never retains the callback or frame.
        if unsafe { wa_camera_read(self.0.as_ptr(), (&raw mut frame).cast(), copy) } {
            Ok(frame)
        } else {
            Err(UNAVAILABLE.into())
        }
    }
}

fn capture(control: &Control) -> Result<Frame, String> {
    let started = Instant::now();
    let mut request = true;
    loop {
        if control.stop.load(Ordering::Acquire) {
            return Err(CANCELLED.into());
        }
        // SAFETY: request permission once, then poll without retaining a Rust callback.
        match unsafe { wa_camera_permission(request) } {
            1 => break,
            0 if started.elapsed() < Duration::from_secs(12) => {
                request = false;
                thread::sleep(Duration::from_millis(100));
            }
            0 => return Err(UNAVAILABLE.into()),
            _ => {
                return Err(
                    "请在「系统设置 → 隐私与安全性 → 摄像头」中允许访问，或手动捏脸。".into(),
                );
            }
        }
    }
    // SAFETY: the bridge returns an owned session or null, only after authorization.
    let stream = Stream(NonNull::new(unsafe { wa_camera_open() }).ok_or(UNAVAILABLE)?);
    preview(
        control,
        || thread::sleep(Duration::from_millis(65)),
        || stream.read(),
    )
}

fn face_bounds(shot: &Frame, [x, y, w, h]: [f64; 4]) -> Bounds {
    // Vision's normalized origin is the lower left. Our mirrored RGBA starts at the top.
    Bounds {
        x: (x * shot.width as f64).round() as u32,
        y: ((1.0 - y - h) * shot.height as f64).round() as u32,
        width: (w * shot.width as f64).round() as u32,
        height: (h * shot.height as f64).round() as u32,
    }
}

fn detect(shot: &Frame) -> Result<Bounds, String> {
    let mut rect = [0.; 4];
    // SAFETY: the bridge reads the contiguous 4-byte pixels synchronously and only
    // writes the four normalized coordinates when exactly one face is present.
    assert_eq!(shot.rgba.len(), (shot.width * shot.height * 4) as usize);
    match unsafe {
        wa_camera_detect(
            shot.rgba.as_ptr(),
            shot.width,
            shot.height,
            rect.as_mut_ptr(),
        )
    } {
        0 => Err(NO_FACE.into()),
        1 => Ok(face_bounds(shot, rect)),
        n if n > 1 => Err(MANY_FACES.into()),
        _ => Err(DETECTION.into()),
    }
}

pub(super) fn run(control: &Control) -> Result<Choices, String> {
    let shot = capture(control)?;
    if control.stop.load(Ordering::Acquire) {
        return Err(CANCELLED.into());
    }
    suggest(&shot, detect(&shot)?)
}

#[test]
fn vision_can_process_a_blank_frame_without_a_camera() {
    let mut blank = super::tests::synthetic().0;
    blank.rgba.fill(140);
    assert_eq!(detect(&blank).err().as_deref(), Some(NO_FACE));
}

#[test]
fn vision_converts_lower_left_coordinates_to_preview_pixels() {
    let shot = super::tests::synthetic().0;
    let b = face_bounds(&shot, [0.25, 0.1, 0.5, 0.5]);
    assert_eq!((b.x, b.y, b.width, b.height), (40, 72, 80, 90));
}

#[test]
fn cancelled_worker_never_requests_access() {
    let control = Control::default();
    control.stop.store(true, Ordering::Release);
    assert_eq!(run(&control).unwrap_err(), CANCELLED);
}
