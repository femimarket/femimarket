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
    val weight = block.attr("weight")
    return with(column) {
        if (weight == null || number(eval(weight)) <= 0.0) Modifier
        else Modifier.weight(number(eval(weight)).toFloat())
    }
}

fun UiScope.rowPlace(block: UiBlock, row: androidx.compose.foundation.layout.RowScope): Modifier {
    val weight = block.attr("weight")
    return with(row) {
        if (weight == null || number(eval(weight)) <= 0.0) Modifier
        else Modifier.weight(number(eval(weight)).toFloat())
    }
}

fun UiScope.boxPlace(block: UiBlock, box: androidx.compose.foundation.layout.BoxScope): Modifier {
    val align = block.attr("align")
    val match = block.attr("match_parent_size")
    return with(box) {
        Modifier.then(
                if (align == null) Modifier else Modifier.align(alignmentOf(text(eval(align)))),
            )
            .then(if (match != null && truth(eval(match))) Modifier.matchParentSize() else Modifier)
    }
}

fun UiScope.columnArrangement(block: UiBlock): Arrangement.Vertical {
    val spaced = block.attr("spaced_by")
    val arrangement = block.attr("arrangement")
    val word = if (arrangement == null) "" else text(eval(arrangement))
    return when {
        spaced != null && word == "center" ->
            Arrangement.spacedBy(number(eval(spaced)).dp, Alignment.CenterVertically)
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
        spaced != null && word == "end" ->
            Arrangement.spacedBy(number(eval(spaced)).dp, Alignment.End)
        spaced != null && word == "center" ->
            Arrangement.spacedBy(number(eval(spaced)).dp, Alignment.CenterHorizontally)
        spaced != null -> Arrangement.spacedBy(number(eval(spaced)).dp)
        word == "space_between" -> Arrangement.SpaceBetween
        word == "center" -> Arrangement.Center
        word == "end" -> Arrangement.End
        else -> Arrangement.Start
    }
}
