package market.femi.ui

import io.github.vinceglb.filekit.AndroidFile
import io.github.vinceglb.filekit.FileKit
import io.github.vinceglb.filekit.PlatformFile
import io.github.vinceglb.filekit.context
import io.github.vinceglb.filekit.filesDir
import io.github.vinceglb.filekit.path
import okio.FileSystem
import okio.Path.Companion.toPath

actual suspend fun fileSize(name: String): Long =
    FileSystem.SYSTEM.metadataOrNull("${FileKit.filesDir.path}/files/$name".toPath())?.size ?: -1

actual suspend fun fileWrite(name: String, at: Long, bytes: ByteArray) {
    FileSystem.SYSTEM.createDirectories("${FileKit.filesDir.path}/files".toPath())
    FileSystem.SYSTEM.openReadWrite("${FileKit.filesDir.path}/files/$name".toPath()).use { it.write(at, bytes, 0, bytes.size) }
}

actual suspend fun fileRead(name: String, at: Long, size: Int): ByteArray {
    val bytes = ByteArray(size)
    val read = FileSystem.SYSTEM.openReadOnly("${FileKit.filesDir.path}/files/$name".toPath()).use { it.read(at, bytes, 0, size) }
    return if (read == size) bytes else bytes.copyOf(maxOf(read, 0))
}

actual suspend fun fileUrl(name: String): String = "file://${FileKit.filesDir.path}/files/$name"

// A picked file is a content Uri as often as a path, so it is read through the content resolver, in pieces.
actual suspend fun fileKeep(name: String, picked: PlatformFile): Long {
    FileSystem.SYSTEM.createDirectories("${FileKit.filesDir.path}/files".toPath())
    val from =
        when (val file = picked.androidFile) {
            is AndroidFile.FileWrapper -> file.file.inputStream()
            is AndroidFile.UriWrapper -> FileKit.context.contentResolver.openInputStream(file.uri) ?: error("The picked file can't be opened.")
        }
    val piece = ByteArray(PIECE_BYTES)
    var at = 0L
    from.use {
        FileSystem.SYSTEM.openReadWrite("${FileKit.filesDir.path}/files/$name".toPath()).use { to ->
            while (true) {
                val read = from.read(piece, 0, piece.size)
                if (read <= 0) break
                to.write(at, piece, 0, read)
                at += read
            }
            to.resize(at)
        }
    }
    return at
}

actual suspend fun fileClose(name: String) {}

actual suspend fun fileAppend(name: String, bytes: ByteArray) {
    FileSystem.SYSTEM.createDirectories("${FileKit.filesDir.path}/files".toPath())
    FileSystem.SYSTEM.openReadWrite("${FileKit.filesDir.path}/files/$name".toPath()).use { it.write(it.size(), bytes, 0, bytes.size) }
}

actual suspend fun fileCut(name: String, size: Long) {
    FileSystem.SYSTEM.openReadWrite("${FileKit.filesDir.path}/files/$name".toPath()).use { it.resize(size) }
}

actual suspend fun fileDelete(name: String) {
    FileSystem.SYSTEM.delete("${FileKit.filesDir.path}/files/$name".toPath(), mustExist = false)
}

actual suspend fun folderCreate(name: String) {
    FileSystem.SYSTEM.createDirectories("${FileKit.filesDir.path}/files/$name".toPath())
}
