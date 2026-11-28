package market.femi.ui

import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.Color
import io.ktor.http.parseQueryString

suspend fun UiRun.readScreen(): UiBlock = state.nav.pages[UiRoute(name, a, b)] ?: state.nav.fetchPage(name, b)

fun UiRun.applySeed(screen: UiBlock) {
    val seed = screen.attr("seed")
    if (seed != null) {
        val word = text(scope.eval(seed))
        if (!(word.startsWith("#") && word.length == HEX_COLOR_LENGTH))
            error("$name has seed $word; a seed is a #rrggbb colour")
        state.uiSeeds[name] = Color(("FF" + word.substring(1)).toLong(HEX_RADIX))
    }
    val style = screen.attr("style")
    if (style != null) {
        val word = text(scope.eval(style))
        state.uiStyles[name] = com.materialkolor.PaletteStyle.entries.firstOrNull { it.name.lowercase() == word.replace("_", "") }
            ?: error("$name has style $word; a style is one of ${com.materialkolor.PaletteStyle.entries.joinToString { it.name.lowercase() }}")
    }
}

fun UiRun.seedValues(screen: UiBlock) {
    values["error"] = ""
    values["error_status"] = 0.0
    val args = screen.blocks("arg")
    if (args.size > 2) error("$name has ${args.size} args; a screen has at most two")
    if (args.size > 0) values[args[0].label] = a.toDouble()
    if (args.size > 1) values[args[1].label] = 0.0
    for (kept in screen.blocks("state")) values[kept.label] = scope.eval(kept.required("value"))
    reread(screen)
}

suspend fun UiRun.applyGiven() {
    // b is the address's query, name=value pairs, as a browser has them after ?.
    given = parseQueryString(b).entries().map { (name, values) -> UiAttr(name, UiStr(values.first()), 0) }
    for (line in given) {
        if (line !is UiAttr)
            error(
                "the second argument of $name holds a block at line ${line.line}, not a name = value line",
            )
        values[line.name] = scope.eval(line.expr)
    }
}
