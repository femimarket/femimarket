package market.femi.ui

import io.ktor.client.statement.readRawBytes
import io.ktor.client.request.get
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Compress
import androidx.compose.material.icons.filled.History
import androidx.compose.material.icons.filled.ExpandLess
import androidx.compose.material.icons.filled.ExpandMore
import androidx.compose.material.icons.filled.Stop
import androidx.compose.material.icons.filled.Expand
import androidx.compose.material.icons.filled.PauseCircle
import androidx.compose.material.icons.filled.HeartBroken
import androidx.compose.material.icons.filled.Straight
import androidx.compose.material.icons.filled.TurnRight
import androidx.compose.material.icons.filled.HorizontalRule
import androidx.compose.material.icons.filled.SwapHoriz
import androidx.compose.material.icons.filled.Shuffle
import androidx.compose.material.icons.filled.VisibilityOff
import androidx.compose.material.icons.filled.Block
import androidx.compose.material.icons.filled.PersonOutline
import androidx.compose.material.icons.filled.AccountBalance
import androidx.compose.material.icons.filled.Forest
import androidx.compose.material.icons.filled.Casino
import androidx.compose.material.icons.filled.FamilyRestroom
import androidx.compose.material.icons.filled.Handshake
import androidx.compose.material.icons.filled.SentimentVeryDissatisfied
import androidx.compose.material.icons.filled.QuestionMark
import androidx.compose.material.icons.filled.WbSunny
import androidx.compose.material.icons.filled.Sync
import androidx.compose.material.icons.filled.Contrast
import androidx.compose.material.icons.filled.Remove
import androidx.compose.material.icons.filled.Save
import androidx.compose.material.icons.filled.Translate
import androidx.compose.material.icons.filled.Upload
import androidx.compose.material.icons.filled.ZoomIn
import androidx.compose.material.icons.filled.ZoomOut
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.automirrored.filled.ArrowForward
import androidx.compose.material.icons.automirrored.filled.Chat
import androidx.compose.material.icons.automirrored.filled.KeyboardArrowRight
import androidx.compose.material.icons.filled.RocketLaunch
import androidx.compose.material.icons.automirrored.filled.Reply
import androidx.compose.material.icons.automirrored.filled.Send
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.AddPhotoAlternate
import androidx.compose.material.icons.filled.ArrowDownward
import androidx.compose.material.icons.filled.ArrowDropDown
import androidx.compose.material.icons.filled.ArrowUpward
import androidx.compose.material.icons.filled.AutoAwesome
import androidx.compose.material.icons.filled.ContentCopy
import androidx.compose.material.icons.filled.BookmarkAdd
import androidx.compose.material.icons.filled.Bookmarks
import androidx.compose.material.icons.filled.Cake
import androidx.compose.material.icons.filled.CalendarMonth
import androidx.compose.material.icons.filled.Category
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Clear
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.DateRange
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.Description
import androidx.compose.material.icons.filled.Dns
import androidx.compose.material.icons.filled.Edit
import androidx.compose.material.icons.filled.Favorite
import androidx.compose.material.icons.filled.Forward5
import androidx.compose.material.icons.filled.Replay5
import androidx.compose.material.icons.filled.Lyrics
import androidx.compose.material.icons.filled.Download
import androidx.compose.material.icons.filled.ChevronRight
import androidx.compose.material.icons.filled.DragIndicator
import androidx.compose.material.icons.filled.ChevronLeft
import androidx.compose.material.icons.filled.FilterList
import androidx.compose.material.icons.filled.Folder
import androidx.compose.material.icons.filled.Forum
import androidx.compose.material.icons.filled.Groups
import androidx.compose.material.icons.filled.LocationOn
import androidx.compose.material.icons.filled.MarkChatRead
import androidx.compose.material.icons.filled.MoreVert
import androidx.compose.material.icons.filled.MusicNote
import androidx.compose.material.icons.filled.Pause
import androidx.compose.material.icons.filled.Person
import androidx.compose.material.icons.filled.PhotoCamera
import androidx.compose.material.icons.filled.PhotoLibrary
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.PushPin
import androidx.compose.material.icons.filled.Scale
import androidx.compose.material.icons.filled.Schedule
import androidx.compose.material.icons.filled.Search
import androidx.compose.material.icons.filled.SearchOff
import androidx.compose.material.icons.filled.Summarize
import androidx.compose.material.icons.filled.Swipe
import androidx.compose.material.icons.filled.Timelapse
import androidx.compose.material.icons.filled.Videocam
import androidx.compose.material.icons.filled.VolunteerActivism
import androidx.compose.material.icons.filled.Wc
import androidx.compose.material.icons.filled.Work
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialShapes
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Shapes
import androidx.compose.material3.Typography
import androidx.compose.material3.toShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.graphics.shapes.RoundedPolygon

fun alignmentOf(name: String): Alignment =
    when (name) {
        "center" -> Alignment.Center
        "top_start" -> Alignment.TopStart
        "top_end" -> Alignment.TopEnd
        "bottom_start" -> Alignment.BottomStart
        "bottom_end" -> Alignment.BottomEnd
        "center_start" -> Alignment.CenterStart
        "center_end" -> Alignment.CenterEnd
        "top_center" -> Alignment.TopCenter
        "bottom_center" -> Alignment.BottomCenter
        "start" -> Alignment.TopStart
        "end" -> Alignment.TopEnd
        "" -> Alignment.TopStart
        else -> error("no alignment named $name")
    }

// An alignment by the name an attribute gives: not given is the top start, and so is a name the reader has no
// alignment for, or one that cannot be worked out, which the page's `error` then says.
fun UiScope.alignment(block: UiBlock, name: String): Alignment =
    if (block.attr(name) == null) Alignment.TopStart
    else
        try {
            alignmentOf(text(eval(block.required(name))))
        } catch (e: RuntimeException) {
            run.state.logger.e(e) { "[UiDraw] ${e.message}" }
            run.values["error"] = (e.message ?: e.toString()).take(300)
            Alignment.TopStart
        }

val TEXT_STYLES: Map<String, (Typography) -> TextStyle> =
    mapOf(
        "display_large" to { typography -> typography.displayLarge },
        "display_medium" to { typography -> typography.displayMedium },
        "display_small" to { typography -> typography.displaySmall },
        "headline_large" to { typography -> typography.headlineLarge },
        "headline_medium" to { typography -> typography.headlineMedium },
        "headline_small" to { typography -> typography.headlineSmall },
        "title_large" to { typography -> typography.titleLarge },
        "title_medium" to { typography -> typography.titleMedium },
        "title_small" to { typography -> typography.titleSmall },
        "body_large" to { typography -> typography.bodyLarge },
        "body_medium" to { typography -> typography.bodyMedium },
        "body_small" to { typography -> typography.bodySmall },
        "label_large" to { typography -> typography.labelLarge },
        "label_medium" to { typography -> typography.labelMedium },
        "label_small" to { typography -> typography.labelSmall },
    )

val FONT_WEIGHTS: Map<String, FontWeight> =
    mapOf(
        "semibold" to FontWeight.SemiBold,
        "bold" to FontWeight.Bold,
        "medium" to FontWeight.Medium,
        "normal" to FontWeight.Normal,
    )

@Composable
fun UiScope.style(block: UiBlock): TextStyle {
    // A style the reader has none for leaves the text in the style around it, and the page's `error` says which.
    val styleName = word(block, "style")
    val named = if (styleName == "") null else TEXT_STYLES[styleName]
    if (styleName != "" && named == null) run.values["error"] = "no text style named $styleName at line ${block.line}"
    val base = if (named == null) androidx.compose.material3.LocalTextStyle.current else named(MaterialTheme.typography)
    val fontName = word(block, "font")
    // A font named by its URL is fetched once through the app's HTTP client, so it carries the page's login; the
    // text draws in the base font until it arrives.
    val fontUrl = if (fontName.contains("/")) fontName else ""
    LaunchedEffect(fontUrl) {
        if (fontUrl != "" && loadedFonts[fontUrl] == null)
            try {
                loadedFonts[fontUrl] = fontFamilyOf(fontUrl, run.state.http.client.get(fontUrl).readRawBytes())
            } catch (e: kotlin.coroutines.cancellation.CancellationException) {
                throw e
            } catch (e: Throwable) {
                run.state.logger.e(e) { "[UiStyle] the font $fontUrl did not load" }
            }
    }
    // A size or a line height not given, failed or under 0 is the base's: a text cannot be drawn with one under 0.
    val fontSize = amount(block, "font_size")
    val lineHeight = amount(block, "line_height")
    val weightName = word(block, "font_weight")
    val weight = if (weightName == "") null else FONT_WEIGHTS[weightName]
    if (weightName != "" && weight == null) run.values["error"] = "no font weight named $weightName at line ${block.line}"
    return base.copy(
        fontSize = if (fontSize < 0.0) base.fontSize else fontSize.sp,
        lineHeight = if (lineHeight < 0.0) base.lineHeight else lineHeight.sp,
        fontFamily =
            if (fontName == "monospace") FontFamily.Monospace
            else if (fontUrl != "") loadedFonts[fontUrl] ?: base.fontFamily
            else base.fontFamily,
        fontWeight = weight ?: base.fontWeight,
    )
}

@Composable
fun UiScope.colorAttr(block: UiBlock, name: String, absent: Color): Color {
    val named = word(block, name)
    return if (named == "") absent else colorOf(named)
}

val SCHEME_COLORS: Map<String, (ColorScheme) -> Color> =
    mapOf(
        "primary" to { scheme -> scheme.primary },
        "on_primary" to { scheme -> scheme.onPrimary },
        "primary_container" to { scheme -> scheme.primaryContainer },
        "on_primary_container" to { scheme -> scheme.onPrimaryContainer },
        "secondary" to { scheme -> scheme.secondary },
        "secondary_container" to { scheme -> scheme.secondaryContainer },
        "on_secondary_container" to { scheme -> scheme.onSecondaryContainer },
        "tertiary" to { scheme -> scheme.tertiary },
        "on_tertiary" to { scheme -> scheme.onTertiary },
        "tertiary_container" to { scheme -> scheme.tertiaryContainer },
        "on_tertiary_container" to { scheme -> scheme.onTertiaryContainer },
        "surface" to { scheme -> scheme.surface },
        "on_surface" to { scheme -> scheme.onSurface },
        "surface_variant" to { scheme -> scheme.surfaceVariant },
        "on_surface_variant" to { scheme -> scheme.onSurfaceVariant },
        "surface_container" to { scheme -> scheme.surfaceContainer },
        "surface_container_low" to { scheme -> scheme.surfaceContainerLow },
        "surface_container_high" to { scheme -> scheme.surfaceContainerHigh },
        "surface_container_highest" to { scheme -> scheme.surfaceContainerHighest },
        "outline_variant" to { scheme -> scheme.outlineVariant },
        "error" to { scheme -> scheme.error },
        "on_error" to { scheme -> scheme.onError },
        "error_container" to { scheme -> scheme.errorContainer },
        "on_error_container" to { scheme -> scheme.onErrorContainer },
        "background" to { scheme -> scheme.background },
    )

@Composable
fun UiScope.colorOf(name: String): Color {
    val at = name.indexOf('@')
    val scheme = SCHEME_COLORS[name]
    val alpha = if (at == -1) null else name.substring(at + 1).toFloatOrNull()
    val hex = if (name.startsWith("#") && name.length == HEX_COLOR_LENGTH) name.substring(1).toLongOrNull(HEX_RADIX) else null
    return when {
        alpha != null -> colorOf(name.substring(0, at)).copy(alpha = alpha)
        name == "content" -> LocalContentColor.current
        name == "transparent" -> Color.Transparent
        hex != null -> Color(0xFF000000 or hex)
        scheme != null -> scheme(MaterialTheme.colorScheme)
        // A name the reader has no colour for is no colour: what is drawn takes the colour around it, and the page's
        // `error` says which name.
        else -> {
            run.values["error"] = "no color named $name"
            Color.Unspecified
        }
    }
}

val THEME_SHAPES: Map<String, (Shapes) -> Shape> =
    mapOf(
        "extra_large" to { shapes -> shapes.extraLarge },
        "large" to { shapes -> shapes.large },
        "medium" to { shapes -> shapes.medium },
        "small" to { shapes -> shapes.small },
    )

@OptIn(ExperimentalMaterial3ExpressiveApi::class)
val MATERIAL_SHAPES: Map<String, RoundedPolygon> =
    mapOf(
        "square" to MaterialShapes.Square,
        "slanted" to MaterialShapes.Slanted,
        "arch" to MaterialShapes.Arch,
        "fan" to MaterialShapes.Fan,
        "arrow" to MaterialShapes.Arrow,
        "semi_circle" to MaterialShapes.SemiCircle,
        "oval" to MaterialShapes.Oval,
        "pill" to MaterialShapes.Pill,
        "triangle" to MaterialShapes.Triangle,
        "diamond" to MaterialShapes.Diamond,
        "clam_shell" to MaterialShapes.ClamShell,
        "pentagon" to MaterialShapes.Pentagon,
        "gem" to MaterialShapes.Gem,
        "sunny" to MaterialShapes.Sunny,
        "very_sunny" to MaterialShapes.VerySunny,
        "cookie_4_sided" to MaterialShapes.Cookie4Sided,
        "cookie_6_sided" to MaterialShapes.Cookie6Sided,
        "cookie_7_sided" to MaterialShapes.Cookie7Sided,
        "cookie_9_sided" to MaterialShapes.Cookie9Sided,
        "cookie_12_sided" to MaterialShapes.Cookie12Sided,
        "ghostish" to MaterialShapes.Ghostish,
        "clover_4_leaf" to MaterialShapes.Clover4Leaf,
        "clover_8_leaf" to MaterialShapes.Clover8Leaf,
        "burst" to MaterialShapes.Burst,
        "soft_burst" to MaterialShapes.SoftBurst,
        "boom" to MaterialShapes.Boom,
        "soft_boom" to MaterialShapes.SoftBoom,
        "flower" to MaterialShapes.Flower,
        "puffy" to MaterialShapes.Puffy,
        "puffy_diamond" to MaterialShapes.PuffyDiamond,
        "pixel_circle" to MaterialShapes.PixelCircle,
        "pixel_triangle" to MaterialShapes.PixelTriangle,
        "bun" to MaterialShapes.Bun,
        "heart" to MaterialShapes.Heart,
    )

@OptIn(ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun UiScope.shapeOf(name: String): Shape {
    val theme = THEME_SHAPES[name]
    val material = MATERIAL_SHAPES[name]
    val rounded = if (name.startsWith("rounded:")) name.removePrefix("rounded:").toDoubleOrNull() else null
    val corners = if (name.startsWith("corners:")) name.removePrefix("corners:").split(",").mapNotNull { it.toDoubleOrNull() } else emptyList()
    return when {
        name == "circle" -> CircleShape
        theme != null -> theme(MaterialTheme.shapes)
        material != null -> material.toShape()
        rounded != null -> RoundedCornerShape(rounded.dp)
        corners.size == CORNER_COUNT ->
            RoundedCornerShape(
                topStart = corners[0].dp,
                topEnd = corners[1].dp,
                bottomEnd = corners[2].dp,
                bottomStart = corners[3].dp,
            )
        // A name the reader has no shape for, or sizes that are not numbers or not four, is the plain rectangle, and
        // the page's `error` says which name.
        else -> {
            run.values["error"] = "no shape named $name"
            androidx.compose.ui.graphics.RectangleShape
        }
    }
}

val ICONS: Map<String, ImageVector> =
    mapOf(
        "ArrowBack" to Icons.AutoMirrored.Filled.ArrowBack,
        "ArrowForward" to Icons.AutoMirrored.Filled.ArrowForward,
        "Favorite" to Icons.Filled.Favorite,
        "Forward5" to Icons.Filled.Forward5,
        "Replay5" to Icons.Filled.Replay5,
        "Lyrics" to Icons.Filled.Lyrics,
        "Download" to Icons.Filled.Download,
        "Sync" to Icons.Filled.Sync,
        "ChevronRight" to Icons.Filled.ChevronRight,
        "DragIndicator" to Icons.Filled.DragIndicator,
        "ChevronLeft" to Icons.Filled.ChevronLeft,
        "Pause" to Icons.Filled.Pause,
        "PlayArrow" to Icons.Filled.PlayArrow,
        "RocketLaunch" to Icons.Filled.RocketLaunch,
        "Chat" to Icons.AutoMirrored.Filled.Chat,
        "KeyboardArrowRight" to Icons.AutoMirrored.Filled.KeyboardArrowRight,
        "Reply" to Icons.AutoMirrored.Filled.Reply,
        "Send" to Icons.AutoMirrored.Filled.Send,
        "Add" to Icons.Filled.Add,
        "ArrowDropDown" to Icons.Filled.ArrowDropDown,
        "BookmarkAdd" to Icons.Filled.BookmarkAdd,
        "Bookmarks" to Icons.Filled.Bookmarks,
        "FilterList" to Icons.Filled.FilterList,
        "AddPhotoAlternate" to Icons.Filled.AddPhotoAlternate,
        "ArrowDownward" to Icons.Filled.ArrowDownward,
        "ArrowUpward" to Icons.Filled.ArrowUpward,
        "AutoAwesome" to Icons.Filled.AutoAwesome,
        "ContentCopy" to Icons.Filled.ContentCopy,
        "Contrast" to Icons.Filled.Contrast,
        "Cake" to Icons.Filled.Cake,
        "CalendarMonth" to Icons.Filled.CalendarMonth,
        "Category" to Icons.Filled.Category,
        "Compress" to Icons.Filled.Compress,
        "Expand" to Icons.Filled.Expand,
        "PauseCircle" to Icons.Filled.PauseCircle,
        "HeartBroken" to Icons.Filled.HeartBroken,
        "Straight" to Icons.Filled.Straight,
        "TurnRight" to Icons.Filled.TurnRight,
        "HorizontalRule" to Icons.Filled.HorizontalRule,
        "SwapHoriz" to Icons.Filled.SwapHoriz,
        "Shuffle" to Icons.Filled.Shuffle,
        "VisibilityOff" to Icons.Filled.VisibilityOff,
        "Block" to Icons.Filled.Block,
        "PersonOutline" to Icons.Filled.PersonOutline,
        "AccountBalance" to Icons.Filled.AccountBalance,
        "Forest" to Icons.Filled.Forest,
        "Casino" to Icons.Filled.Casino,
        "FamilyRestroom" to Icons.Filled.FamilyRestroom,
        "Handshake" to Icons.Filled.Handshake,
        "SentimentVeryDissatisfied" to Icons.Filled.SentimentVeryDissatisfied,
        "QuestionMark" to Icons.Filled.QuestionMark,
        "WbSunny" to Icons.Filled.WbSunny,
        "Check" to Icons.Filled.Check,
        "History" to Icons.Filled.History,
        "ExpandLess" to Icons.Filled.ExpandLess,
        "ExpandMore" to Icons.Filled.ExpandMore,
        "Stop" to Icons.Filled.Stop,
        "Clear" to Icons.Filled.Clear,
        "Close" to Icons.Filled.Close,
        "DateRange" to Icons.Filled.DateRange,
        "Delete" to Icons.Filled.Delete,
        "Description" to Icons.Filled.Description,
        "Dns" to Icons.Filled.Dns,
        "Edit" to Icons.Filled.Edit,
        "Folder" to Icons.Filled.Folder,
        "Forum" to Icons.Filled.Forum,
        "Groups" to Icons.Filled.Groups,
        "LocationOn" to Icons.Filled.LocationOn,
        "MarkChatRead" to Icons.Filled.MarkChatRead,
        "MoreVert" to Icons.Filled.MoreVert,
        "MusicNote" to Icons.Filled.MusicNote,
        "Swipe" to Icons.Filled.Swipe,
        "VolunteerActivism" to Icons.Filled.VolunteerActivism,
        "Person" to Icons.Filled.Person,
        "PhotoCamera" to Icons.Filled.PhotoCamera,
        "PhotoLibrary" to Icons.Filled.PhotoLibrary,
        "PushPin" to Icons.Filled.PushPin,
        "Scale" to Icons.Filled.Scale,
        "Schedule" to Icons.Filled.Schedule,
        "Search" to Icons.Filled.Search,
        "SearchOff" to Icons.Filled.SearchOff,
        "Summarize" to Icons.Filled.Summarize,
        "Timelapse" to Icons.Filled.Timelapse,
        "Wc" to Icons.Filled.Wc,
        "Work" to Icons.Filled.Work,
        "Videocam" to Icons.Filled.Videocam,
        "Remove" to Icons.Filled.Remove,
        "Save" to Icons.Filled.Save,
        "Translate" to Icons.Filled.Translate,
        "Upload" to Icons.Filled.Upload,
        "ZoomIn" to Icons.Filled.ZoomIn,
        "ZoomOut" to Icons.Filled.ZoomOut,
    )

fun iconOf(name: String): ImageVector = ICONS[name] ?: error("no icon named $name")

// An icon by the name an attribute gives. A name the reader has no icon for, one that cannot be worked out, or none
// at all is the question mark, and the page's `error` says which.
fun UiScope.icon(block: UiBlock, name: String): ImageVector =
    try {
        iconOf(text(eval(block.required(name))))
    } catch (e: RuntimeException) {
        run.state.logger.e(e) { "[UiDraw] ${e.message}" }
        run.values["error"] = (e.message ?: e.toString()).take(300)
        ICONS.getValue("QuestionMark")
    }

// fallback_fonts = [{ url, ranges = "0600-06FF 0750-077F" }], as each font's address and the letters it is for: a
// letter in a font's ranges is drawn in that font, as a web page's unicode-range does. Not given, or failed, is none.
fun UiScope.fonts(block: UiBlock): List<Pair<String, List<IntRange>>> =
    if (block.attr("fallback_fonts") == null) emptyList()
    else
        try {
            list(eval(block.required("fallback_fonts"))).map { fallback ->
                text(get(fallback, "url")) to
                    text(get(fallback, "ranges")).split(" ").map { range ->
                        range.substringBefore("-").toInt(16)..range.substringAfter("-").toInt(16)
                    }
            }
        } catch (e: RuntimeException) {
            run.state.logger.e(e) { "[UiDraw] ${e.message}" }
            run.values["error"] = (e.message ?: e.toString()).take(300)
            emptyList()
        }
