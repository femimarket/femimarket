package market.femi.ui

/** A list `append` made: appending to the newest one adds to the same items instead of copying them, so building a
 *  list of n costs n, not n²/2. An older one keeps seeing only its own first `size` items. */
class UiAppended(val items: ArrayList<Any?>, override val size: Int) : AbstractList<Any?>() {
    override fun get(index: Int): Any? {
        if (index < 0 || index >= size) throw IndexOutOfBoundsException("item $index of $size")
        return items[index]
    }
}
