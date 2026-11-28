package market.femi.ui

import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.ui.text.font.FontFamily

/** A font file's bytes as a family the platform can draw. */
expect fun fontFamilyOf(url: String, bytes: ByteArray): FontFamily

/** The fonts pages named by URL, each fetched once through the app's HTTP client and kept while the app runs. */
val loadedFonts = mutableStateMapOf<String, FontFamily>()
