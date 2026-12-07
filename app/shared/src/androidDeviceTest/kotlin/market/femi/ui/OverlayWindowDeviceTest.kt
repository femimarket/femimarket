package market.femi.ui

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color as AndroidColor
import android.os.Handler
import android.os.Looper
import android.view.PixelCopy
import android.view.View
import android.view.WindowManager
import android.view.inspector.WindowInspector
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.test.core.app.ActivityScenario
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicReference
import kotlin.test.Test
import org.junit.runner.RunWith

// Scratch only, a question and no check, on the emulator: can an app picture its own screen with a dialog, a menu and
// a sheet open? An empty screen is given the same three Compose calls the reader's dialog, menu and bottom_sheet parts
// make. Written to the test's files and copied to /data/local/tmp/overlay: the screen as the system pictures it; the
// first window alone; every window of the process copied one on top of the other (PixelCopy of each window's view,
// Android 14 and later); the same with each window's view drawn into a plain canvas (any Android); and the lines
// that say what each window is and how far each picture is from the screen.
@RunWith(AndroidJUnit4::class)
@OptIn(ExperimentalMaterial3Api::class)
class OverlayWindowDeviceTest {
    @Test
    fun everyWindowInOnePicture() {
        val instrumentation = InstrumentationRegistry.getInstrumentation()
        val out = File(instrumentation.targetContext.getExternalFilesDir(null), "overlay")
        out.deleteRecursively()
        out.mkdirs()
        val held = AtomicReference<ComponentActivity>()
        ActivityScenario.launch(ComponentActivity::class.java).onActivity { launched ->
            held.set(launched)
            launched.setContent {
                MaterialTheme {
                    Box(Modifier.fillMaxSize().background(Color.Blue)) {
                        Column(Modifier.padding(48.dp)) {
                            Text("PAGE")
                            Box {
                                DropdownMenu(expanded = true, onDismissRequest = {}) {
                                    DropdownMenuItem(text = { Text("MENU ITEM") }, onClick = {})
                                }
                            }
                        }
                    }
                    Dialog(onDismissRequest = {}, properties = DialogProperties(usePlatformDefaultWidth = false)) {
                        Box(Modifier.size(200.dp, 120.dp).background(Color.Red)) { Text("DIALOG") }
                    }
                    ModalBottomSheet(onDismissRequest = {}) {
                        Box(Modifier.fillMaxWidth().height(80.dp).background(Color.Green)) { Text("SHEET") }
                    }
                }
            }
        }
        Thread.sleep(6000)
        val lines = StringBuilder()
        val handler = Handler(Looper.getMainLooper())
        val screen = instrumentation.uiAutomation.takeScreenshot().copy(Bitmap.Config.ARGB_8888, false)
        File(out, "android_screen.png").outputStream().use { screen.compress(Bitmap.CompressFormat.PNG, 100, it) }
        lines.append("android ${android.os.Build.VERSION.SDK_INT}, screen ${screen.width}x${screen.height}\n")

        val alone = Bitmap.createBitmap(screen.width, screen.height, Bitmap.Config.ARGB_8888)
        val aloneDone = CountDownLatch(1)
        PixelCopy.request(held.get().window, alone, { aloneDone.countDown() }, handler)
        aloneDone.await(10, TimeUnit.SECONDS)
        File(out, "android_first_window.png").outputStream().use { alone.compress(Bitmap.CompressFormat.PNG, 100, it) }

        val views = AtomicReference<List<View>>()
        instrumentation.runOnMainSync { views.set(WindowInspector.getGlobalWindowViews()) }
        val copied = Bitmap.createBitmap(screen.width, screen.height, Bitmap.Config.ARGB_8888)
        val drawn = Bitmap.createBitmap(screen.width, screen.height, Bitmap.Config.ARGB_8888)
        // The first window as PixelCopy gives it (what the screen holds, a video's picture included), the others drawn.
        val mixed = Bitmap.createBitmap(screen.width, screen.height, Bitmap.Config.ARGB_8888)
        for (view in views.get()) {
            val params = view.layoutParams as WindowManager.LayoutParams
            val place = IntArray(2)
            view.getLocationOnScreen(place)
            val dims = params.flags and WindowManager.LayoutParams.FLAG_DIM_BEHIND != 0
            lines.append("window: ${view.javaClass.name} ${view.width}x${view.height} at ${place[0]},${place[1]} type ${params.type} dim ${if (dims) params.dimAmount else 0f}\n")
            if (dims) {
                Canvas(copied).drawColor(AndroidColor.argb((params.dimAmount * 255).toInt(), 0, 0, 0))
                Canvas(drawn).drawColor(AndroidColor.argb((params.dimAmount * 255).toInt(), 0, 0, 0))
                Canvas(mixed).drawColor(AndroidColor.argb((params.dimAmount * 255).toInt(), 0, 0, 0))
            }
            val one = Bitmap.createBitmap(view.width, view.height, Bitmap.Config.ARGB_8888)
            val oneDone = CountDownLatch(1)
            val status = AtomicReference<Int>()
            PixelCopy.request(PixelCopy.Request.Builder.ofWindow(view).setDestinationBitmap(one).build(), { it.run() }) { result ->
                status.set(result.status)
                oneDone.countDown()
            }
            oneDone.await(10, TimeUnit.SECONDS)
            lines.append("  PixelCopy of this window: ${if (status.get() == PixelCopy.SUCCESS) "ok" else "FAILED ${status.get()}"}\n")
            Canvas(copied).drawBitmap(one, place[0].toFloat(), place[1].toFloat(), null)
            val plain = Bitmap.createBitmap(view.width, view.height, Bitmap.Config.ARGB_8888)
            val problem = AtomicReference<String>("ok")
            instrumentation.runOnMainSync {
                try {
                    view.draw(Canvas(plain))
                } catch (e: RuntimeException) {
                    problem.set("FAILED ${e.javaClass.name}: ${e.message}")
                }
            }
            lines.append("  the view drawn into a plain canvas: ${problem.get()}\n")
            Canvas(drawn).drawBitmap(plain, place[0].toFloat(), place[1].toFloat(), null)
            Canvas(mixed).drawBitmap(if (view === views.get()[0]) alone else plain, place[0].toFloat(), place[1].toFloat(), null)
        }
        File(out, "android_all_windows_copied.png").outputStream().use { copied.compress(Bitmap.CompressFormat.PNG, 100, it) }
        File(out, "android_all_windows_drawn.png").outputStream().use { drawn.compress(Bitmap.CompressFormat.PNG, 100, it) }
        File(out, "android_all_windows_mixed.png").outputStream().use { mixed.compress(Bitmap.CompressFormat.PNG, 100, it) }

        // How far each picture is from the screen: the share of pixels where a colour part differs by more than 8.
        for ((name, picture) in listOf("the first window alone" to alone, "every window, copied" to copied, "every window, drawn" to drawn, "the first window copied, the others drawn" to mixed)) {
            var far = 0
            val a = IntArray(screen.width * screen.height)
            val b = IntArray(screen.width * screen.height)
            screen.getPixels(a, 0, screen.width, 0, 0, screen.width, screen.height)
            picture.getPixels(b, 0, screen.width, 0, 0, screen.width, screen.height)
            for (at in a.indices) {
                if (kotlin.math.abs((a[at] shr 16 and 255) - (b[at] shr 16 and 255)) > 8 || kotlin.math.abs((a[at] shr 8 and 255) - (b[at] shr 8 and 255)) > 8 || kotlin.math.abs((a[at] and 255) - (b[at] and 255)) > 8) far++
            }
            lines.append("$name differs from the screen in ${far * 1000L / a.size / 10.0}% of the pixels\n")
        }
        File(out, "android.txt").writeText(lines.toString())
        for (command in listOf("rm -rf /data/local/tmp/overlay", "cp -r ${out.path} /data/local/tmp/overlay", "chmod -R 777 /data/local/tmp/overlay")) {
            android.os.ParcelFileDescriptor.AutoCloseInputStream(instrumentation.uiAutomation.executeShellCommand(command)).use { it.readBytes() }
        }
    }
}
