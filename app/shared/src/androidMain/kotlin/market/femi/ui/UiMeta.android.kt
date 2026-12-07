package market.femi.ui

import io.github.vinceglb.filekit.FileKit
import io.github.vinceglb.filekit.filesDir
import io.github.vinceglb.filekit.path
import market.femi.Ffi

// Each call is the FFI's function of the same name, handed the file's full path in the app's own folder.
actual suspend fun readId3(file: String): String = Ffi.readId3("${FileKit.filesDir.path}/files/$file")

actual suspend fun writeId3(file: String, patch: String) = Ffi.writeId3("${FileKit.filesDir.path}/files/$file", patch)

actual suspend fun readXmp(file: String): String = Ffi.readXmp("${FileKit.filesDir.path}/files/$file")

actual suspend fun writeXmp(file: String, namespace: String, key: String, value: String) = Ffi.writeXmp("${FileKit.filesDir.path}/files/$file", namespace, key, value)

actual suspend fun deleteXmp(file: String, namespace: String, key: String) = Ffi.deleteXmp("${FileKit.filesDir.path}/files/$file", namespace, key)

actual suspend fun extractId3Picture(file: String, kind: String, outPath: String) = Ffi.extractId3Picture("${FileKit.filesDir.path}/files/$file", kind, "${FileKit.filesDir.path}/files/$outPath")

actual suspend fun extractId3Object(file: String, description: String, outPath: String) = Ffi.extractId3Object("${FileKit.filesDir.path}/files/$file", description, "${FileKit.filesDir.path}/files/$outPath")

actual suspend fun embedId3Picture(file: String, inPath: String, mime: String, kind: String, description: String) = Ffi.embedId3Picture("${FileKit.filesDir.path}/files/$file", "${FileKit.filesDir.path}/files/$inPath", mime, kind, description)

actual suspend fun embedId3Object(file: String, inPath: String, mime: String, fileName: String, description: String) = Ffi.embedId3Object("${FileKit.filesDir.path}/files/$file", "${FileKit.filesDir.path}/files/$inPath", mime, fileName, description)
