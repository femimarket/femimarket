@file:OptIn(kotlinx.cinterop.ExperimentalForeignApi::class)

package market.femi.ui

import androidx.compose.runtime.MonotonicFrameClock
import androidx.compose.runtime.withFrameNanos
import kotlinx.cinterop.addressOf
import kotlinx.cinterop.usePinned
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import platform.UIKit.UIApplication
import platform.UIKit.UIGraphicsImageRenderer
import platform.UIKit.UIGraphicsImageRendererFormat
import platform.UIKit.UIGraphicsImageRendererFormatRangeStandard
import platform.UIKit.UIWindowScene
import platform.UIKit.drawViewHierarchyInRect
import platform.posix.memcpy

// page.picture on iPhone: the app's window with everything in it, as UIKit draws a window's views into a picture.
// Compose keeps a dialog, a menu and a sheet in that same window, so they are in it. The picture is made in the
// standard colour range (sRGB), so its colours are the ones the page names. With `perDp` it is made at that many
// pixels a point, and a point is a dp.
actual suspend fun UiScope.pagePicture(perDp: Double): ByteArray {
    withContext(run.frameScope.coroutineContext[MonotonicFrameClock] ?: error("the app is not on screen")) {
        withFrameNanos { }
        withFrameNanos { }
    }
    return withContext(Dispatchers.Main) {
        val window = UIApplication.sharedApplication.connectedScenes.firstNotNullOfOrNull { (it as? UIWindowScene)?.keyWindow } ?: error("the app is not on screen")
        val format = UIGraphicsImageRendererFormat.preferredFormat()
        format.preferredRange = UIGraphicsImageRendererFormatRangeStandard
        if (perDp > 0.0) format.scale = perDp
        val data = UIGraphicsImageRenderer(bounds = window.bounds, format = format).PNGDataWithActions { window.drawViewHierarchyInRect(window.bounds, afterScreenUpdates = true) }
        val bytes = ByteArray(data.length.toInt())
        bytes.usePinned { pinned -> memcpy(pinned.addressOf(0), data.bytes, data.length) }
        bytes
    }
}
