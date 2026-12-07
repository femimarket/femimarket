package market.femi.ui

import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.LocalIndication
import androidx.compose.foundation.MarqueeSpacing
import androidx.compose.foundation.basicMarquee
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectDragGesturesAfterLongPress
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.rememberTransformableState
import androidx.compose.foundation.gestures.transformable
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.input.pointer.PointerEventType
import androidx.compose.ui.input.pointer.isSecondaryPressed
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInWindow
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.unit.dp

@OptIn(ExperimentalFoundationApi::class)
@Composable
fun UiScope.clickModifier(block: UiBlock, clicks: Boolean): Modifier {
    val click = if (clicks) block.blocks("on_click").singleOrNull() else null
    val long = if (clicks) block.blocks("on_long_press").singleOrNull() else null
    val placed = remember { arrayOfNulls<LayoutCoordinates>(1) }
    val window = LocalWindowInfo.current.containerSize
    return Modifier.then(
        when {
            long != null ->
                Modifier.combinedClickable(
                        onClick = { if (click != null) run.fire(click, locals) },
                        onLongClick = { run.fire(long, locals) },
                    )
                    .pointerInput(block.line) {
                        awaitPointerEventScope {
                            while (true) {
                                val event = awaitPointerEvent()
                                if (
                                    event.type == PointerEventType.Press &&
                                        event.buttons.isSecondaryPressed
                                )
                                    run.fire(long, locals)
                            }
                        }
                    }
            click != null ->
                Modifier.onGloballyPositioned { placed[0] = it }
                    .clickable(
                        interactionSource = null,
                        indication = if (block.attr("indication") == UiNull) null else LocalIndication.current,
                    ) {
                        val coordinates = placed[0]
                        if (coordinates != null) {
                            val position = coordinates.positionInWindow()
                            run.state.nav.tap =
                                Rect(
                                    position.x / window.width,
                                    position.y / window.height,
                                    (position.x + coordinates.size.width) / window.width,
                                    (position.y + coordinates.size.height) / window.height,
                                )
                        }
                        run.fire(click, locals)
                    }
            else -> Modifier
        },
    )
}

// on_tap: a tap anywhere on the block, with where it landed, tap_x and tap_y in dp from the block's top left, as
// Compose's detectTapGestures gives the tap's offset.
@Composable
fun UiScope.tapModifier(block: UiBlock, clicks: Boolean): Modifier {
    val tap = if (clicks) block.blocks("on_tap").singleOrNull() else null
    val current = rememberUpdatedState(locals)
    return Modifier.then(
        if (tap == null) Modifier
        else
            Modifier.pointerInput(block.line) {
                detectTapGestures { offset ->
                    run.fire(tap, current.value + ("tap_x" to (offset.x / density).toDouble()) + ("tap_y" to (offset.y / density).toDouble()))
                }
            },
    )
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
fun UiScope.dragModifier(block: UiBlock, clicks: Boolean): Modifier {
    val drag = if (clicks) block.blocks("on_drag").singleOrNull() else null
    val dragStart = if (clicks) block.blocks("on_drag_start").singleOrNull() else null
    val dragEnd = if (clicks) block.blocks("on_drag_end").singleOrNull() else null
    val axis = word(block, "drag")
    val current = rememberUpdatedState(locals)
    return Modifier.then(
        if (drag == null && dragStart == null && dragEnd == null) Modifier
        else
            Modifier.pointerInput(block.line, axis) {
                if (axis == "horizontal") {
                    detectHorizontalDragGestures(
                        onDragStart = {
                            if (dragStart != null) run.fire(dragStart, current.value)
                        },
                        onDragEnd = {
                            if (dragEnd != null) run.fire(dragEnd, current.value)
                        },
                        onHorizontalDrag = { change, amount ->
                            change.consume()
                            if (drag != null)
                                run.fire(
                                    drag,
                                    current.value +
                                        ("delta_x" to (amount / density).toDouble()) +
                                        ("delta_y" to 0.0),
                                )
                        },
                    )
                } else if (axis == "hold") {
                    detectDragGesturesAfterLongPress(
                        onDragStart = {
                            if (dragStart != null) run.fire(dragStart, current.value)
                        },
                        onDragEnd = {
                            if (dragEnd != null) run.fire(dragEnd, current.value)
                        },
                        onDrag = { change, amount ->
                            change.consume()
                            if (drag != null)
                                run.fire(
                                    drag,
                                    current.value +
                                        ("delta_x" to (amount.x / density).toDouble()) +
                                        ("delta_y" to (amount.y / density).toDouble()),
                                )
                        },
                    )
                } else {
                    detectDragGestures(
                        onDragStart = {
                            if (dragStart != null) run.fire(dragStart, current.value)
                        },
                        onDragEnd = {
                            if (dragEnd != null) run.fire(dragEnd, current.value)
                        },
                        onDrag = { change, amount ->
                            change.consume()
                            if (drag != null)
                                run.fire(
                                    drag,
                                    current.value +
                                        ("delta_x" to (amount.x / density).toDouble()) +
                                        ("delta_y" to (amount.y / density).toDouble()),
                                )
                        },
                    )
                }
            },
    )
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
fun UiScope.zoomModifier(block: UiBlock, clicks: Boolean): Modifier {
    val zoom = if (clicks) block.blocks("on_zoom").singleOrNull() else null
    return Modifier.then(
        if (zoom == null) Modifier
        else
            Modifier.transformable(
                rememberTransformableState { _, zoomChange, _, _ ->
                    run.fire(zoom, locals + ("it" to zoomChange.toDouble()))
                },
                canPan = { false },
            ),
    )
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
fun UiScope.paddingModifier(block: UiBlock): Modifier {
    val sidePaddings = SIDE_PADDINGS.any { name -> amount(block, name) >= 0.0 }
    return Modifier.then(
            if (amount(block, "padding") >= 0.0) Modifier.padding(amount(block, "padding").dp)
            else Modifier,
        )
        .then(
            if (block.kind != "lazy_column" && sidePaddings)
                Modifier.padding(
                    start = maxOf(0.0, amount(block, "padding_start")).dp,
                    top = maxOf(0.0, amount(block, "padding_top")).dp,
                    end = maxOf(0.0, amount(block, "padding_end")).dp,
                    bottom = maxOf(0.0, amount(block, "padding_bottom")).dp,
                )
            else Modifier,
        )
        .then(
            if (
                amount(block, "padding_horizontal") >= 0.0 ||
                    amount(block, "padding_vertical") >= 0.0
            )
                Modifier.padding(
                    horizontal = maxOf(0.0, amount(block, "padding_horizontal")).dp,
                    vertical = maxOf(0.0, amount(block, "padding_vertical")).dp,
                )
            else Modifier,
        )
        .then(
            if (flag(block, "marquee"))
                Modifier.basicMarquee(iterations = Int.MAX_VALUE, spacing = MarqueeSpacing(0.dp))
            else Modifier,
        )
}
