@file:OptIn(ExperimentalWasmJsInterop::class)

package market.femi.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.viewinterop.HtmlElementView
import kotlin.js.ExperimentalWasmJsInterop
import org.w3c.dom.HTMLCanvasElement

// The canvas fills the box and keeps the picture's shape inside it on black (object-fit: contain). The box Compose
// wraps it in is put behind the Compose surface (z-index -1), as the app's video player does with its video
// element. Neither takes pointer events: it is a picture, so taps, drags and the wheel over it reach Compose.
@JsFun("""(canvas) => {
    canvas.style.display = "block";
    canvas.style.objectFit = "contain";
    canvas.style.background = "#000";
    canvas.style.pointerEvents = "none";
    if (canvas.parentElement) {
        canvas.parentElement.style.zIndex = "-1";
        canvas.parentElement.style.pointerEvents = "none";
    }
}""")
private external fun mediaVideoPlace(canvas: HTMLCanvasElement)

// On the web the handle is the decoder's own canvas, which its worker draws on, so a new picture needs no redraw
// here and `refresh` is not read. Compose's HtmlElementView lays the canvas at this box's place and size, behind
// the Compose surface, and the box clears the surface over it: the picture shows through that hole, and whatever
// Compose draws later over the box (a dialog, a sheet, a menu) shows on top of the picture.
@OptIn(ExperimentalComposeUiApi::class)
@Composable
actual fun VideoTexture(texture: Any?, refresh: Int, modifier: Modifier) {
    if (texture == null) Box(modifier.background(Color.Black))
    else
        key(texture) {
            Box(modifier.drawBehind { drawRect(Color.Transparent, blendMode = BlendMode.Clear) }) {
                HtmlElementView(
                    factory = { texture as HTMLCanvasElement },
                    modifier = Modifier.fillMaxSize(),
                    update = { canvas -> mediaVideoPlace(canvas) },
                )
            }
        }
}
