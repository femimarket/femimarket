package market.femi.ui

import java.io.File
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

// The explanations a model is given of the reader's building blocks (GRAMMAR, ui/UiGrammar.kt) are checked against the
// reader's own code: every part, step, call, function and block inside a part has one; none is of a name the reader
// does not have; and what an explanation says a part takes ("Takes: …") is what that part's code reads from its block
// through the reader's value functions (UiPart.kt), no more and no less. The code is read as text, from the module's
// own source folder.
class GrammarTest {
    private val all = File("src/commonMain/kotlin/market/femi/ui").listFiles()!!.filter { it.name.startsWith("Ui") && it.name.endsWith(".kt") }.sortedBy { it.name }.joinToString("\n") { it.readText() }
    private val readers = setOf("flag", "word", "amount", "shown", "given", "rows", "words", "icon", "alignment", "colorAttr", "fire", "fireWith", "slot", "UiSlot", "optionalSlot", "modifier", "style", "fonts", "motion", "moving", "movingColor", "columnPlace", "rowPlace", "boxPlace", "columnArrangement", "rowArrangement", "remember", "LaunchedEffect", "if", "when", "for", "while")

    // The place of the bracket that closes the one at `from`, texts in quotes passed over.
    private fun close(text: String, from: Int, open: Char, shut: Char): Int {
        var depth = 0
        var at = from
        while (true) {
            val letter = text[at]
            if (letter == open) depth += 1
            else if (letter == shut) {
                depth -= 1
                if (depth == 0) return at
            } else if (letter == '"') {
                at += 1
                while (text[at] != '"') {
                    if (text[at] == '\\') at += 1
                    at += 1
                }
            }
            at += 1
        }
    }

    // A function's body, by its name: between its braces, or its expression up to the next empty line.
    private fun body(name: String): String {
        val found = Regex("\\bfun (?:<[^>]*> )?(?:UiScope\\.)?" + Regex.escape(name) + "\\(").find(all) ?: return ""
        val end = close(all, found.range.last, '(', ')')
        val brace = all.indexOf('{', end)
        val equals = all.indexOf('=', end)
        val line = all.indexOf('\n', end)
        if (equals != -1 && equals < brace && all.substring(end + 1, equals).count { it == '{' } == 0 && equals < line + 200 && (brace > line || brace == -1 || all.substring(equals + 1, brace).isNotBlank()))
            return all.substring(equals, all.indexOf("\n\n", equals))
        return all.substring(brace, close(all, brace, '{', '}') + 1)
    }

    // The attributes a text of code reads from the block named `block`, the functions it hands the block to followed.
    private fun reads(text: String, seen: MutableSet<String>, depth: Int, into: MutableSet<String>) {
        for (read in Regex("\\b(?:flag|word|amount|shown|given|rows|words|icon|alignment|colorAttr)\\((\\w+), \"(\\w+)\"").findAll(text)) if (read.groupValues[1] == "block") into.add(read.groupValues[2])
        for (read in Regex("\\b(\\w+)\\.(?:required|literal|attr)\\(\"(\\w+)\"\\)").findAll(text)) if (read.groupValues[1] == "block") into.add(read.groupValues[2])
        for (read in Regex("\\b(?:UiSlot|optionalSlot)\\(scope, (\\w+), \"(\\w+)\"").findAll(text)) if (read.groupValues[1] == "block") into.add(read.groupValues[2])
        for (read in Regex("\\b[a-z]\\w+\\(scope, (\\w+), \"(\\w+)\"\\)").findAll(text)) if (read.groupValues[1] == "block") into.add(read.groupValues[2])
        if (depth >= 3) return
        val calls = HashSet<String>()
        for (call in Regex("\\b([A-Z]\\w+|ui\\w+|lazy\\w+)\\((?:receiver, )?scope, (?:\\w+)(?:[,)])").findAll(text)) calls.add(call.groupValues[1])
        for (call in Regex("\\b([A-Za-z]\\w+)\\(").findAll(text)) {
            if (call.groupValues[1] in readers || call.groupValues[1] in calls) continue
            val given = try { text.substring(call.range.last + 1, close(text, call.range.last, '(', ')')) } catch (e: IndexOutOfBoundsException) { continue }
            if (Regex("(^|[\\s,=])block\\s*(,|$)").containsMatchIn(given)) calls.add(call.groupValues[1])
        }
        for (called in calls) if (seen.add(called)) {
            val inner = body(called)
            if (inner != "") reads(inner, seen, depth + 1, into)
        }
    }

    @Test
    fun everyBuildingBlockIsExplainedAndNothingElseIs() {
        val names = PARTS.keys + STEPS.keys + CALLS.keys + FUNCTIONS.keys + SLOTS
        assertEquals(emptyList(), names.filter { GRAMMAR[it].isNullOrBlank() }.sorted(), "building blocks with no explanation")
        // An event is a block of steps a part looks for, or fires, by its name: every such name has an explanation.
        val events = Regex("(?:blocks\\(|fire\\(\\w+, |fireWith\\(\\w+, )\"(on_\\w+)\"").findAll(all).map { it.groupValues[1] }.toSet()
        assertEquals(emptyList(), events.filter { GRAMMAR[it].isNullOrBlank() }.sorted(), "events with no explanation")
        assertEquals(emptyList(), GRAMMAR.keys.filter { it != "part" && it !in names && it !in events }.sorted(), "explanations of names the reader does not have")
    }

    @Test
    fun whatAPartIsSaidToTakeIsWhatItsCodeReads() {
        val table = all.substring(all.indexOf("val PARTS:"))
        val wrong = ArrayList<String>()
        var checked = 0
        for (entry in Regex("(?m)^\\s{8}\"(\\w+)\" to\\s*\\{([^\\n]*(?:\\n\\s{12,}[^\\n]*)*)").findAll(table.substring(0, close(table, table.indexOf("mapOf(") + 5, '(', ')')))) {
            val name = entry.groupValues[1]
            val functions = Regex("\\b([A-Z]\\w+)\\(").findAll(entry.groupValues[2]).map { it.groupValues[1] }.toList()
            val read = HashSet<String>()
            val seen = HashSet(functions)
            for (function in functions) reads(body(function), seen, 0, read)
            // What every part takes is said once, under "part", and the events and inner blocks are said by name.
            val own = read.filter { !it.startsWith("on_") }.toSet()
            val said = GRAMMAR.getValue(name)
            val takes = Regex("Takes: ([^.]*)\\.").find(said)?.groupValues?.get(1)?.split(", ")?.map { it.substringBefore(" (") }?.toSet() ?: emptySet()
            val unsaid = own.filter { !Regex("\\b" + it + "\\b").containsMatchIn(said) }
            val unread = takes.filter { it !in own }
            if (unsaid.isNotEmpty() || unread.isNotEmpty()) wrong.add("$name: its code reads $unsaid and its explanation does not say so; its explanation says it takes $unread and its code does not read that")
            checked += 1
        }
        assertEquals(PARTS.size, checked, "parts found in the code")
        assertTrue(wrong.isEmpty(), wrong.joinToString("\n"))
    }
}
