@file:OptIn(kotlinx.cinterop.ExperimentalForeignApi::class)

package market.femi.ui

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

// The FFI's C function hcl_to_ast (ffi/src/capi.rs): the text goes in as its bytes, the tree comes back as bytes this
// side frees, and when the text is not a page nothing comes back and `problem` holds why.
actual suspend fun hclToAst(text: String): String = memScoped {
    val bytes = text.encodeToByteArray().asUByteArray()
    val length = alloc<ULongVar>()
    val problem = allocArray<ByteVar>(1024)
    val tree = ffi.hcl_to_ast(if (bytes.isEmpty()) null else bytes.refTo(0), bytes.size.toULong(), length.ptr, problem, 1024)
        ?: error(problem.toKString())
    val made = tree.readBytes(length.value.toInt()).decodeToString()
    platform.posix.free(tree)
    made
}
