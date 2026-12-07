package market.femi

import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test

// On a device or emulator: the converter inside the Android app (the Rust FFI) gives, for a small page, the very tree
// the server gave for the same text, and refuses a text that is not HCL.
class FfiHclDeviceTest {
    @Test
    fun aSmallPageBecomesTheTreeTheServerGives() {
        assertEquals("[{\"block\":{\"body\":[{\"block\":{\"body\":[{\"attr\":{\"expr\":{\"num\":1.0},\"line\":3,\"name\":\"value\"}}],\"kind\":\"state\",\"labels\":[\"n\"],\"line\":2}},{\"block\":{\"body\":[{\"block\":{\"body\":[{\"attr\":{\"expr\":{\"str\":\"n\"},\"line\":7,\"name\":\"name\"}},{\"attr\":{\"expr\":{\"op\":{\"left\":{\"var\":\"n\"},\"op\":\"+\",\"right\":{\"num\":1.0}}},\"line\":8,\"name\":\"value\"}}],\"kind\":\"set\",\"labels\":[],\"line\":6}}],\"kind\":\"steps\",\"labels\":[\"go\"],\"line\":5}},{\"block\":{\"body\":[{\"block\":{\"body\":[{\"attr\":{\"expr\":{\"tpl\":[{\"lit\":\"n is \"},{\"expr\":{\"var\":\"n\"}}]},\"line\":13,\"name\":\"value\"}}],\"kind\":\"text\",\"labels\":[],\"line\":12}},{\"block\":{\"body\":[{\"attr\":{\"expr\":{\"str\":\"Go\"},\"line\":16,\"name\":\"label\"}},{\"block\":{\"body\":[{\"block\":{\"body\":[{\"attr\":{\"expr\":{\"str\":\"go\"},\"line\":19,\"name\":\"steps\"}}],\"kind\":\"run\",\"labels\":[],\"line\":18}}],\"kind\":\"on_click\",\"labels\":[],\"line\":17}}],\"kind\":\"button\",\"labels\":[],\"line\":15}}],\"kind\":\"column\",\"labels\":[],\"line\":11}}],\"kind\":\"screen\",\"labels\":[\"t\"],\"line\":1}}]", Ffi.hclToAst("screen \"t\" {\n  state \"n\" {\n    value = 1\n  }\n  steps \"go\" {\n    set {\n      name = \"n\"\n      value = n + 1\n    }\n  }\n  column {\n    text {\n      value = \"n is \${n}\"\n    }\n    button {\n      label = \"Go\"\n      on_click {\n        run {\n          steps = \"go\"\n        }\n      }\n    }\n  }\n}\n"))
    }

    @Test
    fun aTextThatIsNotHclIsRefused() {
        assertThrows(RuntimeException::class.java) { Ffi.hclToAst("state \"x\" {") }
    }
}
