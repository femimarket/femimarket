#ifndef VIDEO_VIEW_H
#define VIDEO_VIEW_H

#import <UIKit/UIKit.h>
#include "video_decoder.h"

// iOS only: the view that puts a decoder's pictures on screen with no copy. Its layer is an
// AVSampleBufferDisplayLayer, which shows the decoder's own picture (a CVPixelBuffer on an IOSurface) as it is,
// fitted inside the view with its shape kept and black around it.
UIView* video_view_create(void);

// Shows the decoder's newest finished picture, if the view is not already showing that one. A null decoder clears
// the view to black.
void video_view_show(UIView* view, VideoDecoder* decoder);

#endif // VIDEO_VIEW_H
