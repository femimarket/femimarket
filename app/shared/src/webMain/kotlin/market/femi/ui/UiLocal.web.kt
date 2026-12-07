@file:OptIn(ExperimentalWasmJsInterop::class)

package market.femi.ui

import kotlin.js.ExperimentalWasmJsInterop
import kotlin.js.Promise
import kotlinx.serialization.json.okio.decodeBufferedSourceToSequence
import kotlinx.serialization.json.okio.encodeToBufferedSink
import org.khronos.webgl.Int8Array
import org.khronos.webgl.toByteArray
import org.khronos.webgl.toInt8Array

// A table is a file in the browser's own storage (OPFS). The browser writes a file in place only through a sync
// access handle, which it gives only to a worker, so the tables' files are read and written in one worker the app
// starts at its first table call: one message a call, the bytes handed over and back, not copied. A handle is opened
// for the call and closed after it; a file another tab holds open is waited for. At that first call the browser is
// asked to keep this site's storage (StorageManager.persist), so it is not what the browser clears when it needs
// room: the tables are the user's work, not a cache.
@JsFun("""(op, name, at, size, bytes, to, stride) => {
    const app = globalThis;
    if (!app.tablesWorker) {
        if (navigator.storage && navigator.storage.persist) navigator.storage.persist();
        const source = `
            const root = navigator.storage.getDirectory();
            const open = async (name, create) => {
                const handle = await (await root).getFileHandle(name, { create });
                for (let tries = 0; ; tries++) {
                    try { return await handle.createSyncAccessHandle(); }
                    catch (error) {
                        if (error.name !== "NoModificationAllowedError" || tries > 500) throw error;
                        await new Promise((done) => setTimeout(done, 10));
                    }
                }
            };
            const missing = (error) => { if (error.name !== "NotFoundError") throw error; };
            onmessage = async (event) => {
                const call = event.data;
                try {
                    let out = null;
                    if (call.op === "size") {
                        out = 0;
                        try { const file = await open(call.name, false); try { out = file.getSize(); } finally { file.close(); } } catch (error) { missing(error); }
                    }
                    if (call.op === "read") {
                        out = new Int8Array(0);
                        try {
                            const file = await open(call.name, false);
                            try { const held = new Int8Array(call.size); const read = file.read(held, { at: call.at }); out = read === held.length ? held : held.slice(0, read); } finally { file.close(); }
                        } catch (error) { missing(error); }
                    }
                    if (call.op === "write") {
                        const file = await open(call.name, true);
                        try { file.write(call.bytes, { at: call.at }); file.flush(); } finally { file.close(); }
                    }
                    if (call.op === "replace") {
                        const file = await open(call.name + ".new", true);
                        try { file.truncate(0); file.write(call.bytes, { at: 0 }); file.flush(); } finally { file.close(); }
                        await (await (await root).getFileHandle(call.name + ".new")).move(await root, call.name);
                    }
                    if (call.op === "cut") {
                        const file = await open(call.name, false);
                        try { file.truncate(call.size); file.flush(); } finally { file.close(); }
                    }
                    if (call.op === "find") {
                        out = -1;
                        try {
                            const file = await open(call.name, false);
                            try {
                                const held = new Int8Array(call.bytes.length);
                                const rows = Math.floor(file.getSize() / call.stride);
                                for (let row = 0; row < rows && out < 0; row++) {
                                    file.read(held, { at: row * call.stride + call.at });
                                    if (held.every((byte, index) => byte === call.bytes[index])) out = row;
                                }
                            } finally { file.close(); }
                        } catch (error) { missing(error); }
                    }
                    if (call.op === "move") await (await (await root).getFileHandle(call.name)).move(await root, call.to);
                    if (call.op === "list") {
                        const names = [];
                        for await (const name of (await root).keys()) if (name.startsWith(call.name) && !name.endsWith(".journal") && !name.endsWith(".new")) names.push(name);
                        out = names.join("/");
                    }
                    if (call.op === "remove") { try { await (await root).removeEntry(call.name); } catch (error) { missing(error); } }
                    postMessage({ id: call.id, out }, out instanceof Int8Array ? [out.buffer] : []);
                } catch (error) {
                    postMessage({ id: call.id, error: String(error) });
                }
            };
        `;
        app.tablesCalls = new Map();
        app.tablesNext = 0;
        app.tablesWorker = new Worker(URL.createObjectURL(new Blob([source], { type: "text/javascript" })));
        app.tablesWorker.onmessage = (event) => {
            const call = app.tablesCalls.get(event.data.id);
            app.tablesCalls.delete(event.data.id);
            if (event.data.error) call.reject(new Error(event.data.error)); else call.resolve(event.data.out);
        };
    }
    return new Promise((resolve, reject) => {
        const id = ++app.tablesNext;
        app.tablesCalls.set(id, { resolve, reject });
        app.tablesWorker.postMessage({ id, op, name, at, size, bytes, to, stride }, bytes ? [bytes.buffer] : []);
    });
}""")
private external fun tablesCall(op: String, name: String, at: Double, size: Double, bytes: Int8Array?, to: String, stride: Double): Promise<JsAny?>

actual suspend fun tableSize(name: String): Long =
    tablesCall("size", name, 0.0, 0.0, null, "", 0.0).await<JsAny?>()!!.unsafeCast<JsNumber>().toDouble().toLong()

actual suspend fun tableRead(name: String, at: Long, size: Int): ByteArray =
    tablesCall("read", name, at.toDouble(), size.toDouble(), null, "", 0.0).await<JsAny?>()!!.unsafeCast<Int8Array>().toByteArray()

actual suspend fun tableWrite(name: String, at: Long, bytes: ByteArray) {
    tablesCall("write", name, at.toDouble(), 0.0, bytes.toInt8Array(), "", 0.0).await<JsAny?>()
}

actual suspend fun tableReplace(name: String, bytes: ByteArray) {
    tablesCall("replace", name, 0.0, 0.0, bytes.toInt8Array(), "", 0.0).await<JsAny?>()
}

actual suspend fun tableCut(name: String, size: Long) {
    tablesCall("cut", name, 0.0, size.toDouble(), null, "", 0.0).await<JsAny?>()
}

// The browser's file write takes an array, so here the serializer writes into Okio's buffer and the buffer's bytes
// are handed over: the one array is the browser's own need.
@OptIn(kotlinx.serialization.ExperimentalSerializationApi::class)
actual suspend fun <T> tableEncode(name: String, at: Long, json: kotlinx.serialization.json.Json, serializer: kotlinx.serialization.SerializationStrategy<T>, value: T) {
    val buffer = okio.Buffer()
    json.encodeToBufferedSink(serializer, value, buffer)
    tablesCall("write", name, at.toDouble(), 0.0, buffer.readByteArray().toInt8Array(), "", 0.0).await<JsAny?>()
}

// The browser hands a file's bytes over as an array, so here they are put into Okio's buffer and read from it.
@OptIn(kotlinx.serialization.ExperimentalSerializationApi::class)
actual suspend fun <T> tableDecode(name: String, json: kotlinx.serialization.json.Json, deserializer: kotlinx.serialization.DeserializationStrategy<T>): List<T> =
    json.decodeBufferedSourceToSequence(okio.Buffer().write(tableRead(name, 0, tableSize(name).toInt())), deserializer, kotlinx.serialization.json.DecodeSequenceMode.WHITESPACE_SEPARATED).toList()

actual suspend fun tableFind(name: String, stride: Int, at: Int, value: ByteArray): Long =
    tablesCall("find", name, at.toDouble(), 0.0, value.toInt8Array(), "", stride.toDouble()).await<JsAny?>()!!.unsafeCast<JsNumber>().toDouble().toLong()

actual suspend fun tableRename(from: String, to: String) {
    tablesCall("move", from, 0.0, 0.0, null, to, 0.0).await<JsAny?>()
}

// The worker answers the names as one text with / between them, a character no file name holds.
actual suspend fun tableList(prefix: String): List<String> =
    tablesCall("list", prefix, 0.0, 0.0, null, "", 0.0).await<JsAny?>()!!.unsafeCast<JsString>().toString().split("/").filter { it.isNotEmpty() }

actual suspend fun tableDelete(name: String) {
    tablesCall("remove", name, 0.0, 0.0, null, "", 0.0).await<JsAny?>()
}
