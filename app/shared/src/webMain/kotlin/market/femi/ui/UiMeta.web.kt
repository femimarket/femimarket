@file:OptIn(ExperimentalWasmJsInterop::class)

package market.femi.ui

import kotlin.js.ExperimentalWasmJsInterop
import kotlin.js.Promise
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.await

// Each call is the FFI's function of the same name (ffi/src/wasm.rs). A browser has no paths and gives a file that is
// read and written at a place only to a worker, so each call goes to the app's one FFI worker (ffi_worker.js), started
// at the first call: the call names the function, the files it takes ("read", or "replace" for the new file that takes
// the file's place when the function is done) and its texts, and the worker answers on the call's own port. A failure
// carries the function's own words inside the coroutine library's "Non-Kotlin exception" text, as hclToAst's does.
@JsFun("""(file) => new Promise((done, failed) => {
    const worker = globalThis.ffiWorker ??= new Worker("/ffi_worker.js", { type: "module" });
    const reply = new MessageChannel();
    reply.port1.onmessage = (event) => event.data.error === undefined ? done(event.data.answer) : failed(new Error(event.data.error));
    worker.postMessage({ name: "read_id3", files: [[file, "read"]], texts: [] }, [reply.port2]);
})""")
private external fun ffiReadId3(file: String): Promise<JsString>

@JsFun("""(file, patch) => new Promise((done, failed) => {
    const worker = globalThis.ffiWorker ??= new Worker("/ffi_worker.js", { type: "module" });
    const reply = new MessageChannel();
    reply.port1.onmessage = (event) => event.data.error === undefined ? done(null) : failed(new Error(event.data.error));
    worker.postMessage({ name: "write_id3", files: [[file, "read"], [file, "replace"]], texts: [patch] }, [reply.port2]);
})""")
private external fun ffiWriteId3(file: String, patch: String): Promise<JsAny?>

@JsFun("""(file) => new Promise((done, failed) => {
    const worker = globalThis.ffiWorker ??= new Worker("/ffi_worker.js", { type: "module" });
    const reply = new MessageChannel();
    reply.port1.onmessage = (event) => event.data.error === undefined ? done(event.data.answer) : failed(new Error(event.data.error));
    worker.postMessage({ name: "read_xmp", files: [[file, "read"]], texts: [] }, [reply.port2]);
})""")
private external fun ffiReadXmp(file: String): Promise<JsString>

@JsFun("""(file, namespace, key, value) => new Promise((done, failed) => {
    const worker = globalThis.ffiWorker ??= new Worker("/ffi_worker.js", { type: "module" });
    const reply = new MessageChannel();
    reply.port1.onmessage = (event) => event.data.error === undefined ? done(null) : failed(new Error(event.data.error));
    worker.postMessage({ name: "write_xmp", files: [[file, "read"], [file, "replace"]], texts: [namespace, key, value] }, [reply.port2]);
})""")
private external fun ffiWriteXmp(file: String, namespace: String, key: String, value: String): Promise<JsAny?>

@JsFun("""(file, namespace, key) => new Promise((done, failed) => {
    const worker = globalThis.ffiWorker ??= new Worker("/ffi_worker.js", { type: "module" });
    const reply = new MessageChannel();
    reply.port1.onmessage = (event) => event.data.error === undefined ? done(null) : failed(new Error(event.data.error));
    worker.postMessage({ name: "delete_xmp", files: [[file, "read"], [file, "replace"]], texts: [namespace, key] }, [reply.port2]);
})""")
private external fun ffiDeleteXmp(file: String, namespace: String, key: String): Promise<JsAny?>

@JsFun("""(file, kind, outPath) => new Promise((done, failed) => {
    const worker = globalThis.ffiWorker ??= new Worker("/ffi_worker.js", { type: "module" });
    const reply = new MessageChannel();
    reply.port1.onmessage = (event) => event.data.error === undefined ? done(null) : failed(new Error(event.data.error));
    worker.postMessage({ name: "extract_id3_picture", files: [[file, "read"], [outPath, "replace"]], texts: [kind] }, [reply.port2]);
})""")
private external fun ffiExtractId3Picture(file: String, kind: String, outPath: String): Promise<JsAny?>

@JsFun("""(file, description, outPath) => new Promise((done, failed) => {
    const worker = globalThis.ffiWorker ??= new Worker("/ffi_worker.js", { type: "module" });
    const reply = new MessageChannel();
    reply.port1.onmessage = (event) => event.data.error === undefined ? done(null) : failed(new Error(event.data.error));
    worker.postMessage({ name: "extract_id3_object", files: [[file, "read"], [outPath, "replace"]], texts: [description] }, [reply.port2]);
})""")
private external fun ffiExtractId3Object(file: String, description: String, outPath: String): Promise<JsAny?>

@JsFun("""(file, inPath, mime, kind, description) => new Promise((done, failed) => {
    const worker = globalThis.ffiWorker ??= new Worker("/ffi_worker.js", { type: "module" });
    const reply = new MessageChannel();
    reply.port1.onmessage = (event) => event.data.error === undefined ? done(null) : failed(new Error(event.data.error));
    worker.postMessage({ name: "embed_id3_picture", files: [[file, "read"], [inPath, "read"], [file, "replace"]], texts: [mime, kind, description] }, [reply.port2]);
})""")
private external fun ffiEmbedId3Picture(file: String, inPath: String, mime: String, kind: String, description: String): Promise<JsAny?>

@JsFun("""(file, inPath, mime, fileName, description) => new Promise((done, failed) => {
    const worker = globalThis.ffiWorker ??= new Worker("/ffi_worker.js", { type: "module" });
    const reply = new MessageChannel();
    reply.port1.onmessage = (event) => event.data.error === undefined ? done(null) : failed(new Error(event.data.error));
    worker.postMessage({ name: "embed_id3_object", files: [[file, "read"], [inPath, "read"], [file, "replace"]], texts: [mime, fileName, description] }, [reply.port2]);
})""")
private external fun ffiEmbedId3Object(file: String, inPath: String, mime: String, fileName: String, description: String): Promise<JsAny?>

actual suspend fun readId3(file: String): String =
    try {
        ffiReadId3(file).await<JsString>().toString()
    } catch (e: CancellationException) {
        throw e
    } catch (e: Throwable) {
        error(e.message ?: "the tag could not be read")
    }

actual suspend fun writeId3(file: String, patch: String) {
    try {
        ffiWriteId3(file, patch).await<JsAny?>()
    } catch (e: CancellationException) {
        throw e
    } catch (e: Throwable) {
        error(e.message ?: "the tag could not be written")
    }
}

actual suspend fun readXmp(file: String): String =
    try {
        ffiReadXmp(file).await<JsString>().toString()
    } catch (e: CancellationException) {
        throw e
    } catch (e: Throwable) {
        error(e.message ?: "the XMP could not be read")
    }

actual suspend fun writeXmp(file: String, namespace: String, key: String, value: String) {
    try {
        ffiWriteXmp(file, namespace, key, value).await<JsAny?>()
    } catch (e: CancellationException) {
        throw e
    } catch (e: Throwable) {
        error(e.message ?: "the XMP could not be written")
    }
}

actual suspend fun deleteXmp(file: String, namespace: String, key: String) {
    try {
        ffiDeleteXmp(file, namespace, key).await<JsAny?>()
    } catch (e: CancellationException) {
        throw e
    } catch (e: Throwable) {
        error(e.message ?: "the XMP could not be deleted")
    }
}

actual suspend fun extractId3Picture(file: String, kind: String, outPath: String) {
    try {
        ffiExtractId3Picture(file, kind, outPath).await<JsAny?>()
    } catch (e: CancellationException) {
        throw e
    } catch (e: Throwable) {
        error(e.message ?: "the picture could not be taken out of the tag")
    }
}

actual suspend fun extractId3Object(file: String, description: String, outPath: String) {
    try {
        ffiExtractId3Object(file, description, outPath).await<JsAny?>()
    } catch (e: CancellationException) {
        throw e
    } catch (e: Throwable) {
        error(e.message ?: "the object could not be taken out of the tag")
    }
}

actual suspend fun embedId3Picture(file: String, inPath: String, mime: String, kind: String, description: String) {
    try {
        ffiEmbedId3Picture(file, inPath, mime, kind, description).await<JsAny?>()
    } catch (e: CancellationException) {
        throw e
    } catch (e: Throwable) {
        error(e.message ?: "the picture could not be put into the tag")
    }
}

actual suspend fun embedId3Object(file: String, inPath: String, mime: String, fileName: String, description: String) {
    try {
        ffiEmbedId3Object(file, inPath, mime, fileName, description).await<JsAny?>()
    } catch (e: CancellationException) {
        throw e
    } catch (e: Throwable) {
        error(e.message ?: "the object could not be put into the tag")
    }
}
