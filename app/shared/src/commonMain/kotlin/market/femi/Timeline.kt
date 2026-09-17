package market.femi

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.rememberTransformableState
import androidx.compose.foundation.gestures.transformable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshots.SnapshotStateMap
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import kotlin.math.roundToInt
import kotlin.time.Duration
import kotlin.time.Duration.Companion.minutes

data class TimelineData(
    val id: String,
    val endMs: Int,
    val label: String,
)

private const val LANE_HEIGHT = 46
private const val RULER_HEIGHT = 32
private const val LANE_LABEL_WIDTH = 96
private const val HANDLE_WIDTH = 14
private const val MINUTE_MS = 60_000
private const val MIN_SPAN_MS = 5 * MINUTE_MS

private fun clock(ms: Int): String {
    val minutes = ms / MINUTE_MS
    return "${(minutes / 60).toString().padStart(2, '0')}:${(minutes % 60).toString().padStart(2, '0')}"
}

@Composable
fun Timeline(
    cells: SnapshotStateMap<Pair<Int, Int>, TimelineData>,
    length: Duration = 10.minutes,
    rows: Int = 10,
    viewFrom: Duration = 0.minutes,
    onSelect: (Pair<Int, Int>, TimelineData) -> Unit,
    modifier: Modifier = Modifier,
) {
    val viewDensity = LocalDensity.current.density
    val across = rememberScrollState((viewFrom.inWholeMilliseconds * (2.5f / MINUTE_MS) * viewDensity).roundToInt())
    val lengthMs = length.inWholeMilliseconds.toInt()
    var dpPerMs by remember { mutableStateOf(2.5f / MINUTE_MS) }
    val zoom = rememberTransformableState { _, zoomChange, _, _ ->
        dpPerMs = (dpPerMs * zoomChange).coerceIn(0.5f / MINUTE_MS, 120f / MINUTE_MS)
    }
    val steps = listOf(MINUTE_MS, 5 * MINUTE_MS, 15 * MINUTE_MS, 30 * MINUTE_MS, 60 * MINUTE_MS, 120 * MINUTE_MS)
    val stepMs = steps.firstOrNull { it * dpPerMs >= 90f } ?: (120 * MINUTE_MS)
    val hasLabels = (0 until rows).any { (cells[it to 0]?.label).orEmpty().isNotBlank() }
    val labelWidth = if (hasLabels) LANE_LABEL_WIDTH else 0
    val contentWidth = (labelWidth + lengthMs * dpPerMs).dp
    val lanesHeight = (rows * LANE_HEIGHT).dp
    val contentHeight = (RULER_HEIGHT + rows * LANE_HEIGHT).dp
    val startpointBg = MaterialTheme.colorScheme.surfaceVariant
    val line = MaterialTheme.colorScheme.outlineVariant
    val muted = MaterialTheme.colorScheme.onSurfaceVariant
    val blockFill = MaterialTheme.colorScheme.tertiaryContainer
    val blockInk = MaterialTheme.colorScheme.onTertiaryContainer

    Box(modifier = modifier.horizontalScroll(across).transformable(zoom)) {
        Box(
            modifier = Modifier
                .width(contentWidth)
                .height(contentHeight),
        ) {
            generateSequence(0) { it + stepMs }
                .takeWhile { it < lengthMs }
                .forEach { at ->
                    val x = (labelWidth + at * dpPerMs).dp
                    Box(modifier = Modifier.offset(x = x, y = RULER_HEIGHT.dp).width(1.dp).height(lanesHeight).background(line))
                }
            Box(modifier = Modifier.offset(y = RULER_HEIGHT.dp).fillMaxWidth().height(1.dp).background(line))
            generateSequence(0) { it + stepMs }
                .takeWhile { it < lengthMs }
                .forEach { at ->
                    val x = (labelWidth + at * dpPerMs).dp
                    Text(
                        text = clock(at),
                        style = MaterialTheme.typography.labelMedium,
                        color = muted,
                        modifier = Modifier.offset(x = x + 4.dp, y = 6.dp),
                    )
                    Box(
                        modifier = Modifier
                            .offset(x = x, y = (RULER_HEIGHT - 8).dp)
                            .width(2.dp)
                            .height(8.dp)
                            .background(muted.copy(alpha = 0.5f)),
                    )
                }
            for (row in 0 until rows) {
                val laneY = (RULER_HEIGHT + row * LANE_HEIGHT).dp
                Box(modifier = Modifier.offset(y = laneY).fillMaxWidth().height(1.dp).background(line))
                cells.entries
                    .filter { it.key.first == row && it.key.second > 0 }
                    .forEach { (coord, data) ->
                        key(data.id) {
                            val start = coord.second
                            val x = (labelWidth + start * dpPerMs).dp
                            val w = ((data.endMs - start) * dpPerMs).dp
                            Box(
                                modifier = Modifier
                                    .offset(x = x, y = laneY + 3.dp)
                                    .width(w)
                                    .height((LANE_HEIGHT - 6).dp)
                                    .clip(RoundedCornerShape(6.dp))
                                    .background(blockFill)
                                    .border(width = 1.dp, color = blockInk.copy(alpha = 0.3f), shape = RoundedCornerShape(6.dp)),
                            ) {
                                Box(
                                    modifier = Modifier
                                        .fillMaxSize()
                                        .padding(horizontal = HANDLE_WIDTH.dp)
                                        .clickable { onSelect(coord, data) }
                                        .pointerInput(data.id, dpPerMs) {
                                            var acc = 0f
                                            var s = 0
                                            var e = 0
                                            var curKey = 0 to 0
                                            detectHorizontalDragGestures(
                                                onDragStart = {
                                                    val cur = cells.entries.firstOrNull { it.value.id == data.id }
                                                    if (cur != null) {
                                                        curKey = cur.key
                                                        s = cur.key.second
                                                        e = cur.value.endMs
                                                        acc = 0f
                                                    }
                                                },
                                                onHorizontalDrag = { change, dragAmount ->
                                                    change.consume()
                                                    acc += dragAmount
                                                    val deltaMs = (acc / (dpPerMs * density)).roundToInt()
                                                    val span = e - s
                                                    val ns = (s + deltaMs).coerceIn(0, lengthMs - span)
                                                    val b = cells[curKey]
                                                    if (b != null) {
                                                        cells.remove(curKey)
                                                        val nk = curKey.first to ns
                                                        cells[nk] = b.copy(endMs = ns + span)
                                                        curKey = nk
                                                    }
                                                },
                                            )
                                        },
                                    contentAlignment = Alignment.CenterStart,
                                ) {
                                    Text(
                                        text = data.label,
                                        style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.SemiBold),
                                        color = blockInk,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                }
                                Box(
                                    modifier = Modifier
                                        .align(Alignment.CenterStart)
                                        .width(HANDLE_WIDTH.dp)
                                        .fillMaxHeight()
                                        .background(blockInk.copy(alpha = 0.2f))
                                        .pointerInput(data.id, dpPerMs) {
                                            var acc = 0f
                                            var s = 0
                                            var e = 0
                                            var curKey = 0 to 0
                                            detectHorizontalDragGestures(
                                                onDragStart = {
                                                    val cur = cells.entries.firstOrNull { it.value.id == data.id }
                                                    if (cur != null) {
                                                        curKey = cur.key
                                                        s = cur.key.second
                                                        e = cur.value.endMs
                                                        acc = 0f
                                                    }
                                                },
                                                onHorizontalDrag = { change, dragAmount ->
                                                    change.consume()
                                                    acc += dragAmount
                                                    val deltaMs = (acc / (dpPerMs * density)).roundToInt()
                                                    val ns = (s + deltaMs).coerceIn(0, e - MIN_SPAN_MS)
                                                    val b = cells[curKey]
                                                    if (b != null) {
                                                        cells.remove(curKey)
                                                        val nk = curKey.first to ns
                                                        cells[nk] = b
                                                        curKey = nk
                                                    }
                                                },
                                            )
                                        },
                                    contentAlignment = Alignment.Center,
                                ) {
                                    Box(
                                        modifier = Modifier
                                            .width(2.dp)
                                            .height(14.dp)
                                            .clip(RoundedCornerShape(1.dp))
                                            .background(blockInk),
                                    )
                                }
                                Box(
                                    modifier = Modifier
                                        .align(Alignment.CenterEnd)
                                        .width(HANDLE_WIDTH.dp)
                                        .fillMaxHeight()
                                        .background(blockInk.copy(alpha = 0.2f))
                                        .pointerInput(data.id, dpPerMs) {
                                            var acc = 0f
                                            var s = 0
                                            var e = 0
                                            var curKey = 0 to 0
                                            detectHorizontalDragGestures(
                                                onDragStart = {
                                                    val cur = cells.entries.firstOrNull { it.value.id == data.id }
                                                    if (cur != null) {
                                                        curKey = cur.key
                                                        s = cur.key.second
                                                        e = cur.value.endMs
                                                        acc = 0f
                                                    }
                                                },
                                                onHorizontalDrag = { change, dragAmount ->
                                                    change.consume()
                                                    acc += dragAmount
                                                    val deltaMs = (acc / (dpPerMs * density)).roundToInt()
                                                    val ne = (e + deltaMs).coerceIn(s + MIN_SPAN_MS, lengthMs)
                                                    val b = cells[curKey]
                                                    if (b != null) {
                                                        cells[curKey] = b.copy(endMs = ne)
                                                    }
                                                },
                                            )
                                        },
                                    contentAlignment = Alignment.Center,
                                ) {
                                    Box(
                                        modifier = Modifier
                                            .width(2.dp)
                                            .height(14.dp)
                                            .clip(RoundedCornerShape(1.dp))
                                            .background(blockInk),
                                    )
                                }
                            }
                        }
                    }
            }
            if (hasLabels) {
                Box(
                    modifier = Modifier
                        .offset { IntOffset(across.value, 0) }
                        .width(LANE_LABEL_WIDTH.dp)
                        .height(RULER_HEIGHT.dp)
                        .background(startpointBg),
                )
                for (row in 0 until rows) {
                    val laneY = (RULER_HEIGHT + row * LANE_HEIGHT).dp
                    Box(
                        modifier = Modifier
                            .offset(y = laneY)
                            .offset { IntOffset(across.value, 0) }
                            .width(LANE_LABEL_WIDTH.dp)
                            .height(LANE_HEIGHT.dp)
                            .background(startpointBg),
                    ) {
                        Box(
                            modifier = Modifier.fillMaxSize().padding(horizontal = 8.dp),
                            contentAlignment = Alignment.CenterStart,
                        ) {
                            Text(
                                text = (cells[row to 0]?.label).orEmpty(),
                                style = MaterialTheme.typography.titleSmall,
                                color = MaterialTheme.colorScheme.onSurface,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                    }
                }
            }
        }
    }
}
