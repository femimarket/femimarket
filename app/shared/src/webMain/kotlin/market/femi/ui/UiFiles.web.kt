@file:OptIn(ExperimentalWasmJsInterop::class)

package market.femi.ui

import io.github.vinceglb.filekit.PlatformFile
import io.github.vinceglb.filekit.WebFile
import kotlin.coroutines.resume
import kotlin.coroutines.resumeWithException
import kotlin.js.ExperimentalWasmJsInterop
import kotlin.js.Promise
import kotlinx.coroutines.suspendCancellableCoroutine
import org.khronos.webgl.Int8Array
import org.khronos.webgl.toByteArray
import org.khronos.webgl.toInt8Array

// The browser's own storage (OPFS), from the page itself: each call is one promise, written at a position or read as
// a slice, so a large file never sits in memory whole. One writer per file stays open from its first write until
// fileClose, since opening a writer that keeps the old bytes copies the whole file each time.
// A name may hold folders, `folder/file`: the browser's storage takes no name with a slash in it, so each call walks the
// folders one by one from the storage's root and then takes the file by its own name; a folder that is not there fails.
@JsFun("(name, at, bytes) => { const writers = globalThis.opfsWriters ??= new Map(); if (!writers.has(name)) writers.set(name, name.split('/').slice(0, -1).reduce((folder, part) => folder.then((dir) => dir.getDirectoryHandle(part)), navigator.storage.getDirectory()).then((dir) => dir.getFileHandle(name.split('/').pop(), { create: true })).then((handle) => handle.createWritable())); return writers.get(name).then((writer) => writer.write({ type: 'write', position: at, data: bytes })); }")
external fun opfsWrite(name: String, at: Double, bytes: Int8Array): Promise<JsAny?>

@JsFun("(name) => { const writers = globalThis.opfsWriters ??= new Map(); const writer = writers.get(name); writers.delete(name); return writer ? writer.then((open) => open.close()) : Promise.resolve(null); }")
external fun opfsClose(name: String): Promise<JsAny?>

@JsFun("(name, at, size) => name.split('/').slice(0, -1).reduce((folder, part) => folder.then((dir) => dir.getDirectoryHandle(part)), navigator.storage.getDirectory()).then((dir) => dir.getFileHandle(name.split('/').pop())).then((handle) => handle.getFile()).then((file) => file.slice(at, at + size).arrayBuffer()).then((buffer) => new Int8Array(buffer))")
external fun opfsRead(name: String, at: Double, size: Int): Promise<Int8Array>

@JsFun("(name) => name.split('/').slice(0, -1).reduce((folder, part) => folder.then((dir) => dir.getDirectoryHandle(part)), navigator.storage.getDirectory()).then((dir) => dir.getFileHandle(name.split('/').pop())).then((handle) => handle.getFile()).then((file) => file.size, () => -1)")
external fun opfsSize(name: String): Promise<JsNumber>

@JsFun("(name) => name.split('/').slice(0, -1).reduce((folder, part) => folder.then((dir) => dir.getDirectoryHandle(part)), navigator.storage.getDirectory()).then((dir) => dir.getFileHandle(name.split('/').pop())).then((handle) => handle.getFile()).then((file) => URL.createObjectURL(file))")
external fun opfsUrl(name: String): Promise<JsString>

// A write on the end of a file that stays as it is, kept when the writer closes: the writer starts from the old bytes, so
// it copies the file once, which is why only a batch file, small while the device sends, is written this way.
@JsFun("(name, bytes) => name.split('/').slice(0, -1).reduce((folder, part) => folder.then((dir) => dir.getDirectoryHandle(part)), navigator.storage.getDirectory()).then((dir) => dir.getFileHandle(name.split('/').pop(), { create: true })).then((handle) => handle.getFile().then((file) => handle.createWritable({ keepExistingData: true }).then((writer) => writer.write({ type: 'write', position: file.size, data: bytes }).then(() => writer.close()))))")
external fun opfsAppend(name: String, bytes: Int8Array): Promise<JsAny?>

@JsFun("(name, size) => name.split('/').slice(0, -1).reduce((folder, part) => folder.then((dir) => dir.getDirectoryHandle(part)), navigator.storage.getDirectory()).then((dir) => dir.getFileHandle(name.split('/').pop(), { create: true })).then((handle) => handle.createWritable({ keepExistingData: true })).then((writer) => writer.truncate(size).then(() => writer.close()))")
external fun opfsCut(name: String, size: Double): Promise<JsAny?>

// A picked browser File streamed into the store: the browser moves the bytes, none pass through the page.
@JsFun("(file, name) => name.split('/').slice(0, -1).reduce((folder, part) => folder.then((dir) => dir.getDirectoryHandle(part)), navigator.storage.getDirectory()).then((dir) => dir.getFileHandle(name.split('/').pop(), { create: true })).then((handle) => handle.createWritable()).then((writer) => file.stream().pipeTo(writer)).then(() => file.size)")
external fun opfsKeep(file: JsAny, name: String): Promise<JsNumber>

suspend fun <T : JsAny?> Promise<T>.await(): T = suspendCancellableCoroutine { cont ->
    this.then(
        onFulfilled = { result ->
            cont.resume(result)
            null
        },
        onRejected = { error ->
            cont.resumeWithException(RuntimeException("Promise rejected: $error"))
            null
        },
    )
}

actual suspend fun fileSize(name: String): Long = opfsSize(name).await().toDouble().toLong()

actual suspend fun fileWrite(name: String, at: Long, bytes: ByteArray) {
    opfsWrite(name, at.toDouble(), bytes.toInt8Array()).await()
}

actual suspend fun fileRead(name: String, at: Long, size: Int): ByteArray {
    return opfsRead(name, at.toDouble(), size).await().toByteArray()
}

actual suspend fun fileUrl(name: String): String = opfsUrl(name).await().toString()

actual suspend fun fileKeep(name: String, picked: PlatformFile): Long {
    val file = picked.webFile as? WebFile.FileWrapper ?: error("The picked file is a folder.")
    return opfsKeep(file.file, name).await().toDouble().toLong()
}

actual suspend fun fileClose(name: String) {
    opfsClose(name).await()
}

actual suspend fun fileAppend(name: String, bytes: ByteArray) {
    opfsAppend(name, bytes.toInt8Array()).await()
}

actual suspend fun fileCut(name: String, size: Long) {
    opfsCut(name, size.toDouble()).await()
}

@JsFun("(name) => name.split('/').slice(0, -1).reduce((folder, part) => folder.then((dir) => dir.getDirectoryHandle(part)), navigator.storage.getDirectory()).then((dir) => dir.removeEntry(name.split('/').pop())).then(() => null, () => null)")
external fun opfsDelete(name: String): Promise<JsAny?>

actual suspend fun fileDelete(name: String) {
    opfsDelete(name).await()
}

@JsFun("(name) => name.split('/').reduce((folder, part) => folder.then((dir) => dir.getDirectoryHandle(part, { create: true })), navigator.storage.getDirectory()).then(() => null)")
external fun opfsFolderCreate(name: String): Promise<JsAny?>

actual suspend fun folderCreate(name: String) {
    opfsFolderCreate(name).await()
}
