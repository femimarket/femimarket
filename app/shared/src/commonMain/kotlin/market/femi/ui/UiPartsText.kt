@file:OptIn(
    ExperimentalMaterial3Api::class,
    ExperimentalMaterial3ExpressiveApi::class,
    ExperimentalMaterial3AdaptiveApi::class,
    ExperimentalLayoutApi::class,
    ExperimentalFoundationApi::class,
)

package market.femi.ui

import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.horizontalScroll
import kotlin.io.encoding.Base64
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.offset
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.Alignment
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Badge
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.adaptive.ExperimentalMaterial3AdaptiveApi
import androidx.compose.material3.carousel.HorizontalUncontainedCarousel
import androidx.compose.material3.carousel.rememberCarouselState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import io.ktor.client.request.get
import io.ktor.client.statement.readRawBytes
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import com.mikepenz.markdown.model.collectAsStreamingMarkdownState
import coil3.compose.AsyncImage
import io.github.kdroidfilter.composemediaplayer.VideoPlayerSurface
import io.github.kdroidfilter.composemediaplayer.rememberVideoPlayerState
import kotlin.math.roundToInt
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.waitForUpOrCancellation
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember

// The words of query in bold on the tertiary container, as a search result marks what was searched for.
fun highlighted(text: String, query: String, background: Color, color: Color): AnnotatedString =
    buildAnnotatedString {
        append(text)
        for (word in query.split(' ').filter { it.isNotBlank() }) {
            var at = text.indexOf(word, ignoreCase = true)
            while (at >= 0) {
                addStyle(SpanStyle(background = background, color = color, fontWeight = FontWeight.Bold), at, at + word.length)
                at = text.indexOf(word, at + word.length, ignoreCase = true)
            }
        }
    }


// markdown { content | chunks, retain_state, immediate, colors { }, typography { } }: the Markdown library's own
// functions, one to one, each setting under the library's own parameter name. content is a text:
// Markdown(rememberMarkdownState(content, retainState, immediate)). chunks is a flow of pieces of text:
// Markdown(chunks.collectAsStreamingMarkdownState()), the library's entry for text still being written. colors { } is
// markdownColor() and typography { } is markdownTypography(); a typography setting names one of the reader's text
// styles. A setting the page does not give keeps the library's default.
@Composable
fun DrawMarkdown(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    val colors = block.blocks("colors").singleOrNull()
    val typography = block.blocks("typography").singleOrNull()
    val plainColors = com.mikepenz.markdown.m3.markdownColor()
    val plainTypography = com.mikepenz.markdown.m3.markdownTypography()
    val given = MaterialTheme.typography
    val drawnColors =
        if (colors == null) plainColors
        else com.mikepenz.markdown.m3.markdownColor(
            text = scope.colorAttr(colors, "text", plainColors.text),
            codeBackground = scope.colorAttr(colors, "code_background", plainColors.codeBackground),
            inlineCodeBackground = scope.colorAttr(colors, "inline_code_background", plainColors.inlineCodeBackground),
            dividerColor = scope.colorAttr(colors, "divider_color", plainColors.dividerColor),
            tableBackground = scope.colorAttr(colors, "table_background", plainColors.tableBackground),
            highlightText = scope.colorAttr(colors, "highlight_text", plainColors.highlightText),
            highlightBackground = scope.colorAttr(colors, "highlight_background", plainColors.highlightBackground),
        )
    val drawnTypography =
        if (typography == null) plainTypography
        else com.mikepenz.markdown.m3.markdownTypography(
            h1 = TEXT_STYLES[scope.word(typography, "h1")]?.invoke(given) ?: plainTypography.h1,
            h2 = TEXT_STYLES[scope.word(typography, "h2")]?.invoke(given) ?: plainTypography.h2,
            h3 = TEXT_STYLES[scope.word(typography, "h3")]?.invoke(given) ?: plainTypography.h3,
            h4 = TEXT_STYLES[scope.word(typography, "h4")]?.invoke(given) ?: plainTypography.h4,
            h5 = TEXT_STYLES[scope.word(typography, "h5")]?.invoke(given) ?: plainTypography.h5,
            h6 = TEXT_STYLES[scope.word(typography, "h6")]?.invoke(given) ?: plainTypography.h6,
            text = TEXT_STYLES[scope.word(typography, "text")]?.invoke(given) ?: plainTypography.text,
            code = TEXT_STYLES[scope.word(typography, "code")]?.invoke(given) ?: plainTypography.code,
            inlineCode = TEXT_STYLES[scope.word(typography, "inline_code")]?.invoke(given) ?: plainTypography.inlineCode,
            quote = TEXT_STYLES[scope.word(typography, "quote")]?.invoke(given) ?: plainTypography.quote,
            paragraph = TEXT_STYLES[scope.word(typography, "paragraph")]?.invoke(given) ?: plainTypography.paragraph,
            ordered = TEXT_STYLES[scope.word(typography, "ordered")]?.invoke(given) ?: plainTypography.ordered,
            bullet = TEXT_STYLES[scope.word(typography, "bullet")]?.invoke(given) ?: plainTypography.bullet,
            list = TEXT_STYLES[scope.word(typography, "list")]?.invoke(given) ?: plainTypography.list,
            table = TEXT_STYLES[scope.word(typography, "table")]?.invoke(given) ?: plainTypography.table,
            alertTitle = TEXT_STYLES[scope.word(typography, "alert_title")]?.invoke(given) ?: plainTypography.alertTitle,
        )
    // code_header = true draws the library's own bar over a block of code: its language and a copy button.
    val drawnComponents =
        if (block.attr("code_header") != null && scope.flag(block, "code_header"))
            com.mikepenz.markdown.compose.components.markdownComponents(
                codeFence = {
                    com.mikepenz.markdown.compose.elements.MarkdownCodeFence(it.content, it.node, style = it.typography.code) { code, language, style ->
                        com.mikepenz.markdown.compose.elements.MarkdownCodeBackground(
                            color = com.mikepenz.markdown.compose.LocalMarkdownColors.current.codeBackground,
                            shape = androidx.compose.foundation.shape.RoundedCornerShape(com.mikepenz.markdown.compose.LocalMarkdownDimens.current.codeBackgroundCornerSize),
                            modifier = Modifier.fillMaxWidth().padding(vertical = 8.dp),
                            showHeader = true,
                            language = language,
                            code = code,
                        ) {
                            Text(
                                text = code,
                                style = style,
                                color = com.mikepenz.markdown.compose.LocalMarkdownColors.current.text,
                                modifier = Modifier.horizontalScroll(androidx.compose.foundation.rememberScrollState()).padding(com.mikepenz.markdown.compose.LocalMarkdownPadding.current.codeBlock),
                            )
                        }
                    }
                },
            )
        else com.mikepenz.markdown.compose.components.markdownComponents()
    if (block.attr("chunks") != null)
        com.mikepenz.markdown.m3.Markdown(
            streamingMarkdownState = @Suppress("UNCHECKED_CAST") (scope.given(block, "chunks") as? kotlinx.coroutines.flow.Flow<String> ?: kotlinx.coroutines.flow.emptyFlow()).collectAsStreamingMarkdownState(),
            colors = drawnColors,
            typography = drawnTypography,
            components = drawnComponents,
            modifier = scope.modifier(block, modifier),
        )
    else
        com.mikepenz.markdown.m3.Markdown(
            markdownState =
                com.mikepenz.markdown.model.rememberMarkdownState(
                    scope.shown(block, "content"),
                    retainState = block.attr("retain_state") != null && scope.flag(block, "retain_state"),
                    immediate = block.attr("immediate") != null && scope.flag(block, "immediate"),
                ),
            colors = drawnColors,
            typography = drawnTypography,
            components = drawnComponents,
            modifier = scope.modifier(block, modifier),
        )
}

@Composable
fun DrawText(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    if (block.attr("highlight") != null) {
        Text(
            text =
                highlighted(
                    scope.shown(block, "value"),
                    scope.word(block, "highlight"),
                    MaterialTheme.colorScheme.tertiaryContainer,
                    MaterialTheme.colorScheme.onTertiaryContainer,
                ),
            style = scope.style(block),
            color = scope.colorAttr(block, "color", Color.Unspecified),
            textAlign = if (scope.word(block, "text_align") == "center") TextAlign.Center else null,
            maxLines =
                if (scope.amount(block, "max_lines") >= 0.0)
                    scope.amount(block, "max_lines").toInt()
                else Int.MAX_VALUE,
            overflow =
                if (scope.amount(block, "max_lines") >= 0.0) TextOverflow.Ellipsis
                else TextOverflow.Clip,
            modifier = scope.modifier(block, modifier, clicks = true),
        )
    } else {
        // Words are what whitespace separates, counted from 0. underline_words and highlight_words mark words by that
        // count; on_long_press_word gets `it` = { word, last, x, top, bottom, height } in dp: the first and last words
        // held, where they sit in the text, and the text's height. A tap then fires on_click.
        val value = scope.shown(block, "value")
        val words = Regex("\\S+").findAll(value).map { it.range }.toList()
        val underlined =
            if (block.attr("underline_words") == null) emptyList()
            else scope.words(block, "underline_words").mapNotNull { it.toDoubleOrNull()?.toInt() }
        val highlighted =
            if (block.attr("highlight_words") == null) emptyList()
            else scope.words(block, "highlight_words").mapNotNull { it.toDoubleOrNull()?.toInt() }
        // fallback_fonts (UiScope.fonts): a font is fetched only once the text holds one of its letters.
        val fallbacks = scope.fonts(block)
        val needed = fallbacks.filter { (_, ranges) -> value.any { letter -> ranges.any { letter.code in it } } }.map { it.first }
        LaunchedEffect(needed) {
            for (url in needed) if (loadedFonts[url] == null)
                try {
                    loadedFonts[url] = fontFamilyOf(url, scope.run.state.keptBytes(url) { scope.run.state.http.client.get(url).readRawBytes() })
                } catch (e: kotlin.coroutines.cancellation.CancellationException) {
                    throw e
                } catch (e: Throwable) {
                    scope.run.state.logger.e(e) { "[UiPartsText] the font $url did not load" }
                }
        }
        val marked =
            buildAnnotatedString {
                append(value)
                var start = 0
                while (start < value.length) {
                    val font = fallbacks.firstOrNull { (_, ranges) -> ranges.any { value[start].code in it } }?.let { loadedFonts[it.first] }
                    var end = start + 1
                    while (end < value.length && fallbacks.firstOrNull { (_, ranges) -> ranges.any { value[end].code in it } }?.let { loadedFonts[it.first] } == font) end += 1
                    if (font != null) addStyle(SpanStyle(fontFamily = font), start, end)
                    start = end
                }
                // Two marked words side by side are one mark, the space between them included.
                for (index in underlined) {
                    val range = words.getOrNull(index)
                    val next = words.getOrNull(index + 1)
                    val end = if (next != null && underlined.contains(index + 1)) next.first else if (range != null) range.last + 1 else 0
                    if (range != null) addStyle(SpanStyle(textDecoration = TextDecoration.Underline), range.first, end)
                }
                for (index in highlighted) {
                    val range = words.getOrNull(index)
                    val next = words.getOrNull(index + 1)
                    val end = if (next != null && highlighted.contains(index + 1)) next.first else if (range != null) range.last + 1 else 0
                    if (range != null) addStyle(SpanStyle(background = MaterialTheme.colorScheme.primaryContainer), range.first, end)
                }
            }
        val held = block.blocks("on_long_press_word").singleOrNull()
        val selecting = block.blocks("on_select_words").singleOrNull()
        val click = block.blocks("on_click").singleOrNull()
        var laidOut by remember { mutableStateOf<TextLayoutResult?>(null) }
        Text(
            text = marked,
            style = scope.style(block),
            color = scope.colorAttr(block, "color", Color.Unspecified),
            textAlign = if (scope.word(block, "text_align") == "center") TextAlign.Center else null,
            maxLines =
                if (scope.amount(block, "max_lines") >= 0.0)
                    scope.amount(block, "max_lines").toInt()
                else Int.MAX_VALUE,
            overflow =
                if (scope.amount(block, "max_lines") >= 0.0) TextOverflow.Ellipsis
                else TextOverflow.Clip,
            onTextLayout = { laidOut = it },
            modifier =
                scope.modifier(block, modifier, clicks = held == null).then(
                    if (held == null) Modifier
                    else
                        Modifier.pointerInput(value) {
                            // A tap fires on_click. A hold picks the word under the finger; sliding on picks every
                            // word up to the one under it, firing on_select_words with it = { word, last } as it
                            // changes; letting go fires on_long_press_word.
                            awaitEachGesture {
                                val down = awaitFirstDown()
                                var cancelled = false
                                val up =
                                    withTimeoutOrNull(viewConfiguration.longPressTimeoutMillis) {
                                        waitForUpOrCancellation().also { if (it == null) cancelled = true }
                                    }
                                if (cancelled) return@awaitEachGesture
                                if (up != null) {
                                    if (click != null) scope.run.fire(click, scope.locals)
                                    return@awaitEachGesture
                                }
                                val layout = laidOut ?: return@awaitEachGesture
                                val start = words.indexOfFirst { layout.getOffsetForPosition(down.position) in it.first..it.last + 1 }
                                if (start < 0) return@awaitEachGesture
                                var end = start
                                if (selecting != null)
                                    scope.run.fire(selecting, scope.locals + ("it" to mapOf("word" to start.toDouble(), "last" to start.toDouble())))
                                while (true) {
                                    val change = awaitPointerEvent().changes.firstOrNull { it.id == down.id } ?: break
                                    change.consume()
                                    if (!change.pressed) break
                                    val over = words.indexOfFirst { layout.getOffsetForPosition(change.position) in it.first..it.last + 1 }
                                    if (over >= 0 && over != end) {
                                        end = over
                                        if (selecting != null)
                                            scope.run.fire(
                                                selecting,
                                                scope.locals + ("it" to mapOf("word" to minOf(start, end).toDouble(), "last" to maxOf(start, end).toDouble())),
                                            )
                                    }
                                }
                                val firstBox = layout.getBoundingBox(words[minOf(start, end)].first)
                                val lastBox = layout.getBoundingBox(words[maxOf(start, end)].last)
                                scope.run.fire(
                                    held,
                                    scope.locals +
                                        ("it" to
                                            mapOf(
                                                "word" to minOf(start, end).toDouble(),
                                                "last" to maxOf(start, end).toDouble(),
                                                "x" to (firstBox.left / density).toDouble(),
                                                "top" to (firstBox.top / density).toDouble(),
                                                "bottom" to (lastBox.bottom / density).toDouble(),
                                                "height" to (layout.size.height / density).toDouble(),
                                            )),
                                )
                            }
                        }
                ),
        )
    }
}

@Composable
fun DrawTextField(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    UiTextField(scope, block, scope.modifier(block, modifier))
}

@Composable
fun DrawIcon(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    Icon(
        scope.icon(block, "name"),
        contentDescription =
            if (block.attr("description") == null) null else scope.shown(block, "description"),
        modifier = scope.modifier(block, modifier),
        tint = scope.colorAttr(block, "tint", LocalContentColor.current),
    )
}

@Composable
fun DrawBadge(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    Badge(
        modifier = scope.modifier(block, modifier),
        containerColor = scope.colorAttr(block, "color", MaterialTheme.colorScheme.error),
        contentColor = scope.colorAttr(block, "content_color", MaterialTheme.colorScheme.onError),
    ) {
        Text(
            text = scope.shown(block, "label"),
            fontFamily =
                if (scope.word(block, "font") == "monospace") FontFamily.Monospace else null,
        )
    }
}

@Composable
fun DrawProgress(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    if (block.attr("value") == null) {
        LinearProgressIndicator(
            modifier = scope.modifier(block, modifier),
            color = scope.colorAttr(block, "color", MaterialTheme.colorScheme.primary),
            trackColor =
                scope.colorAttr(
                    block,
                    "track_color",
                    MaterialTheme.colorScheme.secondaryContainer,
                ),
        )
    } else {
        val progress = scope.amount(block, "value").toFloat()
        LinearProgressIndicator(
            progress = { progress },
            modifier = scope.modifier(block, modifier),
            color = scope.colorAttr(block, "color", MaterialTheme.colorScheme.primary),
            trackColor =
                scope.colorAttr(
                    block,
                    "track_color",
                    MaterialTheme.colorScheme.secondaryContainer,
                ),
        )
    }
}

@Composable
fun DrawSpinner(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    CircularProgressIndicator(
        modifier = scope.modifier(block, modifier),
        strokeWidth =
            if (scope.amount(block, "stroke") >= 0.0) scope.amount(block, "stroke").dp else 4.dp,
    )
}

@Composable
fun DrawImage(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    val travel = scope.amount(block, "parallax")
    val shift =
        if (travel < 0.0) Modifier
        else {
            val scroll = scope.run.scroll(scope.word(block, "parallax_scroll"))
            val viewport = scope.amount(block, "parallax_viewport").toFloat()
            val frame = scope.amount(block, "parallax_frame").toFloat()
            val y = scope.amount(block, "parallax_y").toFloat()
            Modifier.offset {
                val progress =
                    ((scroll.value + viewport.dp.toPx() - y) /
                            (viewport.dp.toPx() + frame.dp.toPx()))
                        .coerceIn(0f, 1f)
                IntOffset(0, ((progress - 1f) * travel.toFloat().dp.toPx()).roundToInt())
            }
        }
    AsyncImage(
        model =
            if (scope.word(block, "data") != "") Base64.decode(scope.word(block, "data"))
            else scope.word(block, "url"),
        contentDescription = if (block.attr("description") == null) null else scope.shown(block, "description"),
        contentScale =
            if (scope.word(block, "content_scale") == "crop") ContentScale.Crop
            else ContentScale.Fit,
        modifier = scope.modifier(block, modifier).then(shift),
    )
}

@Composable
fun DrawVideo(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    val player = rememberVideoPlayerState()
    val url = scope.word(block, "url")
    LaunchedEffect(url) {
        player.loop = scope.flag(block, "loop")
        player.volume = if (scope.flag(block, "muted")) 0f else 1f
        player.openUri(url)
    }
    val description = if (block.attr("description") == null) null else scope.shown(block, "description")
    // A video that fails fires its on_error once.
    LaunchedEffect(player.error) { if (player.error != null) scope.fire(block, "on_error") }
    // The web player fills all the space it is given, so the video's own size is this box's.
    Box(
        modifier =
            if (description == null) scope.modifier(block, modifier)
            else scope.modifier(block, modifier).semantics { contentDescription = description },
    ) {
        VideoPlayerSurface(
            playerState = player,
            modifier = Modifier.fillMaxSize(),
            contentScale =
                if (scope.word(block, "content_scale") == "crop") ContentScale.Crop
                else ContentScale.Fit,
            overlay = {
                // A loading indicator until the video plays.
                if (!player.isPlaying && player.error == null)
                    Box(modifier = Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                        CircularProgressIndicator(modifier = Modifier.semantics { contentDescription = "Loading video" })
                    }
            },
        )
    }
}

@Composable
fun DrawCarousel(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    val items = block.body.filterIsInstance<UiBlock>()
    HorizontalUncontainedCarousel(
        state = rememberCarouselState { items.size },
        itemWidth = scope.amount(block, "item_width").dp,
        modifier = scope.modifier(block, modifier),
        itemSpacing =
            if (scope.amount(block, "item_spacing") >= 0.0) scope.amount(block, "item_spacing").dp
            else 0.dp,
    ) { index ->
        val item = items[index]
        UiDrawBlock(
            scope,
            item,
            if (item.attr("mask_clip") == null) Modifier
            else
                Modifier.maskClip(
                    scope.shapeOf(scope.shown(item, "mask_clip")),
                ),
        )
    }
}

@Composable
fun DrawEmbed(scope: UiScope, block: UiBlock) {
    UiScreen(
        scope.run.state,
        scope.word(block, "screen"),
        if (block.attr("a") == null) 0L else scope.amount(block, "a").toLong(),
        scope.word(block, "b"),
    )
}
