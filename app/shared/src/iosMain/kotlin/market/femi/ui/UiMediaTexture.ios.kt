@file:OptIn(ExperimentalForeignApi::class)

package market.femi.ui

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.viewinterop.UIKitInteropProperties
import androidx.compose.ui.viewinterop.UIKitView
import cnames.structs.VideoDecoder
import kotlinx.cinterop.CPointer
import kotlinx.cinterop.ExperimentalForeignApi
import media.video_view_create
import media.video_view_show

// On iOS the handle is the native decoder, and the picture is shown by a UIKit view whose layer is an
// AVSampleBufferDisplayLayer (video_view_ios.m): the layer shows the decoder's own picture, fitted with its shape
// kept and black around it. `refresh` changes on every screen refresh, which runs `update` again, and the view then
// shows the decoder's newest picture if it is not on screen yet. A null handle clears the view to black.
@Composable
actual fun VideoTexture(texture: Any?, refresh: Int, modifier: Modifier) {
    @Suppress("UNCHECKED_CAST")
    val decoder = texture as CPointer<VideoDecoder>?
    UIKitView(
        factory = { video_view_create() ?: error("the video view could not be made") },
        modifier = modifier,
        update = { view ->
            refresh
            video_view_show(view, decoder)
        },
        properties = UIKitInteropProperties(interactionMode = null, isNativeAccessibilityEnabled = false),
    )
}
