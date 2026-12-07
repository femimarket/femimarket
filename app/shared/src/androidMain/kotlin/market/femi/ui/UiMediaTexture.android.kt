package market.femi.ui

import android.graphics.SurfaceTexture
import android.view.TextureView
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.viewinterop.AndroidView

// Android's picture view: two TextureViews, one over the other, each adopting one of the decoder's two
// SurfaceTextures, so each draws what the decoder decoded with no copy. Only the one the handle names as its front
// is seen; the other is see-through and already holds the next clip's picture when its cut comes. They sit centred
// in a black box at the picture's own shape, which fits it inside the box. With no handle both are see-through, so
// the box shows black, and they keep their SurfaceTextures for when the handle comes back.
@Composable
actual fun VideoTexture(texture: Any?, refresh: Int, modifier: Modifier) {
    // The last handle given, kept across a null one.
    val held = remember { arrayOfNulls<NativeVideoTexture>(1) }
    if (texture is NativeVideoTexture) held[0] = texture
    val shown = held[0]
    // `refresh` is read here so that this runs again on every screen refresh. The handle is the same object each
    // time, and the lane it has in front and its pictures' shapes are plain fields, which Compose does not watch.
    val front = remember(shown, refresh) { if (shown == null) 0 else shown.front }
    Box(modifier.background(Color.Black), contentAlignment = Alignment.Center) {
        if (shown != null) {
            // One pair of views per handle: a TextureView that has drawn takes no second SurfaceTexture (its
            // pictures never show), so another decoder's handle gets views of its own.
            key(shown) {
                for (lane in 0 until 2) {
                    // A lane with no picture yet takes the front one's shape, which is what it will hold next.
                    val picture = shown.pictures.get(lane) ?: shown.pictures.get(front)
                    if (picture != null) {
                        key(lane) {
                            AndroidView(
                                factory = { context ->
                                    TextureView(context).also { view ->
                                        view.surfaceTextureListener =
                                            object : TextureView.SurfaceTextureListener {
                                                // Each time the view comes back onto a window it makes a
                                                // SurfaceTexture of its own: the decoder's takes its place again,
                                                // and the view lets go of its own.
                                                override fun onSurfaceTextureAvailable(surface: SurfaceTexture, width: Int, height: Int) {
                                                    if (surface !== shown.surfaceTextures[lane]) view.setSurfaceTexture(shown.surfaceTextures[lane])
                                                }

                                                override fun onSurfaceTextureSizeChanged(surface: SurfaceTexture, width: Int, height: Int) {}

                                                // The decoder's SurfaceTexture is the decoder's to release, so the
                                                // view only stops using it; one the view made itself is the view's
                                                // to release.
                                                override fun onSurfaceTextureDestroyed(surface: SurfaceTexture): Boolean = surface !== shown.surfaceTextures[lane]

                                                override fun onSurfaceTextureUpdated(surface: SurfaceTexture) {}
                                            }
                                        // Before the view has drawn, so it never makes a SurfaceTexture of its own first.
                                        view.setSurfaceTexture(shown.surfaceTextures[lane])
                                    }
                                },
                                update = { view -> view.alpha = if (texture != null && lane == front) 1f else 0f },
                                modifier = Modifier.aspectRatio(picture.width.toFloat() / picture.height),
                            )
                        }
                    }
                }
            }
        }
    }
}
