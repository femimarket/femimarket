package market.femi.ui

import io.github.vinceglb.filekit.FileKit
import io.github.vinceglb.filekit.filesDir
import io.github.vinceglb.filekit.path
import java.io.File
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

// On a device or emulator: a folder among the app's files. A file written into a folder that is not there fails;
// folderCreate makes the folder and the ones above it; a file in it is written, sized, read and removed by its name,
// folder and file.
class FolderDeviceTest {
    @Test
    fun aFileInAFolderIsWrittenAndReadByItsName() {
        File("${FileKit.filesDir.path}/files/foldertest").deleteRecursively()
        assertThrows(java.io.IOException::class.java) { runBlocking { fileWrite("foldertest/inner/file.hcl", 0, ByteArray(1)) } }
        runBlocking { folderCreate("foldertest/inner") }
        assertTrue(File("${FileKit.filesDir.path}/files/foldertest/inner").isDirectory)
        runBlocking { folderCreate("foldertest/inner") }
        val bytes = "screen \"inside\" {}\n".encodeToByteArray()
        runBlocking {
            fileWrite("foldertest/inner/file.hcl", 0, bytes)
            fileClose("foldertest/inner/file.hcl")
        }
        assertEquals(bytes.size.toLong(), runBlocking { fileSize("foldertest/inner/file.hcl") })
        assertArrayEquals(bytes, runBlocking { fileRead("foldertest/inner/file.hcl", 0, bytes.size) })
        runBlocking { fileDelete("foldertest/inner/file.hcl") }
        assertEquals(-1L, runBlocking { fileSize("foldertest/inner/file.hcl") })
        File("${FileKit.filesDir.path}/files/foldertest").deleteRecursively()
    }
}
