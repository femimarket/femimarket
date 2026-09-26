package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_KIND = 8
private const val OFF_HEADER_PAD = 10
private const val OFF_ORG_ID = 16
private const val OFF_B_ID = 24
private const val OFF_B_KIND = 32
private const val OFF_PAD = 33

const val USER_LIST_ORG_LINK_B_KIND_USER: UByte = 0u
const val USER_LIST_ORG_LINK_B_KIND_SHIFT: UByte = 1u
const val USER_LIST_ORG_LINK_B_KIND_WHITELIST: UByte = 2u
const val USER_LIST_ORG_LINK_B_KIND_ROTA: UByte = 3u

const val USER_LIST_ORG_LINK_STRIDE = 64

@JvmInline
value class UserListOrgLinkRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / USER_LIST_ORG_LINK_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * USER_LIST_ORG_LINK_STRIDE
    }

    fun id(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_ID)).toULong()

    fun kind(index: Int = 0): UShort = bytes.readShortLe(offsetOf(index, OFF_KIND)).toUShort()

    fun headerPad(index: Int = 0): Int = offsetOf(index, OFF_HEADER_PAD)

    fun orgId(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_ORG_ID)).toULong()

    fun bId(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_B_ID)).toULong()

    fun bKind(index: Int = 0): UByte = bytes[offsetOf(index, OFF_B_KIND)].toUByte()

    fun pad(index: Int = 0): Int = offsetOf(index, OFF_PAD)

    fun write(
        index: Int = 0,
        id: ULong = id(index),
        kind: UShort = kind(index),
        orgId: ULong = orgId(index),
        bId: ULong = bId(index),
        bKind: UByte = bKind(index),
    ) {
        bytes.writeLongLe(offsetOf(index, OFF_ID), id.toLong())
        bytes.writeShortLe(offsetOf(index, OFF_KIND), kind.toShort())
        bytes.writeLongLe(offsetOf(index, OFF_ORG_ID), orgId.toLong())
        bytes.writeLongLe(offsetOf(index, OFF_B_ID), bId.toLong())
        bytes[offsetOf(index, OFF_B_KIND)] = bKind.toByte()
    }
}
