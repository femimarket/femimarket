package market.femi.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntSize
import kotlin.math.roundToInt

// On desktop the handle is the Skia bitmap NativeVideoDecoder copied its newest picture into, drawn on the screen's
// own canvas: as large as fits the box with its shape kept, centred, black around it. The decoder hands a different
// bitmap for each new picture, so Compose draws again exactly when the picture changes and `refresh` is not needed.
@Composable
actual fun VideoTexture(texture: Any?, refresh: Int, modifier: Modifier) {
    val picture = texture as? ImageBitmap
    Canvas(modifier.background(Color.Black)) {
        if (picture != null) {
            val scale = minOf(size.width / picture.width, size.height / picture.height)
            val width = (picture.width * scale).roundToInt()
            val height = (picture.height * scale).roundToInt()
            drawImage(
                picture,
                dstOffset = IntOffset(((size.width - width) / 2).roundToInt(), ((size.height - height) / 2).roundToInt()),
                dstSize = IntSize(width, height),
            )
        }
    }
}
