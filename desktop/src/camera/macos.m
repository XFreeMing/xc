// Camera frames remain in memory and are consumed synchronously on the preview worker.
#import <AVFoundation/AVFoundation.h>
#import <Vision/Vision.h>

int wa_camera_permission(bool request) {
    @autoreleasepool {
        // A missing usage string would make macOS terminate the process.
        NSString *reason = [NSBundle.mainBundle objectForInfoDictionaryKey:@"NSCameraUsageDescription"];
        if (!reason.length) return -1;
        AVAuthorizationStatus status = [AVCaptureDevice authorizationStatusForMediaType:AVMediaTypeVideo];
        if (status == AVAuthorizationStatusNotDetermined) {
            if (request) {
                [AVCaptureDevice requestAccessForMediaType:AVMediaTypeVideo completionHandler:^(BOOL granted) { (void)granted; }];
            }
            return 0;
        }
        return status == AVAuthorizationStatusAuthorized ? 1 : -1;
    }
}

@interface WordArmyCamera : NSObject <AVCaptureVideoDataOutputSampleBufferDelegate> {
    CVPixelBufferRef _pending;
}
@property(nonatomic, strong) AVCaptureSession *session;
- (CVPixelBufferRef)takeFrame CF_RETURNS_RETAINED;
- (void)stop;
@end

@implementation WordArmyCamera
- (void)captureOutput:(AVCaptureOutput *)output didOutputSampleBuffer:(CMSampleBufferRef)sample
       fromConnection:(AVCaptureConnection *)connection {
    @synchronized (self) {
        CVPixelBufferRelease(_pending);
        _pending = CVPixelBufferRetain(CMSampleBufferGetImageBuffer(sample));
    }
}

- (CVPixelBufferRef)takeFrame {
    @synchronized (self) {
        CVPixelBufferRef frame = _pending;
        _pending = NULL;
        return frame;
    }
}

- (void)dealloc {
    CVPixelBufferRelease(_pending);
}

- (void)stop {
    // The only output is the video stream. Disconnect it before releasing its delegate.
    AVCaptureVideoDataOutput *output = (AVCaptureVideoDataOutput *)_session.outputs.firstObject;
    [output setSampleBufferDelegate:nil queue:NULL];
    [_session stopRunning];
}
@end

void *wa_camera_open(void) {
    @autoreleasepool {
        AVCaptureDevice *device = [AVCaptureDevice defaultDeviceWithMediaType:AVMediaTypeVideo];
        if (!device) return NULL;
        AVCaptureDeviceInput *input = [AVCaptureDeviceInput deviceInputWithDevice:device error:nil];
        AVCaptureSession *session = [AVCaptureSession new];
        if (!input || ![session canAddInput:input]) return NULL;
        [session addInput:input];
        if ([session canSetSessionPreset:AVCaptureSessionPreset640x480]) {
            session.sessionPreset = AVCaptureSessionPreset640x480;
        }
        AVCaptureVideoDataOutput *output = [AVCaptureVideoDataOutput new];
        output.videoSettings = @{(NSString *)kCVPixelBufferPixelFormatTypeKey: @(kCVPixelFormatType_32BGRA)};
        output.alwaysDiscardsLateVideoFrames = YES;
        if (![session canAddOutput:output]) return NULL;
        [session addOutput:output];

        WordArmyCamera *camera = [WordArmyCamera new];
        camera.session = session;
        [output setSampleBufferDelegate:camera queue:dispatch_queue_create("word-army.video", DISPATCH_QUEUE_SERIAL)];
        [session startRunning];
        if (!session.running) {
            [camera stop];
            return NULL;
        }
        return (__bridge_retained void *)camera;
    }
}

void wa_camera_close(void *handle) {
    @autoreleasepool {
        WordArmyCamera *camera = (__bridge_transfer WordArmyCamera *)handle;
        [camera stop];
    }
}

typedef void (*ReadFrame)(void *context, uint32_t width, uint32_t height, size_t stride, const uint8_t *bytes);

bool wa_camera_read(void *handle, void *context, ReadFrame read) {
    @autoreleasepool {
        WordArmyCamera *camera = (__bridge WordArmyCamera *)handle;
        CVPixelBufferRef frame = [camera takeFrame];
        if (!frame) return camera.session.running;
        bool ok = CVPixelBufferLockBaseAddress(frame, kCVPixelBufferLock_ReadOnly) == kCVReturnSuccess;
        if (ok) {
            size_t width = CVPixelBufferGetWidth(frame), height = CVPixelBufferGetHeight(frame);
            size_t stride = CVPixelBufferGetBytesPerRow(frame);
            const uint8_t *data = CVPixelBufferGetBaseAddress(frame);
            ok = data && width && height && width <= 8192 && height <= 8192 && stride >= width * 4
                && stride <= CVPixelBufferGetDataSize(frame) / height
                && CVPixelBufferGetPixelFormatType(frame) == kCVPixelFormatType_32BGRA;
            if (ok) read(context, (uint32_t)width, (uint32_t)height, stride, data);
            CVPixelBufferUnlockBaseAddress(frame, kCVPixelBufferLock_ReadOnly);
        }
        CVPixelBufferRelease(frame);
        return ok;
    }
}

// Only invoked after the student takes a photo. Return the number of faces, or -1 on failure.
int wa_camera_detect(const uint8_t *pixels, uint32_t width, uint32_t height, double rect[4]) {
    @autoreleasepool {
        NSData *rgba = [NSData dataWithBytes:pixels length:width * height * 4];
        CGDataProviderRef data = CGDataProviderCreateWithCFData((__bridge CFDataRef)rgba);
        CGColorSpaceRef rgb = CGColorSpaceCreateDeviceRGB();
        CGImageRef image = CGImageCreate(width, height, 8, 32, width * 4, rgb,
            kCGImageAlphaNoneSkipLast | kCGBitmapByteOrder32Big, data, NULL, false, kCGRenderingIntentDefault);
        CGColorSpaceRelease(rgb);
        CGDataProviderRelease(data);
        if (!image) return -1;

        VNImageRequestHandler *handler = [[VNImageRequestHandler alloc] initWithCGImage:image options:@{}];
        VNDetectFaceRectanglesRequest *request = [VNDetectFaceRectanglesRequest new];
        BOOL success = [handler performRequests:@[request] error:nil];
        CGImageRelease(image);
        if (!success) return -1;
        if (request.results.count == 1) {
            CGRect box = request.results.firstObject.boundingBox;
            rect[0] = box.origin.x;
            rect[1] = box.origin.y;
            rect[2] = box.size.width;
            rect[3] = box.size.height;
        }
        return (int)request.results.count;
    }
}
