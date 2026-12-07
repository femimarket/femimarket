package market.femi.ui

import android.app.Activity
import android.content.ContextWrapper
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.view.PixelCopy
import android.view.View
import android.view.ViewGroup
import android.view.WindowManager
import android.view.inspector.WindowInspector
import androidx.compose.runtime.MonotonicFrameClock
import androidx.compose.runtime.withFrameNanos
import java.io.ByteArrayOutputStream
import kotlin.coroutines.resume
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.suspendCancellableCoroutine
import kotlinx.coroutines.withContext

// page.picture on Android. A dialog, a menu and a sheet are each a window of their own there, so the picture is made
// of every window this app has open: the app's own window is copied as the screen holds it (PixelCopy, so a video's
// picture is in it), and each other window is drawn on top at its place, in the order they were opened, with the
// dimming a window asks for behind it drawn first. Android lists an app's windows from Android 10 on
// (WindowInspector); before that the same list is read from the window manager's own field. With `perDp` the whole is
// then made that many pixels a dp, from the screen's own density.
actual suspend fun UiScope.pagePicture(perDp: Double): ByteArray {
    withContext(run.frameScope.coroutineContext[MonotonicFrameClock] ?: error("the app is not on screen")) {
        withFrameNanos { }
        withFrameNanos { }
    }
    val picture = withContext(Dispatchers.Main) {
        val views: List<View> =
            if (Build.VERSION.SDK_INT >= 29) WindowInspector.getGlobalWindowViews()
            else {
                val manager = Class.forName("android.view.WindowManagerGlobal").getMethod("getInstance").invoke(null)
                val held = manager.javaClass.getDeclaredField("mViews")
                held.isAccessible = true
                @Suppress("UNCHECKED_CAST")
                ArrayList(held.get(manager) as List<View>)
            }
        val base = views.firstOrNull { (it.layoutParams as WindowManager.LayoutParams).type == WindowManager.LayoutParams.TYPE_BASE_APPLICATION } ?: error("the app is not on screen")
        // The window of the app's own screen is its activity's, and the activity is what the screen's content was made with.
        var context = base.findViewById<ViewGroup>(android.R.id.content).getChildAt(0).context
        while (context !is Activity) context = (context as ContextWrapper).baseContext
        val made = Bitmap.createBitmap(base.width, base.height, Bitmap.Config.ARGB_8888)
        val copied = suspendCancellableCoroutine { waiting -> PixelCopy.request(context.window, made, { status -> waiting.resume(status) }, Handler(Looper.getMainLooper())) }
        if (copied != PixelCopy.SUCCESS) error("the screen could not be copied: $copied")
        val canvas = Canvas(made)
        val origin = IntArray(2)
        base.getLocationOnScreen(origin)
        val place = IntArray(2)
        for (view in views) if (view !== base && view.isShown && view.width > 0 && view.height > 0) {
            val asked = view.layoutParams as WindowManager.LayoutParams
            if (asked.flags and WindowManager.LayoutParams.FLAG_DIM_BEHIND != 0) canvas.drawColor(Color.argb((asked.dimAmount * 255).toInt(), 0, 0, 0))
            view.getLocationOnScreen(place)
            canvas.save()
            canvas.translate((place[0] - origin[0]).toFloat(), (place[1] - origin[1]).toFloat())
            view.draw(canvas)
            canvas.restore()
        }
        if (perDp <= 0.0) made else Bitmap.createScaledBitmap(made, (made.width / base.resources.displayMetrics.density * perDp).toInt(), (made.height / base.resources.displayMetrics.density * perDp).toInt(), true)
    }
    return withContext(Dispatchers.Default) {
        val bytes = ByteArrayOutputStream()
        picture.compress(Bitmap.CompressFormat.PNG, 100, bytes)
        bytes.toByteArray()
    }
}
