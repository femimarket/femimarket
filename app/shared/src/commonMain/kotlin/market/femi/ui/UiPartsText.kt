@file:OptIn(
    ExperimentalMaterial3Api::class,
    ExperimentalMaterial3ExpressiveApi::class,
    ExperimentalMaterial3AdaptiveApi::class,
    ExperimentalLayoutApi::class,
    ExperimentalFoundationApi::class,
)

package market.femi.ui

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

@Composable
fun DrawText(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    if (block.attr("highlight") != null) {
        Text(
            text =
                highlighted(
                    text(scope.eval(block.required("value"))),
                    scope.word(block, "highlight"),
                    MaterialTheme.colorScheme.tertiaryContainer,
                    MaterialTheme.colorScheme.onTertiaryContainer,
                ),
            style = scope.style(block),
            color = scope.colorAttr(block, "color", Color.Unspecified),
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
        val value = text(scope.eval(block.required("value")))
        val words = Regex("\\S+").findAll(value).map { it.range }.toList()
        val underlined =
            if (block.attr("underline_words") == null) emptyList()
            else (scope.eval(block.required("underline_words")) as List<*>).mapNotNull { text(it).toDoubleOrNull()?.toInt() }
        val highlighted =
            if (block.attr("highlight_words") == null) emptyList()
            else (scope.eval(block.required("highlight_words")) as List<*>).mapNotNull { text(it).toDoubleOrNull()?.toInt() }
        // fallback_fonts = [{ url, ranges = "0600-06FF 0750-077F" }]: a letter in a font's ranges is drawn in that
        // font, as a web page's unicode-range does; a font is fetched only once the text holds one of its letters.
        val fallbacks =
            if (block.attr("fallback_fonts") == null) emptyList()
            else
                (scope.eval(block.required("fallback_fonts")) as List<*>).map { fallback ->
                    text(scope.get(fallback, "url")) to
                        text(scope.get(fallback, "ranges")).split(" ").map { range ->
                            range.substringBefore("-").toInt(16)..range.substringAfter("-").toInt(16)
                        }
                }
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
        iconOf(scope.word(block, "name")),
        contentDescription =
            if (block.attr("description") == null) null else scope.word(block, "description"),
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
            text = text(scope.eval(block.required("label"))),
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
        val progress = number(scope.eval(block.required("value"))).toFloat()
        LinearProgressIndicator(
            progress = { progress },
            modifier = scope.modifier(block, modifier),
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
        contentDescription = if (block.attr("description") == null) null else scope.word(block, "description"),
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
    val description = if (block.attr("description") == null) null else scope.word(block, "description")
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
                    scope.shapeOf(text(scope.eval(item.required("mask_clip")))),
                ),
        )
    }
}

@Composable
fun DrawEmbed(scope: UiScope, block: UiBlock) {
    val b = block.attr("b")
    UiScreen(
        scope.run.state,
        scope.word(block, "screen"),
        scope.long(block, "a"),
        if (b == null) "" else text(scope.eval(b)),
    )
}
