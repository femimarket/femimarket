@file:OptIn(kotlinx.cinterop.ExperimentalForeignApi::class)

package market.femi.ui

import io.github.vinceglb.filekit.FileKit
import io.github.vinceglb.filekit.filesDir
import io.github.vinceglb.filekit.path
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

/** The room a failing function's own words are given. */
private const val PROBLEM_BYTES = 1024

// Each call is the FFI's C function of the same name (ffi/src/capi.rs), as UiHcl.ios.kt calls hcl_to_ast: a text goes
// in as its bytes, a file as its full path in the app's own folder. A read's answer comes back as bytes this side
// frees; when a function fails `problem` holds why. An answer of no bytes has nothing to free.
actual suspend fun readId3(file: String): String = memScoped {
    val path = "${FileKit.filesDir.path}/files/$file".encodeToByteArray().asUByteArray()
    val length = alloc<ULongVar>()
    val problem = allocArray<ByteVar>(PROBLEM_BYTES)
    val out = ffi.read_id3(path.refTo(0), path.size.toULong(), length.ptr, problem, PROBLEM_BYTES)
        ?: error(problem.toKString())
    val made = out.readBytes(length.value.toInt()).decodeToString()
    if (length.value > 0u) platform.posix.free(out)
    made
}

actual suspend fun writeId3(file: String, patch: String): Unit = memScoped {
    val path = "${FileKit.filesDir.path}/files/$file".encodeToByteArray().asUByteArray()
    val patchBytes = patch.encodeToByteArray().asUByteArray()
    val problem = allocArray<ByteVar>(PROBLEM_BYTES)
    if (ffi.write_id3(path.refTo(0), path.size.toULong(), if (patchBytes.isEmpty()) null else patchBytes.refTo(0), patchBytes.size.toULong(), problem, PROBLEM_BYTES) != 0) error(problem.toKString())
}

actual suspend fun readXmp(file: String): String = memScoped {
    val path = "${FileKit.filesDir.path}/files/$file".encodeToByteArray().asUByteArray()
    val length = alloc<ULongVar>()
    val problem = allocArray<ByteVar>(PROBLEM_BYTES)
    val out = ffi.read_xmp(path.refTo(0), path.size.toULong(), length.ptr, problem, PROBLEM_BYTES)
        ?: error(problem.toKString())
    val made = out.readBytes(length.value.toInt()).decodeToString()
    if (length.value > 0u) platform.posix.free(out)
    made
}

actual suspend fun writeXmp(file: String, namespace: String, key: String, value: String): Unit = memScoped {
    val path = "${FileKit.filesDir.path}/files/$file".encodeToByteArray().asUByteArray()
    val namespaceBytes = namespace.encodeToByteArray().asUByteArray()
    val keyBytes = key.encodeToByteArray().asUByteArray()
    val valueBytes = value.encodeToByteArray().asUByteArray()
    val problem = allocArray<ByteVar>(PROBLEM_BYTES)
    if (ffi.write_xmp(path.refTo(0), path.size.toULong(), if (namespaceBytes.isEmpty()) null else namespaceBytes.refTo(0), namespaceBytes.size.toULong(), if (keyBytes.isEmpty()) null else keyBytes.refTo(0), keyBytes.size.toULong(), if (valueBytes.isEmpty()) null else valueBytes.refTo(0), valueBytes.size.toULong(), problem, PROBLEM_BYTES) != 0) error(problem.toKString())
}

actual suspend fun deleteXmp(file: String, namespace: String, key: String): Unit = memScoped {
    val path = "${FileKit.filesDir.path}/files/$file".encodeToByteArray().asUByteArray()
    val namespaceBytes = namespace.encodeToByteArray().asUByteArray()
    val keyBytes = key.encodeToByteArray().asUByteArray()
    val problem = allocArray<ByteVar>(PROBLEM_BYTES)
    if (ffi.delete_xmp(path.refTo(0), path.size.toULong(), if (namespaceBytes.isEmpty()) null else namespaceBytes.refTo(0), namespaceBytes.size.toULong(), if (keyBytes.isEmpty()) null else keyBytes.refTo(0), keyBytes.size.toULong(), problem, PROBLEM_BYTES) != 0) error(problem.toKString())
}

actual suspend fun extractId3Picture(file: String, kind: String, outPath: String): Unit = memScoped {
    val path = "${FileKit.filesDir.path}/files/$file".encodeToByteArray().asUByteArray()
    val kindBytes = kind.encodeToByteArray().asUByteArray()
    val out = "${FileKit.filesDir.path}/files/$outPath".encodeToByteArray().asUByteArray()
    val problem = allocArray<ByteVar>(PROBLEM_BYTES)
    if (ffi.extract_id3_picture(path.refTo(0), path.size.toULong(), if (kindBytes.isEmpty()) null else kindBytes.refTo(0), kindBytes.size.toULong(), out.refTo(0), out.size.toULong(), problem, PROBLEM_BYTES) != 0) error(problem.toKString())
}

actual suspend fun extractId3Object(file: String, description: String, outPath: String): Unit = memScoped {
    val path = "${FileKit.filesDir.path}/files/$file".encodeToByteArray().asUByteArray()
    val descriptionBytes = description.encodeToByteArray().asUByteArray()
    val out = "${FileKit.filesDir.path}/files/$outPath".encodeToByteArray().asUByteArray()
    val problem = allocArray<ByteVar>(PROBLEM_BYTES)
    if (ffi.extract_id3_object(path.refTo(0), path.size.toULong(), if (descriptionBytes.isEmpty()) null else descriptionBytes.refTo(0), descriptionBytes.size.toULong(), out.refTo(0), out.size.toULong(), problem, PROBLEM_BYTES) != 0) error(problem.toKString())
}

actual suspend fun embedId3Picture(file: String, inPath: String, mime: String, kind: String, description: String): Unit = memScoped {
    val path = "${FileKit.filesDir.path}/files/$file".encodeToByteArray().asUByteArray()
    val from = "${FileKit.filesDir.path}/files/$inPath".encodeToByteArray().asUByteArray()
    val mimeBytes = mime.encodeToByteArray().asUByteArray()
    val kindBytes = kind.encodeToByteArray().asUByteArray()
    val descriptionBytes = description.encodeToByteArray().asUByteArray()
    val problem = allocArray<ByteVar>(PROBLEM_BYTES)
    if (ffi.embed_id3_picture(path.refTo(0), path.size.toULong(), from.refTo(0), from.size.toULong(), if (mimeBytes.isEmpty()) null else mimeBytes.refTo(0), mimeBytes.size.toULong(), if (kindBytes.isEmpty()) null else kindBytes.refTo(0), kindBytes.size.toULong(), if (descriptionBytes.isEmpty()) null else descriptionBytes.refTo(0), descriptionBytes.size.toULong(), problem, PROBLEM_BYTES) != 0) error(problem.toKString())
}

actual suspend fun embedId3Object(file: String, inPath: String, mime: String, fileName: String, description: String): Unit = memScoped {
    val path = "${FileKit.filesDir.path}/files/$file".encodeToByteArray().asUByteArray()
    val from = "${FileKit.filesDir.path}/files/$inPath".encodeToByteArray().asUByteArray()
    val mimeBytes = mime.encodeToByteArray().asUByteArray()
    val fileNameBytes = fileName.encodeToByteArray().asUByteArray()
    val descriptionBytes = description.encodeToByteArray().asUByteArray()
    val problem = allocArray<ByteVar>(PROBLEM_BYTES)
    if (ffi.embed_id3_object(path.refTo(0), path.size.toULong(), from.refTo(0), from.size.toULong(), if (mimeBytes.isEmpty()) null else mimeBytes.refTo(0), mimeBytes.size.toULong(), if (fileNameBytes.isEmpty()) null else fileNameBytes.refTo(0), fileNameBytes.size.toULong(), if (descriptionBytes.isEmpty()) null else descriptionBytes.refTo(0), descriptionBytes.size.toULong(), problem, PROBLEM_BYTES) != 0) error(problem.toKString())
}
