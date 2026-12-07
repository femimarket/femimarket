package market.femi.ui

import kotlinx.coroutines.sync.withLock
import okio.ByteString.Companion.toByteString

/** The size in bytes of the table file `name`; 0 when there is none. */
expect suspend fun tableSize(name: String): Long

/** `size` bytes of the table file `name` from `at`: fewer at its end, none when there is no file. */
expect suspend fun tableRead(name: String, at: Long, size: Int): ByteArray

/** `bytes` written into the table file `name` at `at`, in place: the file is made or grown when needed and no other
 *  byte of it is touched. It returns once the device has them on disk. */
expect suspend fun tableWrite(name: String, at: Long, bytes: ByteArray)

/** The table file `name` replaced whole by `bytes`: written beside it and moved over it in one step (an atomic
 *  move), so a stop mid-write leaves the old file. */
expect suspend fun tableReplace(name: String, bytes: ByteArray)

/** The table file `name` cut to its first `size` bytes: what is after them is gone and no other byte is touched. */
expect suspend fun tableCut(name: String, size: Long)

/** `value` written as JSON into the table file `name` at `at` by kotlinx.serialization's own encodeToBufferedSink,
 *  straight into the file: no text and no bytes of it are made first. The file is made when needed. It returns once
 *  the device has them on disk. */
expect suspend fun <T> tableEncode(name: String, at: Long, json: kotlinx.serialization.json.Json, serializer: kotlinx.serialization.SerializationStrategy<T>, value: T)

/** The JSON values of the table file `name`, one after another with white space between, read by
 *  kotlinx.serialization's own decodeBufferedSourceToSequence straight from the file: its bytes are not read into
 *  memory first and no text of them is made. None when there is no file. */
expect suspend fun <T> tableDecode(name: String, json: kotlinx.serialization.json.Json, deserializer: kotlinx.serialization.DeserializationStrategy<T>): List<T>

/** The place of the first row of the table file `name`, its rows `stride` bytes long, whose bytes at `at` are
 *  `value`; -1 when no row has them. Only those bytes of each row are read. */
expect suspend fun tableFind(name: String, stride: Int, at: Int, value: ByteArray): Long

/** The names of the table files that start with `prefix`, in no order. A table's side files (its journal, a
 *  replacement being written) are not tables and are left out. */
expect suspend fun tableList(prefix: String): List<String>

/** The table file `from` renamed to `to` in one step, replacing any table of that name (an atomic move). */
expect suspend fun tableRename(from: String, to: String)

/** The table file `name` removed; nothing when there is none. */
expect suspend fun tableDelete(name: String)

/** The tables this device keeps, each a file of rows under the name a screen gave it, as the server keeps its own:
 *  a screen's table calls, and the reader's own kept copies of files it fetched. */
class Tables {
    private val locks = HashMap<String, kotlinx.coroutines.sync.Mutex>()

    // The tables whose side file has been looked at since the app started.
    private val checked = HashSet<String>()

    // One table's reads and writes one at a time. A table's first use since the app started finishes a write a stop
    // cut short, as a database replays its journal: a side file that is whole (its last 32 bytes are the SHA-256 of
    // the rest) is written into the table again, one that is not is the note of a write that never reached the
    // table, and either way it is removed.
    suspend fun <T> locked(name: String, block: suspend () -> T): T =
        locks.getOrPut(name) { kotlinx.coroutines.sync.Mutex() }.withLock {
            if (checked.add(name)) {
                val note = tableRead("$name.journal", 0, tableSize("$name.journal").toInt())
                if (note.size > SHA256_BYTES && note.toByteString(0, note.size - SHA256_BYTES).sha256().toByteArray().contentEquals(note.copyOfRange(note.size - SHA256_BYTES, note.size))) {
                    val writes = okio.Buffer().write(note, 0, note.size - SHA256_BYTES)
                    while (!writes.exhausted()) {
                        val place = writes.readLongLe()
                        tableWrite(name, place, writes.readByteArray(writes.readIntLe().toLong()))
                    }
                }
                tableDelete("$name.journal")
            }
            block()
        }

    // Bytes written into the table at their places and nothing else, under the table's lock. Each place and its bytes
    // are noted in the table's side file first, with the SHA-256 of the note at its end, and only then written into
    // the table; the side file is removed last. A stop at any point leaves the table as it was or as it was meant
    // to be, never part of each: the write-ahead journal a database keeps for writes in place.
    suspend fun write(name: String, writes: List<Pair<Long, ByteArray>>) {
        val note = okio.Buffer()
        for ((place, bytes) in writes) {
            note.writeLongLe(place)
            note.writeIntLe(bytes.size)
            note.write(bytes)
        }
        val noted = note.readByteArray()
        tableWrite("$name.journal", 0, noted + noted.toByteString().sha256().toByteArray())
        for ((place, bytes) in writes) tableWrite(name, place, bytes)
        tableDelete("$name.journal")
    }

    // The file of `from` becomes the table `to`, under both locks, `from` first then `to`, always in name order so
    // two renames cannot deadlock.
    suspend fun rename(from: String, to: String) {
        val (first, second) = if (from < to) from to to else to to from
        locked(first) {
            locked(second) {
                tableRename(from, to)
            }
        }
    }

    suspend fun delete(name: String) {
        locked(name) {
            tableDelete(name)
        }
    }
}

/** The bytes of a SHA-256. */
const val SHA256_BYTES = 32

// The name a table is kept under: the address's path, the site and query left out, "/" as ".".
fun tableName(url: String): String = io.ktor.http.Url(url).encodedPath.trim('/').replace('/', '.')

/** The bytes an address answers, kept on the device under the address's path: fetched afresh and kept while the
 *  device is online, the kept copy when it is not or the fetch fails and a copy is held. */
suspend fun State.keptBytes(url: String, fetch: suspend () -> ByteArray): ByteArray {
    val name = tableName(url)
    if (deviceOnline()) {
        try {
            val bytes = fetch()
            if (bytes.isNotEmpty()) tables.locked(name) { tableReplace(name, bytes) }
            return bytes
        } catch (e: kotlin.coroutines.cancellation.CancellationException) {
            throw e
        } catch (e: Throwable) {
            val held = tables.locked(name) { tableRead(name, 0, tableSize(name).toInt()) }
            if (held.isEmpty()) throw e
            return held
        }
    }
    val held = tables.locked(name) { tableRead(name, 0, tableSize(name).toInt()) }
    if (held.isEmpty()) error("This couldn't be loaded. This device is offline and has no copy of it yet.")
    return held
}
