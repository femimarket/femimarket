package market.femi.ui

import androidx.compose.ui.text.font.FontFamily

// Android draws a font only from a file, so the bytes are written to one in the app's temporary folder first.
actual fun fontFamilyOf(url: String, bytes: ByteArray): FontFamily {
    val file = java.io.File.createTempFile("font", ".ttf")
    file.writeBytes(bytes)
    return FontFamily(androidx.compose.ui.text.font.Font(file))
}
