package market.femi.ui

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.MutableTransitionState
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.rememberTransformableState
import androidx.compose.foundation.gestures.transformable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.input.clearText
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.automirrored.filled.Chat
import androidx.compose.material.icons.automirrored.filled.KeyboardArrowRight
import androidx.compose.material.icons.automirrored.filled.Reply
import androidx.compose.material.icons.automirrored.filled.Send
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.MusicNote
import androidx.compose.material.icons.filled.Swipe
import androidx.compose.material.icons.filled.VolunteerActivism
import androidx.compose.material.icons.filled.AddPhotoAlternate
import androidx.compose.material.icons.filled.ArrowDownward
import androidx.compose.material.icons.filled.ArrowDropDown
import androidx.compose.material.icons.filled.AutoAwesome
import androidx.compose.material.icons.filled.BookmarkAdd
import androidx.compose.material.icons.filled.Bookmarks
import androidx.compose.material.icons.filled.FilterList
import androidx.compose.material.icons.filled.Cake
import androidx.compose.material.icons.filled.CalendarMonth
import androidx.compose.material.icons.filled.Category
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Clear
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.DateRange
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.MoreVert
import androidx.compose.material.icons.filled.Description
import androidx.compose.material.icons.filled.Dns
import androidx.compose.material.icons.filled.Edit
import androidx.compose.material.icons.filled.Forum
import androidx.compose.material.icons.filled.Groups
import androidx.compose.material.icons.filled.LocationOn
import androidx.compose.material.icons.filled.MarkChatRead
import androidx.compose.material.icons.filled.Person
import androidx.compose.material.icons.filled.PhotoCamera
import androidx.compose.material.icons.filled.PhotoLibrary
import androidx.compose.material.icons.filled.PushPin
import androidx.compose.material.icons.filled.Scale
import androidx.compose.material.icons.filled.Schedule
import androidx.compose.material.icons.filled.Search
import androidx.compose.material.icons.filled.SearchOff
import androidx.compose.material.icons.filled.Timelapse
import androidx.compose.material.icons.filled.Wc
import androidx.compose.material.icons.filled.Work
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Badge
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DatePicker
import androidx.compose.material3.DatePickerDialog
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.ExposedDropdownMenuBox
import androidx.compose.material3.ExposedDropdownMenuDefaults
import androidx.compose.material3.ExtendedFloatingActionButton
import androidx.compose.material3.FilledIconButton
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FloatingActionButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.InputChip
import androidx.compose.material3.IconButtonDefaults
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.ListItem
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.LocalMinimumInteractiveComponentSize
import androidx.compose.material3.MaterialShapes
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.MenuAnchorType
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Checkbox
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SearchBar
import androidx.compose.material3.SearchBarDefaults
import androidx.compose.material3.SearchBarValue
import androidx.compose.material3.AppBarWithSearch
import androidx.compose.material3.ExpandedDockedSearchBar
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SegmentedListItem
import androidx.compose.material3.OutlinedCard
import androidx.compose.material3.Switch
import androidx.compose.material3.ExpandedFullScreenSearchBar
import androidx.compose.material.icons.filled.Summarize
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.PressInteraction
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.material3.SelectableDates
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderState
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SuggestionChip
import androidx.compose.material3.Surface
import androidx.compose.material3.SwipeToDismissBox
import androidx.compose.material3.SwipeToDismissBoxValue
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TextField
import androidx.compose.material3.TextFieldDefaults
import androidx.compose.material3.TimeInput
import androidx.compose.material3.TimePicker
import androidx.compose.material3.TimePickerDialog
import androidx.compose.material3.TimePickerDialogDefaults
import androidx.compose.material3.TimePickerDisplayMode
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.material3.VerticalSlider
import androidx.compose.material3.adaptive.ExperimentalMaterial3AdaptiveApi
import androidx.compose.material3.adaptive.layout.AnimatedPane
import androidx.compose.material3.adaptive.layout.ListDetailPaneScaffold
import androidx.compose.material3.adaptive.navigation.rememberListDetailPaneScaffoldNavigator
import androidx.compose.material3.rememberDatePickerState
import androidx.compose.material3.rememberSearchBarState
import androidx.compose.material3.rememberSwipeToDismissBoxState
import androidx.compose.material3.rememberTimePickerState
import androidx.compose.material3.toShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.withFrameNanos
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.pointer.PointerEventType
import androidx.compose.ui.input.pointer.isSecondaryPressed
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.window.core.layout.WindowSizeClass
import coil3.compose.AsyncImage
import com.materialkolor.rememberDynamicColorScheme
import market.femi.Router
import androidx.compose.foundation.MarqueeSpacing
import androidx.compose.foundation.basicMarquee
import androidx.compose.foundation.layout.safeContentPadding
import androidx.compose.material3.carousel.HorizontalUncontainedCarousel
import androidx.compose.material3.carousel.rememberCarouselState
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInParent
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.positionInWindow
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.sp
import io.github.kdroidfilter.composemediaplayer.VideoPlayerSurface
import io.github.kdroidfilter.composemediaplayer.rememberVideoPlayerState
import kotlin.math.roundToInt
import kotlinx.coroutines.launch

val SLOTS = setOf(
    "arg", "state", "load", "top_app_bar", "app_bar_with_search", "bottom_bar", "floating_action_button", "below", "actions", "leading", "trailing", "headline", "supporting", "overline",
    "content", "confirm", "dismiss", "background", "list", "detail", "else", "segmented_button", "label",
)

@Composable
fun UiDraw(scope: UiScope, nodes: List<UiNode>) = UiDrawChildren(scope, nodes) { _, _ -> Modifier }

@Composable
fun UiDrawChildren(scope: UiScope, nodes: List<UiNode>, place: (UiScope, UiBlock) -> Modifier) {
    for (node in nodes) if (node is UiBlock) when (node.kind) {
        "if" -> if (truth(scope.eval(node.required("when")))) UiDrawChildren(scope, node.body.filterNot { it is UiBlock && it.kind == "else" }, place) else for (otherwise in node.blocks("else")) UiDrawChildren(scope, otherwise.body, place)
        "for" -> {
            val over = scope.eval(node.required("over"))
            val name = node.literal("as")
            for (position in 0 until scope.size(over)) UiDrawChildren(scope.with(name, scope.item(over, position)), node.body, place)
        }
        else -> UiDrawBlock(scope, node, place(scope, node))
    }
}

@OptIn(ExperimentalFoundationApi::class)
fun UiLazyListScope(receiver: LazyListScope, scope: UiScope, nodes: List<UiNode>) {
    for (node in nodes) if (node is UiBlock) when (node.kind) {
        "sticky_header" -> receiver.stickyHeader(key = if (node.attr("key") == null) "line:${node.line}" else text(scope.eval(node.required("key")))) { UiDraw(scope, node.body) }
        "if" -> if (truth(scope.eval(node.required("when")))) UiLazyListScope(receiver, scope, node.body.filterNot { it is UiBlock && it.kind == "else" }) else for (otherwise in node.blocks("else")) UiLazyListScope(receiver, scope, otherwise.body)
        "for" -> {
            val over = scope.eval(node.required("over"))
            val name = node.literal("as")
            for (position in 0 until scope.size(over)) UiLazyListScope(receiver, scope.with(name, scope.item(over, position)), node.body)
        }
        else -> if (!SLOTS.contains(node.kind) && !node.kind.startsWith("on_")) {
            val keyExpr = node.attr("key")
            val key: Any = if (keyExpr == null) "line:${node.line}" else text(scope.eval(keyExpr))
            val animated = node.attr("animate_item") != null && truth(scope.eval(node.required("animate_item")))
            receiver.item(key = key) { UiDrawBlock(scope, node, if (animated) Modifier.animateItem() else Modifier) }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class, ExperimentalMaterial3AdaptiveApi::class, ExperimentalLayoutApi::class, ExperimentalFoundationApi::class)
@Composable
fun UiDrawBlock(scope: UiScope, block: UiBlock, parent: Modifier = Modifier) {
    val flag = { name: String -> block.attr(name) != null && truth(scope.eval(block.required(name))) }
    val word = { name: String -> if (block.attr(name) == null) "" else text(scope.eval(block.required(name))) }
    val amount = { name: String -> if (block.attr(name) == null) -1.0 else number(scope.eval(block.required(name))) }
    val fire = { kind: String -> val found = block.blocks(kind).singleOrNull(); if (found != null) scope.run.fire(found, scope.locals) }
    val fireWith = { kind: String, it: Any? -> val found = block.blocks(kind).singleOrNull(); if (found != null) scope.run.fire(found, scope.locals + ("it" to it)) }
    val slot = { name: String -> block.blocks(name).flatMap { it.body } }
    if (SLOTS.contains(block.kind) || block.kind.startsWith("on_")) return
    when (block.kind) {
        "effect" -> UiEffect(scope, block)
        "screen" -> UiDraw(scope, block.body)
        "scaffold" -> Scaffold(
            modifier = scope.modifier(block, parent),
            topBar = {
                for (bar in block.blocks("top_app_bar")) UiTopBar(scope, bar)
                for (bar in block.blocks("app_bar_with_search")) UiAppBarWithSearch(scope, bar)
            },
            bottomBar = { for (bar in block.blocks("bottom_bar")) UiDraw(scope, bar.body) },
            floatingActionButton = { for (fab in block.blocks("floating_action_button")) UiDraw(scope, fab.body) },
            snackbarHost = { SnackbarHost(scope.run.snackbar) },
            containerColor = scope.colorAttr(block, "color", MaterialTheme.colorScheme.background),
        ) { padding ->
            Box(modifier = Modifier.padding(padding).consumeWindowInsets(padding)) {
                UiDrawChildren(scope, block.body) { s, b -> s.boxPlace(b, this) }
            }
        }
        "column" -> Column(
            modifier = scope.modifier(block, parent, clicks = true),
            verticalArrangement = scope.columnArrangement(block),
            horizontalAlignment = when (word("align")) {
                "center" -> Alignment.CenterHorizontally
                "end" -> Alignment.End
                else -> Alignment.Start
            },
        ) { UiDrawChildren(scope, block.body) { s, b -> s.columnPlace(b, this) } }
        "row" -> Row(
            modifier = scope.modifier(block, parent, clicks = true),
            horizontalArrangement = scope.rowArrangement(block),
            verticalAlignment = when (word("align")) {
                "center" -> Alignment.CenterVertically
                "bottom" -> Alignment.Bottom
                else -> Alignment.Top
            },
        ) { UiDrawChildren(scope, block.body) { s, b -> s.rowPlace(b, this) } }
        "flow_row" -> FlowRow(
            modifier = scope.modifier(block, parent, clicks = true),
            horizontalArrangement = if (amount("spaced_by") >= 0.0) Arrangement.spacedBy(amount("spaced_by").dp) else Arrangement.Start,
            verticalArrangement = if (amount("vertical_spaced_by") >= 0.0) Arrangement.spacedBy(amount("vertical_spaced_by").dp) else Arrangement.Top,
            itemVerticalAlignment = if (word("item_align") == "bottom") Alignment.Bottom else Alignment.Top,
            maxItemsInEachRow = if (amount("max_items") >= 0.0) amount("max_items").toInt() else Int.MAX_VALUE,
        ) { UiDrawChildren(scope, block.body) { s, b -> s.rowPlace(b, this) } }
        "box" -> Box(
            modifier = scope.modifier(block, parent, clicks = true),
            contentAlignment = alignmentOf(word("content_align")),
        ) { UiDrawChildren(scope, block.body) { s, b -> s.boxPlace(b, this) } }
        "surface" -> Surface(
            modifier = scope.modifier(block, parent, clicks = true),
            shape = if (word("shape") == "") RoundedCornerShape(0.dp) else scope.shapeOf(word("shape")),
            color = scope.colorAttr(block, "color", MaterialTheme.colorScheme.surface),
            contentColor = if (block.attr("content_color") == null) MaterialTheme.colorScheme.onSurface else scope.colorOf(word("content_color")),
            tonalElevation = if (amount("tonal") >= 0.0) amount("tonal").dp else 0.dp,
            shadowElevation = if (amount("shadow") >= 0.0) amount("shadow").dp else 0.dp,
        ) { UiDraw(scope, block.body) }
        "spacer" -> Spacer(modifier = scope.modifier(block, parent))
        "divider" -> HorizontalDivider(modifier = scope.modifier(block, parent))
        "text" -> Text(
            text = text(scope.eval(block.required("value"))),
            style = scope.style(block),
            color = scope.colorAttr(block, "color", Color.Unspecified),
            maxLines = if (amount("max_lines") >= 0.0) amount("max_lines").toInt() else Int.MAX_VALUE,
            overflow = if (amount("max_lines") >= 0.0) TextOverflow.Ellipsis else TextOverflow.Clip,
            modifier = scope.modifier(block, parent, clicks = true),
        )
        "text_field" -> UiTextField(scope, block, scope.modifier(block, parent))
        "button" -> Button(
            onClick = { fire("on_click") },
            enabled = block.attr("enabled") == null || flag("enabled"),
            modifier = scope.modifier(block, parent),
        ) {
            if (flag("spinner")) {
                CircularProgressIndicator(modifier = Modifier.size(20.dp), strokeWidth = 2.dp)
            } else {
                if (word("icon") != "") Icon(iconOf(word("icon")), contentDescription = null)
                Text(text(scope.eval(block.required("label"))))
            }
        }
        "text_button" -> TextButton(
            onClick = { fire("on_click") },
            enabled = block.attr("enabled") == null || flag("enabled"),
            modifier = scope.modifier(block, parent),
        ) {
            if (flag("spinner")) {
                CircularProgressIndicator(modifier = Modifier.size(20.dp), strokeWidth = 2.dp)
            } else {
                if (word("icon") != "") Icon(iconOf(word("icon")), contentDescription = null)
                Text(text(scope.eval(block.required("label"))), style = if (word("style") == "") LocalTextStyleOf(scope, block) else scope.style(block))
            }
        }
        "outlined_button" -> OutlinedButton(
            onClick = { fire("on_click") },
            enabled = block.attr("enabled") == null || flag("enabled"),
            modifier = scope.modifier(block, parent),
        ) {
            if (word("icon") != "") Icon(iconOf(word("icon")), contentDescription = null)
            Text(text(scope.eval(block.required("label"))))
        }
        "icon" -> Icon(
            iconOf(word("name")),
            contentDescription = if (block.attr("description") == null) null else word("description"),
            modifier = scope.modifier(block, parent),
            tint = scope.colorAttr(block, "tint", LocalContentColor.current),
        )
        "icon_button" -> if (flag("filled")) {
            FilledIconButton(
                onClick = { fire("on_click") },
                enabled = block.attr("enabled") == null || flag("enabled"),
                modifier = scope.modifier(block, parent),
                shapes = IconButtonDefaults.shapes(),
            ) { Icon(iconOf(word("icon")), contentDescription = if (block.attr("description") == null) null else word("description")) }
        } else {
            IconButton(
                onClick = { fire("on_click") },
                enabled = block.attr("enabled") == null || flag("enabled"),
                modifier = scope.modifier(block, parent),
            ) { Icon(iconOf(word("icon")), contentDescription = if (block.attr("description") == null) null else word("description")) }
        }
        "time_picker" -> {
            val initial = number(scope.eval(block.required("value"))).toInt()
            val picker = rememberTimePickerState(initialHour = initial / 60, initialMinute = initial % 60, is24Hour = true)
            LaunchedEffect(picker.hour, picker.minute) { fireWith("on_change", (picker.hour * 60 + picker.minute).toDouble()) }
            if (flag("input")) TimeInput(state = picker, modifier = scope.modifier(block, parent)) else TimePicker(state = picker, modifier = scope.modifier(block, parent))
        }
        "time_mode_toggle" -> TimePickerDialogDefaults.DisplayModeToggle(
            displayMode = if (flag("input")) TimePickerDisplayMode.Input else TimePickerDisplayMode.Picker,
            onDisplayModeChange = { fireWith("on_change", !flag("input")) },
            modifier = scope.modifier(block, parent),
        )
        "time_picker_dialog" -> if (flag("visible")) {
            TimePickerDialog(
                onDismissRequest = { fire("on_dismiss") },
                confirmButton = { TextButton(onClick = { fire("on_confirm") }) { Text(if (word("confirm_label") == "") "Done" else word("confirm_label")) } },
                title = { Text(word("title")) },
            ) { UiDraw(scope, block.body) }
        }
        "date_picker" -> {
            val value = block.attr("value")
            val selected = if (value == null) null else scope.eval(value)
            val min = amount("min")
            val max = amount("max")
            val picker = rememberDatePickerState(
                initialSelectedDateMillis = if (selected == null) null else number(selected).toLong(),
                initialDisplayedMonthMillis = if (amount("display") >= 0.0) amount("display").toLong() else if (selected == null) null else number(selected).toLong(),
                selectableDates = object : SelectableDates {
                    override fun isSelectableDate(utcTimeMillis: Long): Boolean = (min < 0.0 || utcTimeMillis >= min.toLong()) && (max < 0.0 || utcTimeMillis <= max.toLong())
                },
            )
            LaunchedEffect(picker.selectedDateMillis) {
                val millis = picker.selectedDateMillis
                fireWith("on_change", if (millis == null) null else millis.toDouble())
            }
            if (flag("plain")) {
                DatePicker(state = picker, modifier = scope.modifier(block, parent), title = null, headline = null, showModeToggle = false)
            } else {
                DatePicker(state = picker, modifier = scope.modifier(block, parent))
            }
        }
        "date_picker_dialog" -> if (flag("visible")) {
            val value = block.attr("value")
            val selected = if (value == null) null else scope.eval(value)
            val picker = rememberDatePickerState(initialSelectedDateMillis = if (selected == null) null else number(selected).toLong())
            DatePickerDialog(
                onDismissRequest = { fire("on_dismiss") },
                confirmButton = {
                    TextButton(
                        enabled = picker.selectedDateMillis != null,
                        onClick = {
                            val millis = picker.selectedDateMillis
                            if (millis != null) fireWith("on_confirm", millis.toDouble())
                        },
                    ) { Text("OK") }
                },
                dismissButton = { TextButton(onClick = { fire("on_dismiss") }) { Text("Cancel") } },
            ) {
                DatePicker(
                    state = picker,
                    title = { Text(text = word("title"), modifier = Modifier.padding(start = 24.dp, end = 12.dp, top = 16.dp)) },
                )
            }
        }
        "segmented_row" -> {
            val buttons = block.blocks("segmented_button")
            SingleChoiceSegmentedButtonRow(modifier = scope.modifier(block, parent)) {
                for ((position, button) in buttons.withIndex()) {
                    val click = button.blocks("on_click").singleOrNull()
                    SegmentedButton(
                        selected = truth(scope.eval(button.required("selected"))),
                        onClick = { if (click != null) scope.run.fire(click, scope.locals) },
                        shape = SegmentedButtonDefaults.itemShape(index = position, count = buttons.size),
                        enabled = button.attr("enabled") == null || truth(scope.eval(button.required("enabled"))),
                        label = { Text(text(scope.eval(button.required("label")))) },
                    )
                }
            }
        }
        "dropdown" -> {
            val expanded = flag("expanded")
            ExposedDropdownMenuBox(expanded = expanded, onExpandedChange = { opened -> fireWith("on_expand", opened) }) {
                OutlinedTextField(
                    value = text(scope.eval(block.required("value"))),
                    onValueChange = {},
                    readOnly = true,
                    label = if (block.attr("label") == null) null else { { Text(word("label")) } },
                    placeholder = if (block.attr("placeholder") == null) null else { { Text(word("placeholder")) } },
                    supportingText = if (block.attr("supporting") == null) null else { { Text(word("supporting")) } },
                    leadingIcon = if (block.attr("icon") == null) null else { { Icon(iconOf(word("icon")), contentDescription = null) } },
                    singleLine = flag("single_line"),
                    modifier = Modifier.menuAnchor(MenuAnchorType.PrimaryNotEditable).then(scope.modifier(block, parent)),
                    trailingIcon = { ExposedDropdownMenuDefaults.TrailingIcon(expanded = expanded) },
                )
                ExposedDropdownMenu(expanded = expanded, onDismissRequest = { fireWith("on_expand", false) }) {
                    UiDraw(scope, block.body)
                }
            }
        }
        "menu" -> DropdownMenu(expanded = flag("expanded"), onDismissRequest = { fire("on_dismiss") }, modifier = scope.modifier(block, parent)) {
            UiDraw(scope, block.body)
        }
        "item" -> DropdownMenuItem(
            text = { Text(text(scope.eval(block.required("label")))) },
            onClick = { fire("on_click") },
            leadingIcon = if (block.attr("icon") == null) null else { { Icon(iconOf(word("icon")), contentDescription = null) } },
            modifier = scope.modifier(block, parent),
        )
        "list_item" -> ListItem(
            headlineContent = { UiSlot(scope, block, "headline") },
            modifier = scope.modifier(block, parent, clicks = true),
            overlineContent = if (block.attr("overline") == null && block.blocks("overline").isEmpty()) null else { { UiSlot(scope, block, "overline") } },
            supportingContent = if (block.attr("supporting") == null && block.blocks("supporting").isEmpty()) null else { { UiSlot(scope, block, "supporting") } },
            leadingContent = if (block.blocks("leading").isEmpty()) null else { { UiDraw(scope, slot("leading")) } },
            trailingContent = if (block.attr("trailing") == null && block.blocks("trailing").isEmpty()) null else { { UiSlot(scope, block, "trailing") } },
            colors = ListItemDefaults.colors(containerColor = scope.colorAttr(block, "color", ListItemDefaults.containerColor)),
            tonalElevation = if (amount("tonal") >= 0.0) amount("tonal").dp else ListItemDefaults.Elevation,
        )
        "segmented_list_item" -> {
            val shapes = ListItemDefaults.segmentedShapes(index = amount("index").toInt(), count = amount("count").toInt())
            val colors = if (block.attr("color") == null) ListItemDefaults.segmentedColors() else ListItemDefaults.segmentedColors(containerColor = scope.colorOf(word("color")))
            val overline: (@Composable () -> Unit)? = if (block.attr("overline") == null && block.blocks("overline").isEmpty()) null else { { UiSlot(scope, block, "overline") } }
            val supporting: (@Composable () -> Unit)? = if (block.attr("supporting") == null && block.blocks("supporting").isEmpty()) null else { { UiSlot(scope, block, "supporting") } }
            val leading: (@Composable () -> Unit)? = if (block.blocks("leading").isEmpty()) null else { { UiDraw(scope, slot("leading")) } }
            val trailing: (@Composable () -> Unit)? = if (block.attr("trailing") == null && block.blocks("trailing").isEmpty()) null else { { UiSlot(scope, block, "trailing") } }
            if (block.attr("checked") != null) {
                SegmentedListItem(
                    checked = flag("checked"),
                    onCheckedChange = { fireWith("on_change", it) },
                    shapes = shapes,
                    colors = colors,
                    enabled = block.attr("enabled") == null || flag("enabled"),
                    modifier = scope.modifier(block, parent),
                    overlineContent = overline,
                    supportingContent = supporting,
                    leadingContent = leading,
                    trailingContent = trailing,
                ) { UiSlot(scope, block, "headline") }
            } else {
                SegmentedListItem(
                    onClick = { fire("on_click") },
                    shapes = shapes,
                    colors = colors,
                    enabled = block.attr("enabled") == null || flag("enabled"),
                    modifier = scope.modifier(block, parent),
                    overlineContent = overline,
                    supportingContent = supporting,
                    leadingContent = leading,
                    trailingContent = trailing,
                ) { UiSlot(scope, block, "headline") }
            }
        }
        "switch" -> Switch(checked = flag("checked"), onCheckedChange = if (block.blocks("on_change").isEmpty()) null else { { fireWith("on_change", it) } }, modifier = scope.modifier(block, parent))
        "expanded_search" -> {
            val searchBarState = rememberSearchBarState()
            val textFieldState = rememberTextFieldState()
            val coroutine = rememberCoroutineScope()
            val into = block.literal("into")
            val expanded = block.literal("expanded")
            val typed = textFieldState.text.toString()
            val open = truth(scope.run.values[expanded])
            LaunchedEffect(typed) { if (scope.run.values[into] != typed.trim()) scope.run.values[into] = typed.trim() }
            LaunchedEffect(open) { if (open) searchBarState.animateToExpanded() else searchBarState.animateToCollapsed() }
            LaunchedEffect(searchBarState.currentValue) { if (searchBarState.currentValue == SearchBarValue.Collapsed && truth(scope.run.values[expanded])) scope.run.values[expanded] = false }
            ExpandedFullScreenSearchBar(
                state = searchBarState,
                inputField = {
                    SearchBarDefaults.InputField(
                        textFieldState = textFieldState,
                        searchBarState = searchBarState,
                        onSearch = {},
                        placeholder = { Text(word("placeholder")) },
                        leadingIcon = { IconButton(onClick = { coroutine.launch { searchBarState.animateToCollapsed() } }) { Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Close search") } },
                        trailingIcon = {
                            if (typed.isNotEmpty()) {
                                IconButton(onClick = { textFieldState.clearText() }) { Icon(Icons.Filled.Clear, contentDescription = "Clear search") }
                            }
                        },
                    )
                },
            ) { UiDraw(scope, block.blocks("results").flatMap { it.body }) }
        }
        "filter_chip" -> FilterChip(
            selected = flag("selected"),
            onClick = { fire("on_click") },
            label = { if (block.attr("label") != null) Text(text(scope.eval(block.required("label")))) else Row { UiDraw(scope, block.blocks("label").flatMap { it.body }) } },
            trailingIcon = if (block.attr("icon") == null) null else { { Icon(iconOf(word("icon")), contentDescription = null) } },
            modifier = scope.modifier(block, parent),
        )
        "input_chip" -> InputChip(
            selected = block.attr("selected") == null || flag("selected"),
            onClick = { fire("on_click") },
            label = { Text(text(scope.eval(block.required("label"))), maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = if (amount("label_width_max") >= 0.0) Modifier.widthIn(max = amount("label_width_max").dp) else Modifier) },
            trailingIcon = if (block.attr("icon") == null) null else { { Icon(iconOf(word("icon")), contentDescription = if (block.attr("description") == null) null else word("description")) } },
            modifier = scope.modifier(block, parent),
        )
        "suggestion_chip" -> CompositionLocalProvider(LocalMinimumInteractiveComponentSize provides Dp.Unspecified) {
            SuggestionChip(
                onClick = { fire("on_click") },
                label = { Text(text = text(scope.eval(block.required("label"))), maxLines = 1, overflow = TextOverflow.Ellipsis) },
                modifier = scope.modifier(block, parent),
            )
        }
        "badge" -> Badge(
            modifier = scope.modifier(block, parent),
            containerColor = scope.colorAttr(block, "color", MaterialTheme.colorScheme.error),
            contentColor = scope.colorAttr(block, "content_color", MaterialTheme.colorScheme.onError),
        ) { Text(text = text(scope.eval(block.required("label"))), fontFamily = if (word("font") == "monospace") FontFamily.Monospace else null) }
        "radio_button" -> RadioButton(selected = flag("selected"), onClick = null, modifier = scope.modifier(block, parent))
        "checkbox" -> Checkbox(checked = flag("checked"), onCheckedChange = if (block.blocks("on_change").isEmpty()) null else { { fireWith("on_change", it) } }, modifier = scope.modifier(block, parent))
        "outlined_card" -> OutlinedCard(modifier = scope.modifier(block, parent)) { UiDrawChildren(scope, block.body) { s, b -> s.columnPlace(b, this) } }
        "assist_chip" -> AssistChip(
            onClick = { fire("on_click") },
            label = { Text(text(scope.eval(block.required("label")))) },
            leadingIcon = if (block.attr("icon") == null) null else { { Icon(iconOf(word("icon")), contentDescription = null) } },
            modifier = scope.modifier(block, parent),
        )
        "progress" -> if (block.attr("value") == null) {
            LinearProgressIndicator(
                modifier = scope.modifier(block, parent),
                color = scope.colorAttr(block, "color", MaterialTheme.colorScheme.primary),
                trackColor = scope.colorAttr(block, "track_color", MaterialTheme.colorScheme.secondaryContainer),
            )
        } else {
            val progress = number(scope.eval(block.required("value"))).toFloat()
            LinearProgressIndicator(progress = { progress }, modifier = scope.modifier(block, parent))
        }
        "spinner" -> CircularProgressIndicator(modifier = scope.modifier(block, parent), strokeWidth = if (amount("stroke") >= 0.0) amount("stroke").dp else 4.dp)
        "image" -> {
            val travel = amount("parallax")
            val shift = if (travel < 0.0) Modifier else {
                val scroll = scope.run.scroll(word("parallax_scroll"))
                val viewport = amount("parallax_viewport").toFloat()
                val frame = amount("parallax_frame").toFloat()
                val y = amount("parallax_y").toFloat()
                Modifier.offset {
                    val progress = ((scroll.value + viewport.dp.toPx() - y) / (viewport.dp.toPx() + frame.dp.toPx())).coerceIn(0f, 1f)
                    IntOffset(0, ((progress - 1f) * travel.toFloat().dp.toPx()).roundToInt())
                }
            }
            AsyncImage(
                model = word("url"),
                contentDescription = null,
                contentScale = if (word("content_scale") == "crop") ContentScale.Crop else ContentScale.Fit,
                modifier = scope.modifier(block, parent).then(shift),
            )
        }
        "fab" -> FloatingActionButton(onClick = { fire("on_click") }, modifier = scope.modifier(block, parent)) {
            Icon(iconOf(word("icon")), contentDescription = if (block.attr("description") == null) null else word("description"))
        }
        "extended_fab" -> {
            val label = text(scope.eval(block.required("label")))
            ExtendedFloatingActionButton(
                onClick = { fire("on_click") },
                icon = { Icon(iconOf(word("icon")), contentDescription = null) },
                text = { Text(label) },
                modifier = scope.modifier(block, parent).semantics { contentDescription = label },
            )
        }
        "dialog" -> if (flag("visible")) {
            Dialog(onDismissRequest = { fire("on_dismiss") }, properties = DialogProperties(usePlatformDefaultWidth = false)) {
                UiDraw(scope, block.body)
            }
        }
        "alert_dialog" -> if (flag("visible")) {
            AlertDialog(
                onDismissRequest = { fire("on_dismiss") },
                title = if (block.attr("title") == null) null else { { Text(word("title")) } },
                text = if (block.attr("text") == null && block.blocks("content").isEmpty()) null else { { UiSlot(scope, block, "text", "content") } },
                confirmButton = { UiDraw(scope, slot("confirm")) },
                dismissButton = if (block.blocks("dismiss").isEmpty()) null else { { UiDraw(scope, slot("dismiss")) } },
                modifier = scope.modifier(block, parent),
            )
        }
        "bottom_sheet" -> if (flag("visible")) {
            ModalBottomSheet(onDismissRequest = { fire("on_dismiss") }) { UiDraw(scope, block.body) }
        }
        "animated_visibility" -> {
            val visible = flag("visible")
            val enter = when (word("enter")) {
                "pop" -> fadeIn(tween(220)) + scaleIn(spring(dampingRatio = Spring.DampingRatioMediumBouncy), initialScale = 0.85f)
                "scale" -> scaleIn(spring(dampingRatio = Spring.DampingRatioMediumBouncy)) + fadeIn()
                "expand" -> expandVertically() + fadeIn()
                else -> fadeIn() + expandVertically()
            }
            val exit = when (word("enter")) {
                "scale" -> scaleOut() + fadeOut()
                "expand" -> shrinkVertically() + fadeOut()
                else -> fadeOut() + shrinkVertically()
            }
            if (block.attr("appear") == null) {
                AnimatedVisibility(visible = visible, enter = enter, exit = exit, modifier = scope.modifier(block, parent)) {
                    UiDraw(scope, block.body)
                }
            } else {
                val state = remember { MutableTransitionState(!flag("appear")) }.apply { targetState = visible }
                AnimatedVisibility(visibleState = state, enter = enter, exit = exit, modifier = scope.modifier(block, parent)) {
                    UiDraw(scope, block.body)
                }
            }
        }
        "lazy_column" -> {
            val named = block.attr("name")
            val listState = if (named == null) rememberLazyListState() else {
                val name = text(scope.eval(named))
                remember(name) { scope.run.lists.getOrPut(name) { LazyListState() } }
            }
            LazyColumn(
                state = listState,
                modifier = scope.modifier(block, parent),
                contentPadding = PaddingValues(
                    start = if (amount("padding_start") >= 0.0) amount("padding_start").dp else 0.dp,
                    end = if (amount("padding_end") >= 0.0) amount("padding_end").dp else 0.dp,
                    top = if (amount("padding_top") >= 0.0) amount("padding_top").dp else 0.dp,
                    bottom = if (amount("padding_bottom") >= 0.0) amount("padding_bottom").dp else 0.dp,
                ),
                verticalArrangement = if (word("spaced_by") == "segmented") Arrangement.spacedBy(ListItemDefaults.SegmentedGap) else if (amount("spaced_by") >= 0.0) Arrangement.spacedBy(amount("spaced_by").dp) else Arrangement.Top,
            ) { UiLazyListScope(this, scope, block.body) }
        }
        "list_detail" -> {
            val navigator = rememberListDetailPaneScaffoldNavigator<Long>()
            val wide = navigator.scaffoldDirective.maxHorizontalPartitions > 1
            val into = block.attr("into")
            if (into != null) {
                val key = text(scope.eval(into))
                SideEffect { if (scope.run.values[key] != wide) scope.run.values[key] = wide }
            }
            ListDetailPaneScaffold(
                directive = navigator.scaffoldDirective,
                value = navigator.scaffoldValue,
                modifier = scope.modifier(block, parent),
                listPane = { AnimatedPane { UiDraw(scope, slot("list")) } },
                detailPane = { AnimatedPane { UiDraw(scope, slot("detail")) } },
            )
        }
        "search_bar" -> {
            val searchBarState = rememberSearchBarState()
            val textFieldState = rememberTextFieldState()
            val into = block.literal("into")
            val typed = textFieldState.text.toString()
            LaunchedEffect(typed) { if (scope.run.values[into] != typed.trim()) scope.run.values[into] = typed.trim() }
            SearchBar(
                state = searchBarState,
                modifier = scope.modifier(block, parent),
                inputField = {
                    SearchBarDefaults.InputField(
                        modifier = Modifier.fillMaxWidth(),
                        textFieldState = textFieldState,
                        searchBarState = searchBarState,
                        onSearch = {},
                        placeholder = { Text(word("placeholder")) },
                        leadingIcon = { Icon(Icons.Filled.Search, contentDescription = null) },
                        trailingIcon = {
                            if (typed.isNotEmpty()) {
                                IconButton(onClick = { textFieldState.clearText() }) {
                                    Icon(Icons.Filled.Clear, contentDescription = "Clear search")
                                }
                            }
                        },
                        shape = MaterialTheme.shapes.extraLarge,
                    )
                },
            )
        }
        "swipe_row" -> {
            val swipe = rememberSwipeToDismissBoxState()
            val coroutine = rememberCoroutineScope()
            SwipeToDismissBox(
                state = swipe,
                modifier = scope.modifier(block, parent),
                onDismiss = { direction ->
                    if (direction == SwipeToDismissBoxValue.StartToEnd) fire("on_start_to_end") else fire("on_end_to_start")
                    coroutine.launch { swipe.reset() }
                },
                backgroundContent = { UiDraw(scope.with("start_to_end", swipe.dismissDirection == SwipeToDismissBoxValue.StartToEnd), slot("background")) },
            ) { UiDraw(scope, block.body) }
        }
        "constraints" -> BoxWithConstraints(modifier = scope.modifier(block, parent), contentAlignment = alignmentOf(word("content_align"))) {
            val width = maxWidth.value.toDouble()
            val height = maxHeight.value.toDouble()
            SideEffect {
                scope.run.boxes[block.line] = width to height
                if (block.attr("into") != null && scope.run.values[block.literal("into")] != width) scope.run.values[block.literal("into")] = width
                if (block.attr("into_height") != null && scope.run.values[block.literal("into_height")] != height) scope.run.values[block.literal("into_height")] = height
            }
            UiDrawChildren(scope.with("max_width", width).with("max_height", height), block.body) { s, b -> s.boxPlace(b, this) }
        }
        "measure" -> {
            val last = remember { arrayOfNulls<Any>(1) }
            Layout(content = { UiDrawChildren(scope, block.body) { _, _ -> Modifier } }) { measurables, _ ->
                val sizes = measurables.map { measurable ->
                    val placeable = measurable.measure(Constraints())
                    linkedMapOf<String, Any?>("width" to placeable.width / density.toDouble(), "height" to placeable.height / density.toDouble())
                }
                if (sizes != last[0]) {
                    last[0] = sizes
                    fireWith("on_measure", sizes)
                }
                layout(0, 0) {}
            }
        }
        "slider" -> {
            val description = word("description")
            Slider(
                value = number(scope.eval(block.required("value"))).toFloat(),
                onValueChange = { fireWith("on_change", it.toDouble()) },
                valueRange = number(scope.eval(block.required("min"))).toFloat()..number(scope.eval(block.required("max"))).toFloat(),
                steps = if (amount("steps") >= 0.0) amount("steps").toInt() else 0,
                enabled = block.attr("enabled") == null || flag("enabled"),
                modifier = if (description == "") scope.modifier(block, parent) else scope.modifier(block, parent).semantics { contentDescription = description },
            )
        }
        "vertical_slider" -> {
            val slider = remember { SliderState() }
            val value = number(scope.eval(block.required("value"))).toFloat()
            slider.onValueChange = { fireWith("on_change", it.toDouble()) }
            LaunchedEffect(value) { slider.value = value }
            VerticalSlider(state = slider, modifier = scope.modifier(block, parent))
        }
        "theme" -> {
            val own = scope.run.state.theme.seedColor
            val seed = if (own == null) scope.colorAttr(block, "seed", Color.Unspecified) else own
            val animated by animateColorAsState(seed, tween(600))
            MaterialTheme(colorScheme = rememberDynamicColorScheme(seedColor = animated, isDark = isSystemInDarkTheme())) { UiDraw(scope, block.body) }
        }
        "router" -> Router(scope.run.state)
        "audio_sync" -> LaunchedEffect(Unit) {
            while (true) {
                withFrameNanos {}
                scope.run.state.audio.sync()
            }
        }
        "video" -> {
            val player = rememberVideoPlayerState()
            val url = word("url")
            LaunchedEffect(url) {
                player.loop = flag("loop")
                player.volume = if (flag("muted")) 0f else 1f
                player.openUri(url)
            }
            VideoPlayerSurface(playerState = player, modifier = scope.modifier(block, parent), contentScale = if (word("content_scale") == "crop") ContentScale.Crop else ContentScale.Fit)
        }
        "carousel" -> {
            val items = block.body.filterIsInstance<UiBlock>()
            HorizontalUncontainedCarousel(
                state = rememberCarouselState { items.size },
                itemWidth = amount("item_width").dp,
                modifier = scope.modifier(block, parent),
                itemSpacing = if (amount("item_spacing") >= 0.0) amount("item_spacing").dp else 0.dp,
            ) { index ->
                val item = items[index]
                UiDrawBlock(scope, item, if (item.attr("mask_clip") == null) Modifier else Modifier.maskClip(scope.shapeOf(text(scope.eval(item.required("mask_clip"))))))
            }
        }
        "embed" -> {
            val b = block.attr("b")
            UiScreen(scope.run.state, word("screen"), scope.long(block, "a"), if (b == null) "" else text(scope.eval(b)))
        }
        else -> error("no part named ${block.kind} at line ${block.line}")
    }
}

@Composable
fun UiEffect(scope: UiScope, block: UiBlock) {
    val keysExpr = block.attr("keys")
    val keys = if (keysExpr == null) emptyList<Any?>() else scope.list(scope.eval(keysExpr))
    LaunchedEffect(keys) { scope.run.perform(block, scope.locals) }
}

@Composable
fun UiSlot(scope: UiScope, block: UiBlock, name: String, blockName: String = name) {
    val attr = block.attr(name)
    if (attr != null) Text(text(scope.eval(attr))) else UiDraw(scope, block.blocks(blockName).flatMap { it.body })
}

@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun UiTopBar(scope: UiScope, bar: UiBlock) {
    val subtitle = bar.attr("subtitle")
    val title = @Composable { Text(text(scope.eval(bar.required("title"))), maxLines = 1, overflow = TextOverflow.Ellipsis) }
    val navigation = @Composable {
        if (bar.attr("back") != null && truth(scope.eval(bar.required("back")))) {
            IconButton(onClick = { scope.run.state.nav.goBack() }) {
                Icon(if (bar.attr("back_icon") == null) Icons.AutoMirrored.Filled.ArrowBack else iconOf(text(scope.eval(bar.required("back_icon")))), contentDescription = if (bar.attr("back_description") == null) "Back" else text(scope.eval(bar.required("back_description"))))
            }
        }
    }
    val actions = bar.blocks("actions").flatMap { it.body }
    val colors = if (bar.attr("tone") != null && text(scope.eval(bar.required("tone"))) == "primary_container") {
        TopAppBarDefaults.topAppBarColors(
            containerColor = MaterialTheme.colorScheme.primaryContainer,
            titleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
            subtitleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
        )
    } else {
        TopAppBarDefaults.topAppBarColors()
    }
    Column {
        if (subtitle == null) {
            TopAppBar(title = title, navigationIcon = navigation, actions = { UiDrawChildren(scope, actions) { s, b -> s.rowPlace(b, this) } }, colors = colors)
        } else {
            TopAppBar(title = title, subtitle = { Text(text(scope.eval(subtitle))) }, navigationIcon = navigation, actions = { UiDrawChildren(scope, actions) { s, b -> s.rowPlace(b, this) } }, colors = colors)
        }
        for (below in bar.blocks("below")) UiDraw(scope, below.body)
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun UiAppBarWithSearch(scope: UiScope, bar: UiBlock) {
    val searchBarState = rememberSearchBarState()
    val textFieldState = rememberTextFieldState()
    val coroutine = rememberCoroutineScope()
    val into = bar.literal("into")
    val expanded = bar.literal("expanded")
    val typed = textFieldState.text.toString()
    val open = truth(scope.run.values[expanded])
    LaunchedEffect(typed) { if (scope.run.values[into] != typed.trim()) scope.run.values[into] = typed.trim() }
    LaunchedEffect(searchBarState.currentValue) { scope.run.values[expanded] = searchBarState.currentValue == SearchBarValue.Expanded }
    LaunchedEffect(open) { if (!open) searchBarState.animateToCollapsed() }
    val inputField = @Composable {
        SearchBarDefaults.InputField(
            textFieldState = textFieldState,
            searchBarState = searchBarState,
            onSearch = { coroutine.launch { searchBarState.animateToCollapsed() } },
            placeholder = { Text(text(scope.eval(bar.required("placeholder")))) },
            leadingIcon = {
                if (searchBarState.currentValue == SearchBarValue.Expanded) {
                    IconButton(onClick = { coroutine.launch { searchBarState.animateToCollapsed() } }) { Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Close search") }
                } else {
                    Icon(Icons.Filled.Search, contentDescription = null)
                }
            },
            trailingIcon = {
                if (typed.isNotEmpty()) {
                    IconButton(onClick = { textFieldState.clearText() }) { Icon(Icons.Filled.Clear, contentDescription = "Clear search") }
                }
            },
        )
    }
    AppBarWithSearch(state = searchBarState, inputField = inputField)
    ExpandedDockedSearchBar(state = searchBarState, inputField = inputField) { UiDraw(scope, bar.blocks("results").flatMap { it.body }) }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun UiTextField(scope: UiScope, block: UiBlock, modifier: Modifier) {
    val flag = { name: String -> block.attr(name) != null && truth(scope.eval(block.required(name))) }
    val word = { name: String -> if (block.attr(name) == null) "" else text(scope.eval(block.required(name))) }
    val amount = { name: String -> if (block.attr(name) == null) -1.0 else number(scope.eval(block.required(name))) }
    val change = block.blocks("on_change").singleOrNull()
    val onChange = { typed: String -> if (change != null) scope.run.fire(change, scope.locals + ("it" to typed)) }
    val submit = block.blocks("on_submit").singleOrNull()
    val keyboardType = if (word("keyboard") == "number") KeyboardType.Number else KeyboardType.Unspecified
    val keyboardOptions = if (submit == null) KeyboardOptions(keyboardType = keyboardType) else KeyboardOptions(keyboardType = keyboardType, imeAction = ImeAction.Done)
    val keyboardActions = if (submit == null) KeyboardActions.Default else KeyboardActions(onDone = { scope.run.fire(submit, scope.locals) })
    val value = text(scope.eval(block.required("value")))
    val pressed = remember { MutableInteractionSource() }
    val press = block.blocks("on_click").singleOrNull()
    LaunchedEffect(pressed, press) { pressed.interactions.collect { if (it is PressInteraction.Release && press != null) scope.run.fire(press, scope.locals) } }
    if (flag("filled")) {
        TextField(
            value = value,
            onValueChange = onChange,
            modifier = modifier,
            placeholder = if (block.attr("placeholder") == null) null else { { Text(word("placeholder")) } },
            leadingIcon = if (block.attr("icon") == null) null else { { Icon(iconOf(word("icon")), contentDescription = null) } },
            trailingIcon = if (block.blocks("trailing").isEmpty()) null else { { UiDraw(scope, block.blocks("trailing").flatMap { it.body }) } },
            keyboardOptions = keyboardOptions,
            keyboardActions = keyboardActions,
            singleLine = flag("single_line"),
            maxLines = if (amount("max_lines") >= 0.0) amount("max_lines").toInt() else Int.MAX_VALUE,
            shape = if (word("shape") == "") TextFieldDefaults.shape else scope.shapeOf(word("shape")),
            colors = if (flag("no_indicator")) {
                TextFieldDefaults.colors(focusedIndicatorColor = Color.Transparent, unfocusedIndicatorColor = Color.Transparent, disabledIndicatorColor = Color.Transparent)
            } else {
                TextFieldDefaults.colors()
            },
        )
    } else {
        OutlinedTextField(
            value = value,
            onValueChange = onChange,
            modifier = modifier,
            readOnly = flag("read_only"),
            isError = flag("error"),
            interactionSource = pressed,
            enabled = block.attr("enabled") == null || flag("enabled"),
            label = if (block.attr("label") == null) null else { { Text(word("label")) } },
            placeholder = if (block.attr("placeholder") == null) null else { { Text(word("placeholder")) } },
            supportingText = if (block.attr("supporting") == null || scope.eval(block.required("supporting")) == null) null else { { Text(word("supporting")) } },
            suffix = if (block.attr("suffix") == null) null else { { Text(word("suffix")) } },
            leadingIcon = if (block.attr("icon") == null) null else { { Icon(iconOf(word("icon")), contentDescription = null) } },
            trailingIcon = if (block.blocks("trailing").isEmpty()) null else { { UiDraw(scope, block.blocks("trailing").flatMap { it.body }) } },
            keyboardOptions = keyboardOptions,
            keyboardActions = keyboardActions,
            visualTransformation = if (flag("password")) PasswordVisualTransformation() else VisualTransformation.None,
            singleLine = flag("single_line"),
            maxLines = if (amount("max_lines") >= 0.0) amount("max_lines").toInt() else Int.MAX_VALUE,
        )
    }
}

@Composable
fun LocalTextStyleOf(scope: UiScope, block: UiBlock): TextStyle = androidx.compose.material3.LocalTextStyle.current

fun alignmentOf(name: String): Alignment = when (name) {
    "center" -> Alignment.Center
    "top_start" -> Alignment.TopStart
    "top_end" -> Alignment.TopEnd
    "bottom_start" -> Alignment.BottomStart
    "bottom_end" -> Alignment.BottomEnd
    "center_start" -> Alignment.CenterStart
    "center_end" -> Alignment.CenterEnd
    "top_center" -> Alignment.TopCenter
    "start" -> Alignment.TopStart
    "end" -> Alignment.TopEnd
    "" -> Alignment.TopStart
    else -> error("no alignment named $name")
}

fun UiScope.columnPlace(block: UiBlock, column: androidx.compose.foundation.layout.ColumnScope): Modifier {
    val weight = block.attr("weight")
    return with(column) { if (weight == null || number(eval(weight)) <= 0.0) Modifier else Modifier.weight(number(eval(weight)).toFloat()) }
}

fun UiScope.rowPlace(block: UiBlock, row: androidx.compose.foundation.layout.RowScope): Modifier {
    val weight = block.attr("weight")
    return with(row) { if (weight == null || number(eval(weight)) <= 0.0) Modifier else Modifier.weight(number(eval(weight)).toFloat()) }
}

fun UiScope.boxPlace(block: UiBlock, box: androidx.compose.foundation.layout.BoxScope): Modifier {
    val align = block.attr("align")
    val match = block.attr("match_parent_size")
    return with(box) {
        Modifier
            .then(if (align == null) Modifier else Modifier.align(alignmentOf(text(eval(align)))))
            .then(if (match != null && truth(eval(match))) Modifier.matchParentSize() else Modifier)
    }
}

fun UiScope.columnArrangement(block: UiBlock): Arrangement.Vertical {
    val spaced = block.attr("spaced_by")
    val arrangement = block.attr("arrangement")
    val word = if (arrangement == null) "" else text(eval(arrangement))
    return when {
        spaced != null && word == "center" -> Arrangement.spacedBy(number(eval(spaced)).dp, Alignment.CenterVertically)
        spaced != null -> Arrangement.spacedBy(number(eval(spaced)).dp)
        word == "center" -> Arrangement.Center
        word == "bottom" -> Arrangement.Bottom
        word == "space_between" -> Arrangement.SpaceBetween
        else -> Arrangement.Top
    }
}

fun UiScope.rowArrangement(block: UiBlock): Arrangement.Horizontal {
    val spaced = block.attr("spaced_by")
    val arrangement = block.attr("arrangement")
    val word = if (arrangement == null) "" else text(eval(arrangement))
    return when {
        spaced != null && word == "end" -> Arrangement.spacedBy(number(eval(spaced)).dp, Alignment.End)
        spaced != null -> Arrangement.spacedBy(number(eval(spaced)).dp)
        word == "space_between" -> Arrangement.SpaceBetween
        word == "center" -> Arrangement.Center
        word == "end" -> Arrangement.End
        else -> Arrangement.Start
    }
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
fun UiScope.modifier(block: UiBlock, parent: Modifier, clicks: Boolean = false): Modifier {
    val flag = { name: String -> block.attr(name) != null && truth(eval(block.required(name))) }
    val word = { name: String -> if (block.attr(name) == null) "" else text(eval(block.required(name))) }
    val amount = { name: String -> if (block.attr(name) == null) -1.0 else number(eval(block.required(name))) }
    val click = if (clicks) block.blocks("on_click").singleOrNull() else null
    val long = if (clicks) block.blocks("on_long_press").singleOrNull() else null
    val drag = if (clicks) block.blocks("on_drag").singleOrNull() else null
    val dragStart = if (clicks) block.blocks("on_drag_start").singleOrNull() else null
    val zoom = if (clicks) block.blocks("on_zoom").singleOrNull() else null
    val axis = word("drag")
    val placed = remember { arrayOfNulls<LayoutCoordinates>(1) }
    val window = LocalWindowInfo.current.containerSize
    val current = rememberUpdatedState(locals)
    val shimmer = if (flag("shimmer") || block.attr("pulse") != null) {
        val transition = rememberInfiniteTransition()
        val glow by transition.animateFloat(
            initialValue = if (flag("shimmer")) 0.4f else 0.3f,
            targetValue = 1f,
            animationSpec = infiniteRepeatable(tween(durationMillis = if (flag("shimmer")) 700 else 600, delayMillis = if (block.attr("pulse") == null) 0 else amount("pulse").toInt() * 200), RepeatMode.Reverse),
        )
        glow
    } else {
        1f
    }
    return parent
        .then(if (flag("safe_content_padding")) Modifier.safeContentPadding() else Modifier)
        .then(if (amount("margin") >= 0.0) Modifier.padding(amount("margin").dp) else Modifier)
        .then(if (amount("margin_top") >= 0.0 || amount("margin_bottom") >= 0.0 || amount("margin_start") >= 0.0 || amount("margin_end") >= 0.0) Modifier.padding(start = maxOf(0.0, amount("margin_start")).dp, top = maxOf(0.0, amount("margin_top")).dp, end = maxOf(0.0, amount("margin_end")).dp, bottom = maxOf(0.0, amount("margin_bottom")).dp) else Modifier)
        .then(if (amount("margin_horizontal") >= 0.0 || amount("margin_vertical") >= 0.0) Modifier.padding(horizontal = maxOf(0.0, amount("margin_horizontal")).dp, vertical = maxOf(0.0, amount("margin_vertical")).dp) else Modifier)
        .then(if (flag("fill_max_size")) Modifier.fillMaxSize() else Modifier)
        .then(if (flag("fill_max_height")) Modifier.fillMaxHeight() else Modifier)
        .then(if (word("scroll") == "vertical") Modifier.verticalScroll(if (block.attr("scroll_name") == null) rememberScrollState() else run.scroll(word("scroll_name"))) else Modifier)
        .then(if (word("scroll") == "horizontal") Modifier.horizontalScroll(rememberScrollState()) else Modifier)
        .then(if (word("scroll_x") != "") Modifier.horizontalScroll(run.scroll(word("scroll_x"))) else Modifier)
        .then(if (word("scroll_y") != "") Modifier.verticalScroll(run.scroll(word("scroll_y"))) else Modifier)
        .then(if (word("wrap_content_width") == "center") Modifier.wrapContentWidth(Alignment.CenterHorizontally) else Modifier)
        .then(if (word("wrap_content_height") == "center") Modifier.wrapContentHeight(Alignment.CenterVertically) else Modifier)
        .then(if (word("width_in_max") == "expanded") Modifier.widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp) else if (amount("width_in_max") >= 0.0) Modifier.widthIn(max = amount("width_in_max").dp) else Modifier)
        .then(if (flag("fill_max_width")) Modifier.fillMaxWidth() else if (amount("fill_width") >= 0.0) Modifier.fillMaxWidth(amount("fill_width").toFloat()) else Modifier)
        .then(if (amount("width") >= 0.0) Modifier.width(amount("width").dp) else Modifier)
        .then(if (amount("height") >= 0.0) Modifier.height(amount("height").dp) else Modifier)
        .then(if (amount("size") >= 0.0) Modifier.size(amount("size").dp) else Modifier)
        .then(if (flag("nav_bars_padding")) Modifier.navigationBarsPadding() else Modifier)
        .then(if (flag("ime_padding")) Modifier.imePadding() else Modifier)
        .then(if (block.attr("offset_x") == null && block.attr("offset_y") == null) Modifier else Modifier.offset(x = (if (block.attr("offset_x") == null) 0.0 else amount("offset_x")).dp, y = (if (block.attr("offset_y") == null) 0.0 else amount("offset_y")).dp))
        .then(if (amount("alpha") >= 0.0) Modifier.alpha(amount("alpha").toFloat()) else Modifier)
        .then(if (shimmer < 1f) Modifier.alpha(shimmer) else Modifier)
        .then(if (word("shape") != "") Modifier.clip(shapeOf(word("shape"))) else Modifier)
        .then(if (block.attr("into_y") == null) Modifier else Modifier.onGloballyPositioned { val y = it.positionInParent().y.toDouble(); if (run.values[block.literal("into_y")] != y) run.values[block.literal("into_y")] = y })
        .then(if (word("background") != "") Modifier.background(colorOf(word("background"))) else Modifier)
        .then(if (amount("border") >= 0.0) Modifier.border(amount("border").dp, colorOf(word("border_color")), if (word("shape") == "") RectangleShape else shapeOf(word("shape"))) else Modifier)
        .then(
            when {
                long != null -> Modifier
                    .combinedClickable(onClick = { if (click != null) run.fire(click, locals) }, onLongClick = { run.fire(long, locals) })
                    .pointerInput(block.line) {
                        awaitPointerEventScope {
                            while (true) {
                                val event = awaitPointerEvent()
                                if (event.type == PointerEventType.Press && event.buttons.isSecondaryPressed) run.fire(long, locals)
                            }
                        }
                    }
                click != null -> Modifier
                    .onGloballyPositioned { placed[0] = it }
                    .clickable {
                        val coordinates = placed[0]
                        if (coordinates != null) {
                            val position = coordinates.positionInWindow()
                            run.state.nav.tap = Rect(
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
        .then(
            if (drag == null && dragStart == null) Modifier else Modifier.pointerInput(block.line, axis) {
                if (axis == "horizontal") {
                    detectHorizontalDragGestures(
                        onDragStart = { if (dragStart != null) run.fire(dragStart, current.value) },
                        onHorizontalDrag = { change, amount ->
                            change.consume()
                            if (drag != null) run.fire(drag, current.value + ("delta_x" to (amount / density).toDouble()) + ("delta_y" to 0.0))
                        },
                    )
                } else {
                    detectDragGestures(
                        onDragStart = { if (dragStart != null) run.fire(dragStart, current.value) },
                        onDrag = { change, amount ->
                            change.consume()
                            if (drag != null) run.fire(drag, current.value + ("delta_x" to (amount.x / density).toDouble()) + ("delta_y" to (amount.y / density).toDouble()))
                        },
                    )
                }
            },
        )
        .then(if (zoom == null) Modifier else Modifier.transformable(rememberTransformableState { _, zoomChange, _, _ -> run.fire(zoom, locals + ("it" to zoomChange.toDouble())) }, canPan = { false }))
        .then(if (amount("padding") >= 0.0) Modifier.padding(amount("padding").dp) else Modifier)
        .then(if (block.kind != "lazy_column" && (amount("padding_top") >= 0.0 || amount("padding_bottom") >= 0.0 || amount("padding_start") >= 0.0 || amount("padding_end") >= 0.0)) Modifier.padding(start = maxOf(0.0, amount("padding_start")).dp, top = maxOf(0.0, amount("padding_top")).dp, end = maxOf(0.0, amount("padding_end")).dp, bottom = maxOf(0.0, amount("padding_bottom")).dp) else Modifier)
        .then(if (amount("padding_horizontal") >= 0.0 || amount("padding_vertical") >= 0.0) Modifier.padding(horizontal = maxOf(0.0, amount("padding_horizontal")).dp, vertical = maxOf(0.0, amount("padding_vertical")).dp) else Modifier)
        .then(if (flag("marquee")) Modifier.basicMarquee(iterations = Int.MAX_VALUE, spacing = MarqueeSpacing(0.dp)) else Modifier)
}

@Composable
fun UiScope.style(block: UiBlock): TextStyle {
    val style = block.attr("style")
    val base = if (style == null) androidx.compose.material3.LocalTextStyle.current else when (val name = text(eval(style))) {
        "display_large" -> MaterialTheme.typography.displayLarge
        "display_medium" -> MaterialTheme.typography.displayMedium
        "display_small" -> MaterialTheme.typography.displaySmall
        "headline_large" -> MaterialTheme.typography.headlineLarge
        "headline_medium" -> MaterialTheme.typography.headlineMedium
        "headline_small" -> MaterialTheme.typography.headlineSmall
        "title_large" -> MaterialTheme.typography.titleLarge
        "title_medium" -> MaterialTheme.typography.titleMedium
        "title_small" -> MaterialTheme.typography.titleSmall
        "body_large" -> MaterialTheme.typography.bodyLarge
        "body_medium" -> MaterialTheme.typography.bodyMedium
        "body_small" -> MaterialTheme.typography.bodySmall
        "label_large" -> MaterialTheme.typography.labelLarge
        "label_medium" -> MaterialTheme.typography.labelMedium
        "label_small" -> MaterialTheme.typography.labelSmall
        else -> error("no text style named $name at line ${block.line}")
    }
    val font = block.attr("font")
    val weight = block.attr("font_weight")
    val fontSize = block.attr("font_size")
    val lineHeight = block.attr("line_height")
    return base.copy(
        fontSize = if (fontSize == null) base.fontSize else number(eval(fontSize)).sp,
        lineHeight = if (lineHeight == null) base.lineHeight else number(eval(lineHeight)).sp,
        fontFamily = if (font != null && text(eval(font)) == "monospace") FontFamily.Monospace else base.fontFamily,
        fontWeight = if (weight == null) base.fontWeight else when (val name = text(eval(weight))) {
            "semibold" -> FontWeight.SemiBold
            "bold" -> FontWeight.Bold
            "medium" -> FontWeight.Medium
            "normal" -> FontWeight.Normal
            else -> error("no font weight named $name at line ${block.line}")
        },
    )
}

@Composable
fun UiScope.colorAttr(block: UiBlock, name: String, absent: Color): Color {
    val color = block.attr(name)
    return if (color == null) absent else colorOf(text(eval(color)))
}

@Composable
fun UiScope.colorOf(name: String): Color {
    val at = name.indexOf('@')
    if (at != -1) return colorOf(name.substring(0, at)).copy(alpha = name.substring(at + 1).toFloat())
    return when (name) {
        "primary" -> MaterialTheme.colorScheme.primary
        "on_primary" -> MaterialTheme.colorScheme.onPrimary
        "primary_container" -> MaterialTheme.colorScheme.primaryContainer
        "on_primary_container" -> MaterialTheme.colorScheme.onPrimaryContainer
        "secondary" -> MaterialTheme.colorScheme.secondary
        "secondary_container" -> MaterialTheme.colorScheme.secondaryContainer
        "on_secondary_container" -> MaterialTheme.colorScheme.onSecondaryContainer
        "tertiary" -> MaterialTheme.colorScheme.tertiary
        "on_tertiary" -> MaterialTheme.colorScheme.onTertiary
        "tertiary_container" -> MaterialTheme.colorScheme.tertiaryContainer
        "on_tertiary_container" -> MaterialTheme.colorScheme.onTertiaryContainer
        "surface" -> MaterialTheme.colorScheme.surface
        "on_surface" -> MaterialTheme.colorScheme.onSurface
        "surface_variant" -> MaterialTheme.colorScheme.surfaceVariant
        "on_surface_variant" -> MaterialTheme.colorScheme.onSurfaceVariant
        "surface_container" -> MaterialTheme.colorScheme.surfaceContainer
        "surface_container_low" -> MaterialTheme.colorScheme.surfaceContainerLow
        "surface_container_high" -> MaterialTheme.colorScheme.surfaceContainerHigh
        "surface_container_highest" -> MaterialTheme.colorScheme.surfaceContainerHighest
        "outline_variant" -> MaterialTheme.colorScheme.outlineVariant
        "error" -> MaterialTheme.colorScheme.error
        "on_error" -> MaterialTheme.colorScheme.onError
        "error_container" -> MaterialTheme.colorScheme.errorContainer
        "on_error_container" -> MaterialTheme.colorScheme.onErrorContainer
        "background" -> MaterialTheme.colorScheme.background
        "content" -> LocalContentColor.current
        "transparent" -> Color.Transparent
        else -> if (name.startsWith("#") && name.length == 7) Color(("FF" + name.substring(1)).toLong(16)) else error("no color named $name")
    }
}

@OptIn(ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun UiScope.shapeOf(name: String): Shape = when {
    name == "circle" -> CircleShape
    name == "extra_large" -> MaterialTheme.shapes.extraLarge
    name == "large" -> MaterialTheme.shapes.large
    name == "medium" -> MaterialTheme.shapes.medium
    name == "small" -> MaterialTheme.shapes.small
    name.startsWith("rounded:") -> RoundedCornerShape(name.substring(8).toDouble().dp)
    name.startsWith("corners:") -> {
        val corners = name.substring(8).split(",").map { it.toDouble().dp }
        if (corners.size != 4) error("corners wants four sizes, not ${corners.size}")
        RoundedCornerShape(topStart = corners[0], topEnd = corners[1], bottomEnd = corners[2], bottomStart = corners[3])
    }
    name == "square" -> MaterialShapes.Square.toShape()
    name == "slanted" -> MaterialShapes.Slanted.toShape()
    name == "arch" -> MaterialShapes.Arch.toShape()
    name == "fan" -> MaterialShapes.Fan.toShape()
    name == "arrow" -> MaterialShapes.Arrow.toShape()
    name == "semi_circle" -> MaterialShapes.SemiCircle.toShape()
    name == "oval" -> MaterialShapes.Oval.toShape()
    name == "pill" -> MaterialShapes.Pill.toShape()
    name == "triangle" -> MaterialShapes.Triangle.toShape()
    name == "diamond" -> MaterialShapes.Diamond.toShape()
    name == "clam_shell" -> MaterialShapes.ClamShell.toShape()
    name == "pentagon" -> MaterialShapes.Pentagon.toShape()
    name == "gem" -> MaterialShapes.Gem.toShape()
    name == "sunny" -> MaterialShapes.Sunny.toShape()
    name == "very_sunny" -> MaterialShapes.VerySunny.toShape()
    name == "cookie_4_sided" -> MaterialShapes.Cookie4Sided.toShape()
    name == "cookie_6_sided" -> MaterialShapes.Cookie6Sided.toShape()
    name == "cookie_7_sided" -> MaterialShapes.Cookie7Sided.toShape()
    name == "cookie_9_sided" -> MaterialShapes.Cookie9Sided.toShape()
    name == "cookie_12_sided" -> MaterialShapes.Cookie12Sided.toShape()
    name == "ghostish" -> MaterialShapes.Ghostish.toShape()
    name == "clover_4_leaf" -> MaterialShapes.Clover4Leaf.toShape()
    name == "clover_8_leaf" -> MaterialShapes.Clover8Leaf.toShape()
    name == "burst" -> MaterialShapes.Burst.toShape()
    name == "soft_burst" -> MaterialShapes.SoftBurst.toShape()
    name == "boom" -> MaterialShapes.Boom.toShape()
    name == "soft_boom" -> MaterialShapes.SoftBoom.toShape()
    name == "flower" -> MaterialShapes.Flower.toShape()
    name == "puffy" -> MaterialShapes.Puffy.toShape()
    name == "puffy_diamond" -> MaterialShapes.PuffyDiamond.toShape()
    name == "pixel_circle" -> MaterialShapes.PixelCircle.toShape()
    name == "pixel_triangle" -> MaterialShapes.PixelTriangle.toShape()
    name == "bun" -> MaterialShapes.Bun.toShape()
    name == "heart" -> MaterialShapes.Heart.toShape()
    else -> error("no shape named $name")
}

fun iconOf(name: String): ImageVector = when (name) {
    "ArrowBack" -> Icons.AutoMirrored.Filled.ArrowBack
    "Chat" -> Icons.AutoMirrored.Filled.Chat
    "KeyboardArrowRight" -> Icons.AutoMirrored.Filled.KeyboardArrowRight
    "Reply" -> Icons.AutoMirrored.Filled.Reply
    "Send" -> Icons.AutoMirrored.Filled.Send
    "Add" -> Icons.Filled.Add
    "ArrowDropDown" -> Icons.Filled.ArrowDropDown
    "BookmarkAdd" -> Icons.Filled.BookmarkAdd
    "Bookmarks" -> Icons.Filled.Bookmarks
    "FilterList" -> Icons.Filled.FilterList
    "AddPhotoAlternate" -> Icons.Filled.AddPhotoAlternate
    "ArrowDownward" -> Icons.Filled.ArrowDownward
    "AutoAwesome" -> Icons.Filled.AutoAwesome
    "Cake" -> Icons.Filled.Cake
    "CalendarMonth" -> Icons.Filled.CalendarMonth
    "Category" -> Icons.Filled.Category
    "Check" -> Icons.Filled.Check
    "Clear" -> Icons.Filled.Clear
    "Close" -> Icons.Filled.Close
    "DateRange" -> Icons.Filled.DateRange
    "Delete" -> Icons.Filled.Delete
    "Description" -> Icons.Filled.Description
    "Dns" -> Icons.Filled.Dns
    "Edit" -> Icons.Filled.Edit
    "Forum" -> Icons.Filled.Forum
    "Groups" -> Icons.Filled.Groups
    "LocationOn" -> Icons.Filled.LocationOn
    "MarkChatRead" -> Icons.Filled.MarkChatRead
    "MoreVert" -> Icons.Filled.MoreVert
    "MusicNote" -> Icons.Filled.MusicNote
    "Swipe" -> Icons.Filled.Swipe
    "VolunteerActivism" -> Icons.Filled.VolunteerActivism
    "Person" -> Icons.Filled.Person
    "PhotoCamera" -> Icons.Filled.PhotoCamera
    "PhotoLibrary" -> Icons.Filled.PhotoLibrary
    "PushPin" -> Icons.Filled.PushPin
    "Scale" -> Icons.Filled.Scale
    "Schedule" -> Icons.Filled.Schedule
    "Search" -> Icons.Filled.Search
    "SearchOff" -> Icons.Filled.SearchOff
    "Summarize" -> Icons.Filled.Summarize
    "Timelapse" -> Icons.Filled.Timelapse
    "Wc" -> Icons.Filled.Wc
    "Work" -> Icons.Filled.Work
    else -> error("no icon named $name")
}
