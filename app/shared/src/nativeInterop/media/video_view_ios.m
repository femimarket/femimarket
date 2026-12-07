// IND PRAC (display layer for decoded frames): on iOS a decoded picture is handed to AVSampleBufferDisplayLayer,
// which composites it straight from the decoder's memory. A picture marked "display immediately" is shown at once,
// which is what a decoder that follows someone else's clock needs: the timeline's clock decides the frame, not the
// layer's.
#import <AVFoundation/AVFoundation.h>
#import "video_view.h"
#import "video_decoder_apple.h"

@interface MediaVideoView : UIView
// The serial of the picture on screen, -1 when the view is black.
@property(nonatomic) int64_t shownSerial;
@end

@implementation MediaVideoView
+ (Class)layerClass {
    return [AVSampleBufferDisplayLayer class];
}
@end

UIView* video_view_create(void) {
    MediaVideoView* view = [[MediaVideoView alloc] initWithFrame:CGRectZero];
    view.backgroundColor = UIColor.blackColor;
    view.userInteractionEnabled = NO;
    view.shownSerial = -1;
    ((AVSampleBufferDisplayLayer*)view.layer).videoGravity = AVLayerVideoGravityResizeAspect;
    return view;
}

void video_view_show(UIView* view, VideoDecoder* decoder) {
    MediaVideoView* video = (MediaVideoView*)view;
    AVSampleBufferVideoRenderer* renderer = ((AVSampleBufferDisplayLayer*)view.layer).sampleBufferRenderer;
    if (decoder == NULL) {
        if (video.shownSerial != -1) [renderer flushWithRemovalOfDisplayedImage:YES completionHandler:nil];
        video.shownSerial = -1;
        return;
    }
    int64_t serial = -1;
    CVPixelBufferRef picture = video_decoder_retain_current(decoder, &serial);
    if (picture == NULL) return;
    if (serial != video.shownSerial) {
        CMVideoFormatDescriptionRef format = NULL;
        CMSampleBufferRef sample = NULL;
        CMSampleTimingInfo timing = {kCMTimeInvalid, kCMTimeZero, kCMTimeInvalid};
        if (CMVideoFormatDescriptionCreateForImageBuffer(NULL, picture, &format) == noErr
            && CMSampleBufferCreateReadyWithImageBuffer(NULL, picture, format, &timing, &sample) == noErr) {
            CFMutableDictionaryRef attachments = (CFMutableDictionaryRef)CFArrayGetValueAtIndex(CMSampleBufferGetSampleAttachmentsArray(sample, true), 0);
            CFDictionarySetValue(attachments, kCMSampleAttachmentKey_DisplayImmediately, kCFBooleanTrue);
            // A renderer that failed (the app came back from the background) takes pictures again once flushed.
            if (renderer.status == AVQueuedSampleBufferRenderingStatusFailed) [renderer flush];
            [renderer enqueueSampleBuffer:sample];
            video.shownSerial = serial;
        }
        if (sample != NULL) CFRelease(sample);
        if (format != NULL) CFRelease(format);
    }
    CVPixelBufferRelease(picture);
}
