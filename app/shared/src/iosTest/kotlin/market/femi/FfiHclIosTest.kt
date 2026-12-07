@file:OptIn(kotlinx.cinterop.ExperimentalForeignApi::class)

package market.femi

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlinx.cinterop.ByteVar
import kotlinx.cinterop.ULongVar
import kotlinx.cinterop.alloc
import kotlinx.cinterop.allocArray
import kotlinx.cinterop.memScoped
import kotlinx.cinterop.ptr
import kotlinx.cinterop.readBytes
import kotlinx.cinterop.refTo
import kotlinx.cinterop.toKString
import kotlinx.cinterop.value

// On the iPhone simulator: the converter inside the app (the Rust FFI's C function hcl_to_ast) gives, for a small page,
// the very tree the server gave for the same text, and for a text that is not HCL gives nothing and says why.
class FfiHclIosTest {
    @Test
    fun aSmallPageBecomesTheTreeTheServerGives() {
        memScoped {
            val text = "screen \"t\" {\n  state \"n\" {\n    value = 1\n  }\n  steps \"go\" {\n    set {\n      name = \"n\"\n      value = n + 1\n    }\n  }\n  column {\n    text {\n      value = \"n is \${n}\"\n    }\n    button {\n      label = \"Go\"\n      on_click {\n        run {\n          steps = \"go\"\n        }\n      }\n    }\n  }\n}\n".encodeToByteArray().asUByteArray()
            val length = alloc<ULongVar>()
            val error = allocArray<ByteVar>(512)
            val tree = ffi.hcl_to_ast(text.refTo(0), text.size.toULong(), length.ptr, error, 512)
            assertEquals("[{\"block\":{\"body\":[{\"block\":{\"body\":[{\"attr\":{\"expr\":{\"num\":1.0},\"line\":3,\"name\":\"value\"}}],\"kind\":\"state\",\"labels\":[\"n\"],\"line\":2}},{\"block\":{\"body\":[{\"block\":{\"body\":[{\"attr\":{\"expr\":{\"str\":\"n\"},\"line\":7,\"name\":\"name\"}},{\"attr\":{\"expr\":{\"op\":{\"left\":{\"var\":\"n\"},\"op\":\"+\",\"right\":{\"num\":1.0}}},\"line\":8,\"name\":\"value\"}}],\"kind\":\"set\",\"labels\":[],\"line\":6}}],\"kind\":\"steps\",\"labels\":[\"go\"],\"line\":5}},{\"block\":{\"body\":[{\"block\":{\"body\":[{\"attr\":{\"expr\":{\"tpl\":[{\"lit\":\"n is \"},{\"expr\":{\"var\":\"n\"}}]},\"line\":13,\"name\":\"value\"}}],\"kind\":\"text\",\"labels\":[],\"line\":12}},{\"block\":{\"body\":[{\"attr\":{\"expr\":{\"str\":\"Go\"},\"line\":16,\"name\":\"label\"}},{\"block\":{\"body\":[{\"block\":{\"body\":[{\"attr\":{\"expr\":{\"str\":\"go\"},\"line\":19,\"name\":\"steps\"}}],\"kind\":\"run\",\"labels\":[],\"line\":18}}],\"kind\":\"on_click\",\"labels\":[],\"line\":17}}],\"kind\":\"button\",\"labels\":[],\"line\":15}}],\"kind\":\"column\",\"labels\":[],\"line\":11}}],\"kind\":\"screen\",\"labels\":[\"t\"],\"line\":1}}]", tree!!.readBytes(length.value.toInt()).decodeToString())
            platform.posix.free(tree)
        }
    }

    @Test
    fun aTextThatIsNotHclIsRefused() {
        memScoped {
            val text = "state \"x\" {".encodeToByteArray().asUByteArray()
            val length = alloc<ULongVar>()
            val error = allocArray<ByteVar>(512)
            val tree = ffi.hcl_to_ast(text.refTo(0), text.size.toULong(), length.ptr, error, 512)
            assertEquals(null, tree)
            assertEquals(0uL, length.value)
            assertEquals(true, error.toKString().isNotEmpty())
        }
    }
}
