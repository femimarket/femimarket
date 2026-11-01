@file:OptIn(
    ExperimentalMaterial3Api::class,
    ExperimentalMaterial3ExpressiveApi::class,
    ExperimentalMaterial3AdaptiveApi::class,
    ExperimentalLayoutApi::class,
    ExperimentalFoundationApi::class,
)

package market.femi.ui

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
        Text(
            text = text(scope.eval(block.required("value"))),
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
        model = scope.word(block, "url"),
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
