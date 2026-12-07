package market.femi.ui

import androidx.compose.runtime.MonotonicFrameClock
import androidx.compose.runtime.withFrameNanos
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

// page.picture on desktop: the app's window as its own Skia layer holds it, which is what the window shows: the page
// and every dialog, menu and sheet over it, since Compose draws them all into that one layer. With `perDp` it is drawn
// once more at that many pixels a dp: the layer's own size is in dp, as AWT counts a window.
actual suspend fun UiScope.pagePicture(perDp: Double): ByteArray {
    withContext(run.frameScope.coroutineContext[MonotonicFrameClock] ?: error("the app is not on screen")) {
        withFrameNanos { }
        withFrameNanos { }
    }
    return withContext(Dispatchers.Main) {
        val open = ArrayList<java.awt.Component>()
        for (window in java.awt.Window.getWindows()) if (window.isShowing) open.add(window)
        var picture: ByteArray? = null
        while (picture == null && open.isNotEmpty()) {
            val one = open.removeAt(open.size - 1)
            if (one is org.jetbrains.skiko.SkiaLayer) {
                val whole = org.jetbrains.skia.Image.makeFromBitmap(one.screenshot() ?: error("the app is not being drawn now"))
                if (perDp <= 0.0) picture = whole.encodeToData()?.bytes
                else {
                    val sized = org.jetbrains.skia.Surface.makeRasterN32Premul((one.width * perDp).toInt(), (one.height * perDp).toInt())
                    sized.canvas.drawImageRect(whole, org.jetbrains.skia.Rect.makeWH(whole.width.toFloat(), whole.height.toFloat()), org.jetbrains.skia.Rect.makeWH(sized.width.toFloat(), sized.height.toFloat()), org.jetbrains.skia.FilterMipmap(org.jetbrains.skia.FilterMode.LINEAR, org.jetbrains.skia.MipmapMode.LINEAR), null, true)
                    picture = sized.makeImageSnapshot().encodeToData()?.bytes
                }
            }
            if (one is java.awt.Container) open.addAll(one.components)
        }
        picture ?: error("the app is not on screen")
    }
}
