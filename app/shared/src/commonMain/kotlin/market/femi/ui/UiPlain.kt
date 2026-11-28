package market.femi.ui

const val SLOT_EMPTY = 0
const val SLOT_SCREEN = 1
const val SLOT_LOCAL = 2

/** One name's plain value while a body that only sets values runs: empty until read, a screen value, or a local. */
class UiSlot {
    var value: Any? = null
    var kind: Int = SLOT_EMPTY
    var written: Boolean = false
}

/** The values a body that only sets values works on: a slot per name, filled from the screen's states on first use
 *  and written back once at the end, so a loop's thousand sets are one Compose write per name, not a thousand. A
 *  compiled name finds its slot once per run and then reads a field. */
class UiPlain(val run: UiRun) {
    private val slots = HashMap<String, UiSlot>()

    fun slot(name: String): UiSlot = slots.getOrPut(name) { UiSlot() }

    fun local(name: String, value: Any?) {
        val slot = slot(name)
        slot.kind = SLOT_LOCAL
        slot.value = value
    }

    fun read(name: String, slot: UiSlot): Any? {
        if (slot.kind == SLOT_EMPTY) {
            val state = run.values.state(name) ?: error("no value named $name")
            slot.value = state.value
            slot.kind = SLOT_SCREEN
        }
        return slot.value
    }

    fun write(name: String, slot: UiSlot, value: Any?) {
        // A set names a screen value; a local of the same name keeps shadowing it, as it did.
        if (slot.kind == SLOT_LOCAL) return run.values.set(name, value)
        slot.value = value
        slot.kind = SLOT_SCREEN
        slot.written = true
    }

    fun publish() {
        for ((name, slot) in slots) if (slot.written) run.values[name] = slot.value
    }
}

// A compiled body runs on plain values and publishes them when it ends, even by an error, as the steps wrote them.
fun UiScope.runPlain(body: UiCompiledSteps) {
    if (plain != null) return body(this)
    val fresh = UiPlain(run)
    for ((name, value) in locals) fresh.local(name, value)
    plain = fresh
    try {
        body(this)
    } finally {
        plain = null
        fresh.publish()
    }
}
