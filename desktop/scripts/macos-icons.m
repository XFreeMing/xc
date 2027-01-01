// Compile the existing pixel-art icon into the representations iconutil expects.
// Use exact source sizes where possible, and integer nearest-neighbor scaling
// for large Retina sizes so the edges stay crisp at every Dock magnification.
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <ImageIO/ImageIO.h>

static bool writeIcon(CGImageRef source, size_t size, NSURL *url) {
    CGColorSpaceRef rgb = CGColorSpaceCreateDeviceRGB();
    CGContextRef dst = CGBitmapContextCreate(NULL, size, size, 8, 0, rgb,
                                              (CGBitmapInfo)kCGImageAlphaPremultipliedLast);
    CGColorSpaceRelease(rgb);
    if (!dst) return false;
    CGContextSetInterpolationQuality(dst, kCGInterpolationNone);
    CGContextDrawImage(dst, CGRectMake(0, 0, size, size), source);
    CGImageRef image = CGBitmapContextCreateImage(dst);
    CGContextRelease(dst);
    if (!image) return false;
    CGImageDestinationRef png = CGImageDestinationCreateWithURL(
        (__bridge CFURLRef)url, CFSTR("public.png"), 1, NULL);
    bool ok = false;
    if (png) {
        CGImageDestinationAddImage(png, image, NULL);
        ok = CGImageDestinationFinalize(png);
        CFRelease(png);
    }
    CGImageRelease(image);
    return ok;
}

int main(int argc, const char *argv[]) {
    @autoreleasepool {
        if (argc != 3) return 1;
        NSURL *input = [NSURL fileURLWithPath:@(argv[1])];
        NSURL *folder = [NSURL fileURLWithPath:@(argv[2]) isDirectory:YES];
        CGImageSourceRef ico = CGImageSourceCreateWithURL((__bridge CFURLRef)input, NULL);
        if (!ico) return 1;
        NSMutableDictionary *sources = [NSMutableDictionary dictionary];
        size_t largest = 0;
        for (size_t i = 0; i < CGImageSourceGetCount(ico); ++i) {
            CGImageRef image = CGImageSourceCreateImageAtIndex(ico, i, NULL);
            if (!image) continue;
            size_t w = CGImageGetWidth(image);
            if (w == CGImageGetHeight(image)) {
                sources[@(w)] = CFBridgingRelease(image);
                largest = MAX(largest, w);
            } else {
                CGImageRelease(image);
            }
        }
        CFRelease(ico);
        if (!largest) return 1;
        for (NSNumber *side in @[@16, @32, @128, @256, @512]) {
            for (int scale = 1; scale <= 2; ++scale) {
                size_t width = side.unsignedIntegerValue * scale;
                NSString *name = [NSString stringWithFormat:@"icon_%@x%@%@.png",
                                  side, side, scale == 1 ? @"" : @"@2x"];
                id source = sources[@(width)] ?: sources[@(largest)];
                if (!writeIcon((__bridge CGImageRef)source, width,
                               [folder URLByAppendingPathComponent:name])) return 1;
            }
        }
        return 0;
    }
}
