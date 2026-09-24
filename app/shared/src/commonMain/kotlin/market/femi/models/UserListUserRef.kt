package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_KIND = 8
private const val OFF_PRESENCE_MASK = 16
private const val OFF_USER_TYPE = 24
private const val OFF_FIRST_NAME = 25
private const val OFF_LAST_NAME = 41
private const val OFF_DATE_OF_BIRTH = 60
private const val OFF_ADDRESS_LINE1 = 64
private const val OFF_ADDRESS_LINE2 = 96
private const val OFF_TOWN = 128
private const val OFF_POSTCODE = 136
private const val OFF_COUNTRY = 144
private const val OFF_COMPANY_ID = 152
private const val OFF_AVAILABILITY = 160
private const val OFF_DISTINCT_STAFF_PER_DAY = 168
private const val OFF_STAFF_CALL_PER_DAY = 172
private const val OFF_BREAK_MINS = 176
private const val OFF_BREAK_REQUIRED_AFTER_MINS = 180
private const val OFF_GENDER = 184
private const val OFF_TRANSPORT = 185
private const val OFF_REASON = 186
private const val OFF_CREATED_BY = 224
private const val OFF_UPDATED_BY = 232
private const val OFF_CREATED_AT = 240
private const val OFF_UPDATED_AT = 248
private const val OFF_USERNAME = 256
private const val OFF_PASSWORD = 272

private const val LEN_FIRST_NAME = 16
private const val LEN_LAST_NAME = 16
private const val LEN_ADDRESS_LINE1 = 32
private const val LEN_ADDRESS_LINE2 = 32
private const val LEN_TOWN = 8
private const val LEN_POSTCODE = 8
private const val LEN_COUNTRY = 2
private const val LEN_REASON = 32
private const val LEN_USERNAME = 16
private const val LEN_PASSWORD = 32

private const val MASK_DATE_OF_BIRTH: ULong = 0x1u
private const val MASK_COMPANY_ID: ULong = 0x2u
private const val MASK_DISTINCT_STAFF_PER_DAY: ULong = 0x4u
private const val MASK_STAFF_CALL_PER_DAY: ULong = 0x8u
private const val MASK_BREAK_MINS: ULong = 0x10u
private const val MASK_BREAK_REQUIRED_AFTER_MINS: ULong = 0x20u
private const val MASK_GENDER: ULong = 0x40u
private const val MASK_TRANSPORT: ULong = 0x80u
private const val MASK_FIRST_NAME: ULong = 0x100u
private const val MASK_LAST_NAME: ULong = 0x200u
private const val MASK_ADDRESS_LINE1: ULong = 0x400u
private const val MASK_ADDRESS_LINE2: ULong = 0x800u
private const val MASK_TOWN: ULong = 0x1000u
private const val MASK_POSTCODE: ULong = 0x2000u
private const val MASK_COUNTRY: ULong = 0x4000u
private const val MASK_USERNAME: ULong = 0x8000u
private const val MASK_PASSWORD: ULong = 0x10000u

const val USER_LIST_USER_RECORD_STRIDE = 304

const val USER_LIST_USER_AVAILABILITY_MONDAY_MORNING: ULong = 0x1uL
const val USER_LIST_USER_AVAILABILITY_MONDAY_LUNCH: ULong = 0x2uL
const val USER_LIST_USER_AVAILABILITY_MONDAY_TEA: ULong = 0x4uL
const val USER_LIST_USER_AVAILABILITY_MONDAY_EVENING: ULong = 0x8uL
const val USER_LIST_USER_AVAILABILITY_MONDAY_NIGHT: ULong = 0x10uL
const val USER_LIST_USER_AVAILABILITY_TUESDAY_MORNING: ULong = 0x20uL
const val USER_LIST_USER_AVAILABILITY_TUESDAY_LUNCH: ULong = 0x40uL
const val USER_LIST_USER_AVAILABILITY_TUESDAY_TEA: ULong = 0x80uL
const val USER_LIST_USER_AVAILABILITY_TUESDAY_EVENING: ULong = 0x100uL
const val USER_LIST_USER_AVAILABILITY_TUESDAY_NIGHT: ULong = 0x200uL
const val USER_LIST_USER_AVAILABILITY_WEDNESDAY_MORNING: ULong = 0x400uL
const val USER_LIST_USER_AVAILABILITY_WEDNESDAY_LUNCH: ULong = 0x800uL
const val USER_LIST_USER_AVAILABILITY_WEDNESDAY_TEA: ULong = 0x1000uL
const val USER_LIST_USER_AVAILABILITY_WEDNESDAY_EVENING: ULong = 0x2000uL
const val USER_LIST_USER_AVAILABILITY_WEDNESDAY_NIGHT: ULong = 0x4000uL
const val USER_LIST_USER_AVAILABILITY_THURSDAY_MORNING: ULong = 0x8000uL
const val USER_LIST_USER_AVAILABILITY_THURSDAY_LUNCH: ULong = 0x10000uL
const val USER_LIST_USER_AVAILABILITY_THURSDAY_TEA: ULong = 0x20000uL
const val USER_LIST_USER_AVAILABILITY_THURSDAY_EVENING: ULong = 0x40000uL
const val USER_LIST_USER_AVAILABILITY_THURSDAY_NIGHT: ULong = 0x80000uL
const val USER_LIST_USER_AVAILABILITY_FRIDAY_MORNING: ULong = 0x100000uL
const val USER_LIST_USER_AVAILABILITY_FRIDAY_LUNCH: ULong = 0x200000uL
const val USER_LIST_USER_AVAILABILITY_FRIDAY_TEA: ULong = 0x400000uL
const val USER_LIST_USER_AVAILABILITY_FRIDAY_EVENING: ULong = 0x800000uL
const val USER_LIST_USER_AVAILABILITY_FRIDAY_NIGHT: ULong = 0x1000000uL
const val USER_LIST_USER_AVAILABILITY_SATURDAY_MORNING: ULong = 0x2000000uL
const val USER_LIST_USER_AVAILABILITY_SATURDAY_LUNCH: ULong = 0x4000000uL
const val USER_LIST_USER_AVAILABILITY_SATURDAY_TEA: ULong = 0x8000000uL
const val USER_LIST_USER_AVAILABILITY_SATURDAY_EVENING: ULong = 0x10000000uL
const val USER_LIST_USER_AVAILABILITY_SATURDAY_NIGHT: ULong = 0x20000000uL
const val USER_LIST_USER_AVAILABILITY_SUNDAY_MORNING: ULong = 0x40000000uL
const val USER_LIST_USER_AVAILABILITY_SUNDAY_LUNCH: ULong = 0x80000000uL
const val USER_LIST_USER_AVAILABILITY_SUNDAY_TEA: ULong = 0x100000000uL
const val USER_LIST_USER_AVAILABILITY_SUNDAY_EVENING: ULong = 0x200000000uL
const val USER_LIST_USER_AVAILABILITY_SUNDAY_NIGHT: ULong = 0x400000000uL

const val USER_LIST_USER_AVAILABILITY_MONDAY: ULong = 0x1FuL
const val USER_LIST_USER_AVAILABILITY_TUESDAY: ULong = 0x3E0uL
const val USER_LIST_USER_AVAILABILITY_WEDNESDAY: ULong = 0x7C00uL
const val USER_LIST_USER_AVAILABILITY_THURSDAY: ULong = 0xF8000uL
const val USER_LIST_USER_AVAILABILITY_FRIDAY: ULong = 0x1F00000uL
const val USER_LIST_USER_AVAILABILITY_SATURDAY: ULong = 0x3E000000uL
const val USER_LIST_USER_AVAILABILITY_SUNDAY: ULong = 0x7C0000000uL

const val USER_LIST_USER_TYPE_SERVICE_USER: UByte = 0u
const val USER_LIST_USER_TYPE_STAFF: UByte = 1u
const val USER_LIST_USER_TYPE_CANDIDATE: UByte = 2u
const val USER_LIST_USER_TYPE_MANAGEMENT: UByte = 3u
const val USER_LIST_USER_TYPE_COMPANY: UByte = 4u

const val USER_LIST_USER_GENDER_FEMALE: UByte = 0u
const val USER_LIST_USER_GENDER_MALE: UByte = 1u

const val USER_LIST_USER_TRANSPORT_PUBLIC: UByte = 0u
const val USER_LIST_USER_TRANSPORT_CAR1: UByte = 1u
const val USER_LIST_USER_TRANSPORT_SCOOTER0: UByte = 2u
const val USER_LIST_USER_TRANSPORT_BIKE0: UByte = 3u

@JvmInline
value class UserListUserRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / USER_LIST_USER_RECORD_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * USER_LIST_USER_RECORD_STRIDE
    }

    private fun presenceMask(index: Int, baseOffset: Int): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_PRESENCE_MASK).toULong()

    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()

    fun kind(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_KIND].toUByte()

    fun userType(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_USER_TYPE].toUByte()

    fun firstName(index: Int = 0, baseOffset: Int = 0): String? =
        if ((presenceMask(index, baseOffset) and MASK_FIRST_NAME) != 0UL) bytes.text(offsetOf(index, baseOffset) + OFF_FIRST_NAME, LEN_FIRST_NAME) else null

    fun lastName(index: Int = 0, baseOffset: Int = 0): String? =
        if ((presenceMask(index, baseOffset) and MASK_LAST_NAME) != 0UL) bytes.text(offsetOf(index, baseOffset) + OFF_LAST_NAME, LEN_LAST_NAME) else null

    fun dateOfBirth(index: Int = 0, baseOffset: Int = 0): Int? =
        if ((presenceMask(index, baseOffset) and MASK_DATE_OF_BIRTH) != 0UL) bytes.readIntLe(offsetOf(index, baseOffset) + OFF_DATE_OF_BIRTH) else null

    fun addressLine1(index: Int = 0, baseOffset: Int = 0): String? =
        if ((presenceMask(index, baseOffset) and MASK_ADDRESS_LINE1) != 0UL) bytes.text(offsetOf(index, baseOffset) + OFF_ADDRESS_LINE1, LEN_ADDRESS_LINE1) else null

    fun addressLine2(index: Int = 0, baseOffset: Int = 0): String? =
        if ((presenceMask(index, baseOffset) and MASK_ADDRESS_LINE2) != 0UL) bytes.text(offsetOf(index, baseOffset) + OFF_ADDRESS_LINE2, LEN_ADDRESS_LINE2) else null

    fun town(index: Int = 0, baseOffset: Int = 0): String? =
        if ((presenceMask(index, baseOffset) and MASK_TOWN) != 0UL) bytes.text(offsetOf(index, baseOffset) + OFF_TOWN, LEN_TOWN) else null

    fun postcode(index: Int = 0, baseOffset: Int = 0): String? =
        if ((presenceMask(index, baseOffset) and MASK_POSTCODE) != 0UL) bytes.text(offsetOf(index, baseOffset) + OFF_POSTCODE, LEN_POSTCODE) else null

    fun country(index: Int = 0, baseOffset: Int = 0): String? =
        if ((presenceMask(index, baseOffset) and MASK_COUNTRY) != 0UL) bytes.text(offsetOf(index, baseOffset) + OFF_COUNTRY, LEN_COUNTRY) else null

    fun companyId(index: Int = 0, baseOffset: Int = 0): ULong? =
        if ((presenceMask(index, baseOffset) and MASK_COMPANY_ID) != 0UL) bytes.readLongLe(offsetOf(index, baseOffset) + OFF_COMPANY_ID).toULong() else null

    fun availability(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_AVAILABILITY).toULong()

    fun distinctStaffPerDay(index: Int = 0, baseOffset: Int = 0): Int? =
        if ((presenceMask(index, baseOffset) and MASK_DISTINCT_STAFF_PER_DAY) != 0UL) bytes.readIntLe(offsetOf(index, baseOffset) + OFF_DISTINCT_STAFF_PER_DAY) else null

    fun staffCallPerDay(index: Int = 0, baseOffset: Int = 0): Int? =
        if ((presenceMask(index, baseOffset) and MASK_STAFF_CALL_PER_DAY) != 0UL) bytes.readIntLe(offsetOf(index, baseOffset) + OFF_STAFF_CALL_PER_DAY) else null

    fun breakMins(index: Int = 0, baseOffset: Int = 0): Int? =
        if ((presenceMask(index, baseOffset) and MASK_BREAK_MINS) != 0UL) bytes.readIntLe(offsetOf(index, baseOffset) + OFF_BREAK_MINS) else null

    fun breakRequiredAfterMins(index: Int = 0, baseOffset: Int = 0): Int? =
        if ((presenceMask(index, baseOffset) and MASK_BREAK_REQUIRED_AFTER_MINS) != 0UL) bytes.readIntLe(offsetOf(index, baseOffset) + OFF_BREAK_REQUIRED_AFTER_MINS) else null

    fun gender(index: Int = 0, baseOffset: Int = 0): UByte? =
        if ((presenceMask(index, baseOffset) and MASK_GENDER) != 0UL) bytes[offsetOf(index, baseOffset) + OFF_GENDER].toUByte() else null

    fun transport(index: Int = 0, baseOffset: Int = 0): UByte? =
        if ((presenceMask(index, baseOffset) and MASK_TRANSPORT) != 0UL) bytes[offsetOf(index, baseOffset) + OFF_TRANSPORT].toUByte() else null

    fun reason(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_REASON, LEN_REASON)

    fun createdBy(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_CREATED_BY).toULong()

    fun updatedBy(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_UPDATED_BY).toULong()

    fun createdAt(index: Int = 0, baseOffset: Int = 0): Long = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_CREATED_AT)

    fun updatedAt(index: Int = 0, baseOffset: Int = 0): Long = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_UPDATED_AT)

    fun username(index: Int = 0, baseOffset: Int = 0): String? =
        if ((presenceMask(index, baseOffset) and MASK_USERNAME) != 0UL) bytes.text(offsetOf(index, baseOffset) + OFF_USERNAME, LEN_USERNAME) else null

    fun password(index: Int = 0, baseOffset: Int = 0): String? =
        if ((presenceMask(index, baseOffset) and MASK_PASSWORD) != 0UL) bytes.text(offsetOf(index, baseOffset) + OFF_PASSWORD, LEN_PASSWORD) else null

    fun write(
        index: Int = 0,
        baseOffset: Int = 0,
        id: ULong = id(index, baseOffset),
        userType: UByte = userType(index, baseOffset),
        firstName: String? = firstName(index, baseOffset),
        lastName: String? = lastName(index, baseOffset),
        dateOfBirth: Int? = dateOfBirth(index, baseOffset),
        addressLine1: String? = addressLine1(index, baseOffset),
        addressLine2: String? = addressLine2(index, baseOffset),
        town: String? = town(index, baseOffset),
        postcode: String? = postcode(index, baseOffset),
        country: String? = country(index, baseOffset),
        companyId: ULong? = companyId(index, baseOffset),
        availability: ULong = availability(index, baseOffset),
        distinctStaffPerDay: Int? = distinctStaffPerDay(index, baseOffset),
        staffCallPerDay: Int? = staffCallPerDay(index, baseOffset),
        breakMins: Int? = breakMins(index, baseOffset),
        breakRequiredAfterMins: Int? = breakRequiredAfterMins(index, baseOffset),
        gender: UByte? = gender(index, baseOffset),
        transport: UByte? = transport(index, baseOffset),
        reason: String = reason(index, baseOffset),
        createdBy: ULong = createdBy(index, baseOffset),
        updatedBy: ULong = updatedBy(index, baseOffset),
        createdAt: Long = createdAt(index, baseOffset),
        updatedAt: Long = updatedAt(index, baseOffset),
        username: String? = username(index, baseOffset),
        password: String? = password(index, baseOffset),
    ) {
        val offset = offsetOf(index, baseOffset)
        var newMask = 0UL
        if (dateOfBirth != null) newMask = newMask or MASK_DATE_OF_BIRTH
        if (companyId != null) newMask = newMask or MASK_COMPANY_ID
        if (distinctStaffPerDay != null) newMask = newMask or MASK_DISTINCT_STAFF_PER_DAY
        if (staffCallPerDay != null) newMask = newMask or MASK_STAFF_CALL_PER_DAY
        if (breakMins != null) newMask = newMask or MASK_BREAK_MINS
        if (breakRequiredAfterMins != null) newMask = newMask or MASK_BREAK_REQUIRED_AFTER_MINS
        if (gender != null) newMask = newMask or MASK_GENDER
        if (transport != null) newMask = newMask or MASK_TRANSPORT
        if (firstName != null) newMask = newMask or MASK_FIRST_NAME
        if (lastName != null) newMask = newMask or MASK_LAST_NAME
        if (addressLine1 != null) newMask = newMask or MASK_ADDRESS_LINE1
        if (addressLine2 != null) newMask = newMask or MASK_ADDRESS_LINE2
        if (town != null) newMask = newMask or MASK_TOWN
        if (postcode != null) newMask = newMask or MASK_POSTCODE
        if (country != null) newMask = newMask or MASK_COUNTRY
        if (username != null) newMask = newMask or MASK_USERNAME
        if (password != null) newMask = newMask or MASK_PASSWORD
        bytes.writeLongLe(offset + OFF_ID, id.toLong())
        bytes.writeLongLe(offset + OFF_PRESENCE_MASK, newMask.toLong())
        bytes[offset + OFF_USER_TYPE] = userType.toByte()
        bytes.writeText(offset + OFF_FIRST_NAME, LEN_FIRST_NAME, firstName)
        bytes.writeText(offset + OFF_LAST_NAME, LEN_LAST_NAME, lastName)
        bytes.writeIntLe(offset + OFF_DATE_OF_BIRTH, dateOfBirth ?: 0)
        bytes.writeText(offset + OFF_ADDRESS_LINE1, LEN_ADDRESS_LINE1, addressLine1)
        bytes.writeText(offset + OFF_ADDRESS_LINE2, LEN_ADDRESS_LINE2, addressLine2)
        bytes.writeText(offset + OFF_TOWN, LEN_TOWN, town)
        bytes.writeText(offset + OFF_POSTCODE, LEN_POSTCODE, postcode)
        bytes.writeText(offset + OFF_COUNTRY, LEN_COUNTRY, country)
        bytes.writeLongLe(offset + OFF_COMPANY_ID, (companyId ?: 0uL).toLong())
        bytes.writeLongLe(offset + OFF_AVAILABILITY, availability.toLong())
        bytes.writeIntLe(offset + OFF_DISTINCT_STAFF_PER_DAY, distinctStaffPerDay ?: 0)
        bytes.writeIntLe(offset + OFF_STAFF_CALL_PER_DAY, staffCallPerDay ?: 0)
        bytes.writeIntLe(offset + OFF_BREAK_MINS, breakMins ?: 0)
        bytes.writeIntLe(offset + OFF_BREAK_REQUIRED_AFTER_MINS, breakRequiredAfterMins ?: 0)
        bytes[offset + OFF_GENDER] = (gender ?: 0u).toByte()
        bytes[offset + OFF_TRANSPORT] = (transport ?: 0u).toByte()
        bytes.writeText(offset + OFF_REASON, LEN_REASON, reason)
        bytes.writeLongLe(offset + OFF_CREATED_BY, createdBy.toLong())
        bytes.writeLongLe(offset + OFF_UPDATED_BY, updatedBy.toLong())
        bytes.writeLongLe(offset + OFF_CREATED_AT, createdAt)
        bytes.writeLongLe(offset + OFF_UPDATED_AT, updatedAt)
        bytes.writeText(offset + OFF_USERNAME, LEN_USERNAME, username)
        bytes.writeText(offset + OFF_PASSWORD, LEN_PASSWORD, password)
    }
}
