package market.femi.ui

// HCL text in, the page's tree out as its JSON text: the converter the server has (rust/src/core/hcl.rs), inside the
// app through the Rust FFI (ffi/src/hcl_ops.rs). A text that is not a page throws a RuntimeException that carries the
// line and the parser's own words.
expect suspend fun hclToAst(text: String): String

// hcl.check: "" when the text is a page this reader can open, else why it is not, with the line. A text that does not
// parse is answered with the converter's own words. A text that parses is one screen block, and every block in it is
// named as a part, a slot, a step or an event (on_…) of this reader: the first one that is not is named. A part or a
// slot that names an icon, a text style, a font weight, a shape or a color in plain text names one this reader has
// (the lists reader.grammar gives): the first name that is not one is named with its line. A name the page works out
// as it runs is not looked at. It is the check a text gets before it is kept as a page's file, so a page that cannot
// open, or that would stop on a name when drawn, is never written.
suspend fun hclCheck(text: String): String {
    val tree = try {
        hclToAst(text)
    } catch (e: kotlinx.coroutines.CancellationException) {
        throw e
    } catch (e: RuntimeException) {
        return e.message ?: "the hcl does not parse"
    }
    val open = ArrayList(uiBody(AppJson.parseToJsonElement(tree)))
    val screen = open.singleOrNull()
    if (screen !is UiBlock || screen.kind != "screen") return "a page is one screen \"name\" { } block and nothing beside it"
    while (open.isNotEmpty()) {
        val node = open.removeAt(open.size - 1)
        if (node is UiBlock) {
            if (!PARTS.containsKey(node.kind) && !SLOTS.contains(node.kind) && !STEPS.containsKey(node.kind) && !node.kind.startsWith("on_"))
                return "line ${node.line}: there is no part, slot or step named ${node.kind}"
            if (PARTS.containsKey(node.kind) || SLOTS.contains(node.kind)) for (held in node.body) {
                val named = if (held is UiAttr) held.expr else null
                if (held is UiAttr && named is UiStr && named.value != "") {
                    val wrong =
                        if (held.name == "icon" || held.name == "checked_icon" || held.name == "trailing_icon" || held.name == "back_icon" || held.name == "name" && node.kind == "icon") (if (ICONS.containsKey(named.value)) "" else "icon")
                        else if (held.name == "font_weight") (if (FONT_WEIGHTS.containsKey(named.value)) "" else "font weight")
                        else if (held.name == "style" && node.kind != "screen") (if (TEXT_STYLES.containsKey(named.value)) "" else "text style")
                        else if (held.name == "shape" || held.name == "mask_clip") (if (named.value == "circle" || THEME_SHAPES.containsKey(named.value) || MATERIAL_SHAPES.containsKey(named.value) || named.value.startsWith("rounded:") || named.value.startsWith("corners:")) "" else "shape")
                        else if (held.name == "color" || held.name.endsWith("_color") || held.name == "background" || held.name.endsWith("_background") || held.name == "tint") (if (named.value.substringBefore('@') == "content" || named.value.substringBefore('@') == "transparent" || named.value.startsWith("#") && named.value.substringBefore('@').length == HEX_COLOR_LENGTH || SCHEME_COLORS.containsKey(named.value.substringBefore('@'))) "" else "color")
                        else ""
                    if (wrong != "") return "line ${held.line}: there is no $wrong named ${named.value}"
                }
            }
            open.addAll(node.body)
        }
    }
    return ""
}
