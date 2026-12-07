package market.femi.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

fun UiScope.columnPlace(
    block: UiBlock,
    column: androidx.compose.foundation.layout.ColumnScope,
): Modifier {
    val weight = amount(block, "weight")
    return with(column) {
        if (weight <= 0.0) Modifier
        else Modifier.weight(weight.toFloat())
    }
}

// weight_fill = false is Compose's weight(fill = false): the part gets at most its share of the row and is no wider than
// what it holds.
fun UiScope.rowPlace(block: UiBlock, row: androidx.compose.foundation.layout.RowScope): Modifier {
    val weight = amount(block, "weight")
    return with(row) {
        if (weight <= 0.0) Modifier
        else Modifier.weight(weight.toFloat(), fill = block.attr("weight_fill") == null || flag(block, "weight_fill"))
    }
}

fun UiScope.boxPlace(block: UiBlock, box: androidx.compose.foundation.layout.BoxScope): Modifier {
    return with(box) {
        Modifier.then(
                if (block.attr("align") == null) Modifier else Modifier.align(alignment(block, "align")),
            )
            .then(if (flag(block, "match_parent_size")) Modifier.matchParentSize() else Modifier)
    }
}

fun UiScope.columnArrangement(block: UiBlock): Arrangement.Vertical {
    val spaced = block.attr("spaced_by")
    val word = word(block, "arrangement")
    return when {
        spaced != null && word == "center" ->
            Arrangement.spacedBy(amount(block, "spaced_by").dp, Alignment.CenterVertically)
        spaced != null -> Arrangement.spacedBy(amount(block, "spaced_by").dp)
        word == "center" -> Arrangement.Center
        word == "bottom" -> Arrangement.Bottom
        word == "space_between" -> Arrangement.SpaceBetween
        else -> Arrangement.Top
    }
}

fun UiScope.rowArrangement(block: UiBlock): Arrangement.Horizontal {
    val spaced = block.attr("spaced_by")
    val word = word(block, "arrangement")
    return when {
        spaced != null && word == "end" ->
            Arrangement.spacedBy(amount(block, "spaced_by").dp, Alignment.End)
        spaced != null && word == "center" ->
            Arrangement.spacedBy(amount(block, "spaced_by").dp, Alignment.CenterHorizontally)
        spaced != null -> Arrangement.spacedBy(amount(block, "spaced_by").dp)
        word == "space_between" -> Arrangement.SpaceBetween
        word == "center" -> Arrangement.Center
        word == "end" -> Arrangement.End
        else -> Arrangement.Start
    }
}
