package market.femi.ui

import io.github.vinceglb.filekit.FileKit
import io.github.vinceglb.filekit.filesDir
import io.github.vinceglb.filekit.path
import kotlin.test.Test
import kotlin.test.assertContentEquals
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertTrue
import kotlinx.coroutines.runBlocking
import okio.FileSystem
import okio.Path.Companion.toPath

// On the iPhone simulator: a folder among the app's files. A file written into a folder that is not there fails;
// folderCreate makes the folder and the ones above it; a file in it is written, sized, read and removed by its name,
// folder and file.
class FolderIosTest {
    @Test
    fun aFileInAFolderIsWrittenAndReadByItsName() {
        FileSystem.SYSTEM.deleteRecursively("${FileKit.filesDir.path}/files/foldertest".toPath(), mustExist = false)
        FileSystem.SYSTEM.createDirectories("${FileKit.filesDir.path}/files".toPath())
        assertFailsWith<okio.IOException> { runBlocking { fileWrite("foldertest/inner/file.hcl", 0, ByteArray(1)) } }
        runBlocking { folderCreate("foldertest/inner") }
        assertTrue(FileSystem.SYSTEM.metadata("${FileKit.filesDir.path}/files/foldertest/inner".toPath()).isDirectory)
        runBlocking { folderCreate("foldertest/inner") }
        val bytes = "screen \"inside\" {}\n".encodeToByteArray()
        runBlocking {
            fileWrite("foldertest/inner/file.hcl", 0, bytes)
            fileClose("foldertest/inner/file.hcl")
        }
        assertEquals(bytes.size.toLong(), runBlocking { fileSize("foldertest/inner/file.hcl") })
        assertContentEquals(bytes, runBlocking { fileRead("foldertest/inner/file.hcl", 0, bytes.size) })
        runBlocking { fileDelete("foldertest/inner/file.hcl") }
        assertEquals(-1L, runBlocking { fileSize("foldertest/inner/file.hcl") })
        FileSystem.SYSTEM.deleteRecursively("${FileKit.filesDir.path}/files/foldertest".toPath(), mustExist = false)
    }
}
