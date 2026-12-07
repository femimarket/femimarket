@file:OptIn(ExperimentalWasmJsInterop::class)

package market.femi.ui

import androidx.compose.runtime.MonotonicFrameClock
import androidx.compose.runtime.withFrameNanos
import kotlin.js.ExperimentalWasmJsInterop
import kotlin.js.Promise
import kotlin.math.min
import kotlin.math.roundToInt
import kotlinx.browser.document
import kotlinx.browser.window
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.withContext
import org.khronos.webgl.ArrayBuffer
import org.khronos.webgl.Int8Array
import org.khronos.webgl.toByteArray
import org.w3c.dom.CanvasRenderingContext2D
import org.w3c.dom.Element
import org.w3c.dom.HTMLCanvasElement
import org.w3c.dom.ParentNode
import org.w3c.files.FileReader

// page.picture on web: what the tab shows. The tab is canvases and nothing else: the one Compose draws the page into,
// with every dialog, menu and sheet over it, and behind it the one a video's pictures are drawn on
// (UiMediaTexture.web.kt), seen through the hole Compose leaves for it. So the picture is every canvas of the page,
// shadow roots included, drawn into one in the order the browser paints them (by z-index, then by their place in the
// page), each at its place and size, on its own background colour, its picture kept in shape where its style says so
// (object-fit: contain). Compose's canvas holds what was drawn only until the browser has shown it, so the picture is
// made in a microtask asked for at the start of a frame: it runs when that frame's callback is over, which is right
// after Compose has drawn into its canvas and before the browser shows it. With `perDp` the picture is that many
// pixels for each of the tab's own pixels (CSS pixels), and one of those is a dp.
actual suspend fun UiScope.pagePicture(perDp: Double): ByteArray {
    val picture = CompletableDeferred<ByteArray>()
    withContext(run.frameScope.coroutineContext[MonotonicFrameClock] ?: error("the app is not on screen")) {
        withFrameNanos { }
        withFrameNanos {
            Promise.resolve(null).then {
                val canvases = ArrayList<HTMLCanvasElement>()
                val depths = ArrayList<Int>()
                val open = ArrayList<ParentNode>()
                open.add(document)
                while (open.isNotEmpty()) {
                    val all = open.removeAt(open.size - 1).querySelectorAll("*")
                    for (at in 0 until all.length) {
                        val one = all.item(at) as Element
                        if (one is HTMLCanvasElement && one.getBoundingClientRect().width > 0.0) {
                            var depth = 0
                            var up: Element? = one
                            while (up != null) {
                                val z = window.getComputedStyle(up).getPropertyValue("z-index")
                                if (z != "auto") {
                                    depth = z.toInt()
                                    break
                                }
                                up = up.parentElement
                            }
                            canvases.add(one)
                            depths.add(depth)
                        }
                        val shadow = one.shadowRoot
                        if (shadow != null) open.add(shadow)
                    }
                }
                if (canvases.isEmpty()) picture.completeExceptionally(IllegalStateException("the app is not on screen"))
                else {
                    val scale = if (perDp > 0.0) perDp else window.devicePixelRatio
                    val whole = document.createElement("canvas") as HTMLCanvasElement
                    whole.width = (window.innerWidth * scale).roundToInt()
                    whole.height = (window.innerHeight * scale).roundToInt()
                    val context = whole.getContext("2d") as CanvasRenderingContext2D
                    for (index in canvases.indices.sortedBy { depths[it] }) {
                        val canvas = canvases[index]
                        val style = window.getComputedStyle(canvas)
                        val box = canvas.getBoundingClientRect()
                        val ground = style.getPropertyValue("background-color")
                        if (ground != "rgba(0, 0, 0, 0)") {
                            context.fillStyle = ground.toJsString()
                            context.fillRect(box.x * scale, box.y * scale, box.width * scale, box.height * scale)
                        }
                        if (canvas.width > 0 && canvas.height > 0) {
                            val fit = if (style.getPropertyValue("object-fit") == "contain") min(box.width / canvas.width, box.height / canvas.height) else 0.0
                            val width = if (fit > 0.0) canvas.width * fit else box.width
                            val height = if (fit > 0.0) canvas.height * fit else box.height
                            context.drawImage(canvas, (box.x + (box.width - width) / 2) * scale, (box.y + (box.height - height) / 2) * scale, width * scale, height * scale)
                        }
                    }
                    whole.toBlob({ blob ->
                        if (blob == null) picture.completeExceptionally(IllegalStateException("the picture could not be made"))
                        else {
                            val reader = FileReader()
                            reader.onload = { picture.complete(Int8Array(reader.result!!.unsafeCast<ArrayBuffer>()).toByteArray()) }
                            reader.readAsArrayBuffer(blob)
                        }
                    }, "image/png")
                }
                null
            }
        }
    }
    return picture.await()
}
