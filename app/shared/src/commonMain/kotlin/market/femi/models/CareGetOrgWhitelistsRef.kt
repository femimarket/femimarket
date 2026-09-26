package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ORG_ID = 0
private const val OFF_PAD = 8

const val CARE_GET_ORG_WHITELISTS_STRIDE = 64

@JvmInline
value class CareGetOrgWhitelistsRef(val bytes: ByteArray) {

    companion object {
        operator fun invoke(): CareGetOrgWhitelistsRef = CareGetOrgWhitelistsRef(ByteArray(CARE_GET_ORG_WHITELISTS_STRIDE))
    }

    val orgId: ULong get() = bytes.readLongLe(OFF_ORG_ID).toULong()

    val pad: Int get() = OFF_PAD

    fun populate(orgId: ULong) {
        bytes.writeLongLe(OFF_ORG_ID, orgId.toLong())
    }
}
