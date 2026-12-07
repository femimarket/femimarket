package market.femi.ui

import io.github.vinceglb.filekit.PlatformFile

/** A piece of a file: the most read or written at once, and the most one upload request carries. */
const val PIECE_BYTES = 1024 * 1024

/** The files this device keeps, each by name, read and written in pieces so a large one never sits in memory whole: a
 *  file in the app's folder on phones and desktops, a file in the browser's own storage (OPFS) on web. The size is -1
 *  when there is no such file; a write past the end grows the file; a read past the end gives fewer bytes; the
 *  address is one the audio player plays from the device. */
expect suspend fun fileSize(name: String): Long

expect suspend fun fileWrite(name: String, at: Long, bytes: ByteArray)

expect suspend fun fileRead(name: String, at: Long, size: Int): ByteArray

expect suspend fun fileUrl(name: String): String

/** The end of a run of writes to `name`: on web the bytes written since the first write are kept only now, as the
 *  browser holds them in a swap file until then; elsewhere every write is kept at once and this is nothing. */
expect suspend fun fileClose(name: String)

/** A file picked on this device, copied whole under `name` a piece at a time, never read into memory whole; its size. */
expect suspend fun fileKeep(name: String, picked: PlatformFile): Long

/** `bytes` put on the end of `name`, kept at once, the file made when there is none: the one write a batch file gets. */
expect suspend fun fileAppend(name: String, bytes: ByteArray)

/** `name` cut to its first `size` bytes. */
expect suspend fun fileCut(name: String, size: Long)

/** `name` removed from the device; nothing happens when there is no such file. */
expect suspend fun fileDelete(name: String)

/** A folder made among the files this device keeps, the folders above it with it, as `mkdir -p` makes one; nothing
 *  happens when it is there already. A file's name may hold folders, `folder/file`: it is read and written inside
 *  them, and a write never makes a folder, so a file in a folder that is not there fails. */
expect suspend fun folderCreate(name: String)
