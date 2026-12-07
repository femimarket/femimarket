package market.femi.ui

import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf

/** A screen's values, each in its own snapshot state, so a `set` writes one value. One snapshot map of them all
 *  compared the whole old map with the whole new one on every write. A name read before it exists is read again
 *  once a name is added. */
class UiValues {
    private val states = HashMap<String, MutableState<Any?>>()
    private val added = mutableIntStateOf(0)

    operator fun get(name: String): Any? {
        val state = states[name]
        if (state == null) {
            added.intValue
            return null
        }
        return state.value
    }

    operator fun set(name: String, value: Any?) {
        val state = states[name]
        if (state == null) {
            states[name] = mutableStateOf(value)
            added.intValue += 1
        } else state.value = value
    }

    // The state behind a name, or null; a missing name is read again once a name is added.
    fun state(name: String): MutableState<Any?>? {
        val state = states[name]
        if (state == null) added.intValue
        return state
    }

    // Every name there is now; a reader of it reads again once a name is added.
    fun names(): List<String> {
        added.intValue
        return states.keys.toList()
    }

    fun containsKey(name: String): Boolean {
        if (states.containsKey(name)) return true
        added.intValue
        return false
    }
}
