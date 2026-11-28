package market.femi.ui

import androidx.compose.ui.text.font.FontFamily

actual fun fontFamilyOf(url: String, bytes: ByteArray): FontFamily =
    FontFamily(androidx.compose.ui.text.platform.Font(identity = url, data = bytes))
