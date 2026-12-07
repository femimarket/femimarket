package market.femi.ui

import io.github.vinceglb.filekit.FileKit
import io.github.vinceglb.filekit.filesDir
import io.github.vinceglb.filekit.path
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.IO
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.okio.decodeBufferedSourceToSequence
import kotlinx.serialization.json.okio.encodeToBufferedSink
import okio.FileSystem
import okio.Path.Companion.toPath
import okio.buffer
import okio.use

// A table is a file in the app's folder, read and written at a position through Okio's FileHandle, off the main
// thread as DataStore's own writes were.

actual suspend fun tableSize(name: String): Long =
    withContext(Dispatchers.IO) { FileSystem.SYSTEM.metadataOrNull("${FileKit.filesDir.path}/tables/$name".toPath())?.size ?: 0L }

actual suspend fun tableRead(name: String, at: Long, size: Int): ByteArray =
    withContext(Dispatchers.IO) {
        if (!FileSystem.SYSTEM.exists("${FileKit.filesDir.path}/tables/$name".toPath())) return@withContext ByteArray(0)
        val bytes = ByteArray(size)
        val read = FileSystem.SYSTEM.openReadOnly("${FileKit.filesDir.path}/tables/$name".toPath()).use { it.read(at, bytes, 0, size) }
        if (read == size) bytes else bytes.copyOf(maxOf(read, 0))
    }

actual suspend fun tableWrite(name: String, at: Long, bytes: ByteArray) {
    withContext(Dispatchers.IO) {
        FileSystem.SYSTEM.createDirectories("${FileKit.filesDir.path}/tables".toPath())
        FileSystem.SYSTEM.openReadWrite("${FileKit.filesDir.path}/tables/$name".toPath()).use {
            it.write(at, bytes, 0, bytes.size)
            it.flush()
        }
    }
}

actual suspend fun tableReplace(name: String, bytes: ByteArray) {
    withContext(Dispatchers.IO) {
        FileSystem.SYSTEM.createDirectories("${FileKit.filesDir.path}/tables".toPath())
        FileSystem.SYSTEM.openReadWrite("${FileKit.filesDir.path}/tables/$name.new".toPath()).use {
            it.resize(0L)
            it.write(0L, bytes, 0, bytes.size)
            it.flush()
        }
        FileSystem.SYSTEM.atomicMove("${FileKit.filesDir.path}/tables/$name.new".toPath(), "${FileKit.filesDir.path}/tables/$name".toPath())
    }
}

actual suspend fun tableCut(name: String, size: Long) {
    withContext(Dispatchers.IO) { FileSystem.SYSTEM.openReadWrite(FileKit.filesDir.path.toPath() / "tables" / name).use { it.resize(size) } }
}

@OptIn(kotlinx.serialization.ExperimentalSerializationApi::class)
actual suspend fun <T> tableEncode(name: String, at: Long, json: kotlinx.serialization.json.Json, serializer: kotlinx.serialization.SerializationStrategy<T>, value: T) {
    withContext(Dispatchers.IO) {
        FileSystem.SYSTEM.createDirectories(FileKit.filesDir.path.toPath() / "tables")
        FileSystem.SYSTEM.openReadWrite(FileKit.filesDir.path.toPath() / "tables" / name).use { file ->
            file.sink(at).buffer().use { json.encodeToBufferedSink(serializer, value, it) }
            file.flush()
        }
    }
}

@OptIn(kotlinx.serialization.ExperimentalSerializationApi::class)
actual suspend fun <T> tableDecode(name: String, json: kotlinx.serialization.json.Json, deserializer: kotlinx.serialization.DeserializationStrategy<T>): List<T> =
    withContext(Dispatchers.IO) {
        if (!FileSystem.SYSTEM.exists(FileKit.filesDir.path.toPath() / "tables" / name)) return@withContext emptyList()
        FileSystem.SYSTEM.source(FileKit.filesDir.path.toPath() / "tables" / name).buffer().use { json.decodeBufferedSourceToSequence(it, deserializer, kotlinx.serialization.json.DecodeSequenceMode.WHITESPACE_SEPARATED).toList() }
    }

actual suspend fun tableFind(name: String, stride: Int, at: Int, value: ByteArray): Long =
    withContext(Dispatchers.IO) {
        if (!FileSystem.SYSTEM.exists("${FileKit.filesDir.path}/tables/$name".toPath())) return@withContext -1L
        FileSystem.SYSTEM.openReadOnly("${FileKit.filesDir.path}/tables/$name".toPath()).use { file ->
            val held = ByteArray(value.size)
            var found = -1L
            var row = 0L
            while (found < 0 && (row + 1) * stride <= file.size()) {
                file.read(row * stride + at, held, 0, held.size)
                if (held.contentEquals(value)) found = row
                row++
            }
            found
        }
    }

actual suspend fun tableRename(from: String, to: String) {
    withContext(Dispatchers.IO) {
        FileSystem.SYSTEM.atomicMove("${FileKit.filesDir.path}/tables/$from".toPath(), "${FileKit.filesDir.path}/tables/$to".toPath())
    }
}

actual suspend fun tableList(prefix: String): List<String> =
    withContext(Dispatchers.IO) {
        (FileSystem.SYSTEM.listOrNull("${FileKit.filesDir.path}/tables".toPath()) ?: emptyList()).map { it.name }.filter { it.startsWith(prefix) && !it.endsWith(".journal") && !it.endsWith(".new") }
    }

actual suspend fun tableDelete(name: String) {
    withContext(Dispatchers.IO) {
        FileSystem.SYSTEM.delete("${FileKit.filesDir.path}/tables/$name".toPath(), mustExist = false)
    }
}
