package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_PRESENCE_MASK = 8
private const val OFF_USER_TYPE = 16
private const val OFF_FIRST_NAME = 17
private const val OFF_LAST_NAME = 33
private const val OFF_DATE_OF_BIRTH = 52
private const val OFF_ADDRESS_LINE1 = 56
private const val OFF_ADDRESS_LINE2 = 88
private const val OFF_TOWN = 120
private const val OFF_POSTCODE = 128
private const val OFF_COUNTRY = 136
private const val OFF_COMPANY_ID = 144
private const val OFF_MONDAY_MORNING = 152
private const val OFF_MONDAY_LUNCH = 153
private const val OFF_MONDAY_TEA = 154
private const val OFF_MONDAY_EVENING = 155
private const val OFF_MONDAY_NIGHT = 156
private const val OFF_TUESDAY_MORNING = 157
private const val OFF_TUESDAY_LUNCH = 158
private const val OFF_TUESDAY_TEA = 159
private const val OFF_TUESDAY_EVENING = 160
private const val OFF_TUESDAY_NIGHT = 161
private const val OFF_WEDNESDAY_MORNING = 162
private const val OFF_WEDNESDAY_LUNCH = 163
private const val OFF_WEDNESDAY_TEA = 164
private const val OFF_WEDNESDAY_EVENING = 165
private const val OFF_WEDNESDAY_NIGHT = 166
private const val OFF_THURSDAY_MORNING = 167
private const val OFF_THURSDAY_LUNCH = 168
private const val OFF_THURSDAY_TEA = 169
private const val OFF_THURSDAY_EVENING = 170
private const val OFF_THURSDAY_NIGHT = 171
private const val OFF_FRIDAY_MORNING = 172
private const val OFF_FRIDAY_LUNCH = 173
private const val OFF_FRIDAY_TEA = 174
private const val OFF_FRIDAY_EVENING = 175
private const val OFF_FRIDAY_NIGHT = 176
private const val OFF_SATURDAY_MORNING = 177
private const val OFF_SATURDAY_LUNCH = 178
private const val OFF_SATURDAY_TEA = 179
private const val OFF_SATURDAY_EVENING = 180
private const val OFF_SATURDAY_NIGHT = 181
private const val OFF_SUNDAY_MORNING = 182
private const val OFF_SUNDAY_LUNCH = 183
private const val OFF_SUNDAY_TEA = 184
private const val OFF_SUNDAY_EVENING = 185
private const val OFF_SUNDAY_NIGHT = 186
private const val OFF_DISTINCT_STAFF_PER_DAY = 188
private const val OFF_STAFF_CALL_PER_DAY = 192
private const val OFF_BREAK_MINS = 196
private const val OFF_BREAK_REQUIRED_AFTER_MINS = 200
private const val OFF_GENDER = 204
private const val OFF_TRANSPORT = 205
private const val OFF_REASON = 206
private const val OFF_CREATED_BY = 240
private const val OFF_UPDATED_BY = 248
private const val OFF_CREATED_AT = 256
private const val OFF_UPDATED_AT = 264
private const val OFF_USERNAME = 272
private const val OFF_PASSWORD = 288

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

const val USER_LIST_USER_RECORD_STRIDE = 320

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

    fun mondayMorning(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_MONDAY_MORNING].toUByte()

    fun mondayLunch(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_MONDAY_LUNCH].toUByte()

    fun mondayTea(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_MONDAY_TEA].toUByte()

    fun mondayEvening(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_MONDAY_EVENING].toUByte()

    fun mondayNight(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_MONDAY_NIGHT].toUByte()

    fun tuesdayMorning(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_TUESDAY_MORNING].toUByte()

    fun tuesdayLunch(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_TUESDAY_LUNCH].toUByte()

    fun tuesdayTea(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_TUESDAY_TEA].toUByte()

    fun tuesdayEvening(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_TUESDAY_EVENING].toUByte()

    fun tuesdayNight(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_TUESDAY_NIGHT].toUByte()

    fun wednesdayMorning(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_WEDNESDAY_MORNING].toUByte()

    fun wednesdayLunch(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_WEDNESDAY_LUNCH].toUByte()

    fun wednesdayTea(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_WEDNESDAY_TEA].toUByte()

    fun wednesdayEvening(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_WEDNESDAY_EVENING].toUByte()

    fun wednesdayNight(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_WEDNESDAY_NIGHT].toUByte()

    fun thursdayMorning(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_THURSDAY_MORNING].toUByte()

    fun thursdayLunch(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_THURSDAY_LUNCH].toUByte()

    fun thursdayTea(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_THURSDAY_TEA].toUByte()

    fun thursdayEvening(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_THURSDAY_EVENING].toUByte()

    fun thursdayNight(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_THURSDAY_NIGHT].toUByte()

    fun fridayMorning(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_FRIDAY_MORNING].toUByte()

    fun fridayLunch(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_FRIDAY_LUNCH].toUByte()

    fun fridayTea(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_FRIDAY_TEA].toUByte()

    fun fridayEvening(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_FRIDAY_EVENING].toUByte()

    fun fridayNight(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_FRIDAY_NIGHT].toUByte()

    fun saturdayMorning(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_SATURDAY_MORNING].toUByte()

    fun saturdayLunch(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_SATURDAY_LUNCH].toUByte()

    fun saturdayTea(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_SATURDAY_TEA].toUByte()

    fun saturdayEvening(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_SATURDAY_EVENING].toUByte()

    fun saturdayNight(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_SATURDAY_NIGHT].toUByte()

    fun sundayMorning(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_SUNDAY_MORNING].toUByte()

    fun sundayLunch(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_SUNDAY_LUNCH].toUByte()

    fun sundayTea(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_SUNDAY_TEA].toUByte()

    fun sundayEvening(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_SUNDAY_EVENING].toUByte()

    fun sundayNight(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_SUNDAY_NIGHT].toUByte()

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
        mondayMorning: UByte = mondayMorning(index, baseOffset),
        mondayLunch: UByte = mondayLunch(index, baseOffset),
        mondayTea: UByte = mondayTea(index, baseOffset),
        mondayEvening: UByte = mondayEvening(index, baseOffset),
        mondayNight: UByte = mondayNight(index, baseOffset),
        tuesdayMorning: UByte = tuesdayMorning(index, baseOffset),
        tuesdayLunch: UByte = tuesdayLunch(index, baseOffset),
        tuesdayTea: UByte = tuesdayTea(index, baseOffset),
        tuesdayEvening: UByte = tuesdayEvening(index, baseOffset),
        tuesdayNight: UByte = tuesdayNight(index, baseOffset),
        wednesdayMorning: UByte = wednesdayMorning(index, baseOffset),
        wednesdayLunch: UByte = wednesdayLunch(index, baseOffset),
        wednesdayTea: UByte = wednesdayTea(index, baseOffset),
        wednesdayEvening: UByte = wednesdayEvening(index, baseOffset),
        wednesdayNight: UByte = wednesdayNight(index, baseOffset),
        thursdayMorning: UByte = thursdayMorning(index, baseOffset),
        thursdayLunch: UByte = thursdayLunch(index, baseOffset),
        thursdayTea: UByte = thursdayTea(index, baseOffset),
        thursdayEvening: UByte = thursdayEvening(index, baseOffset),
        thursdayNight: UByte = thursdayNight(index, baseOffset),
        fridayMorning: UByte = fridayMorning(index, baseOffset),
        fridayLunch: UByte = fridayLunch(index, baseOffset),
        fridayTea: UByte = fridayTea(index, baseOffset),
        fridayEvening: UByte = fridayEvening(index, baseOffset),
        fridayNight: UByte = fridayNight(index, baseOffset),
        saturdayMorning: UByte = saturdayMorning(index, baseOffset),
        saturdayLunch: UByte = saturdayLunch(index, baseOffset),
        saturdayTea: UByte = saturdayTea(index, baseOffset),
        saturdayEvening: UByte = saturdayEvening(index, baseOffset),
        saturdayNight: UByte = saturdayNight(index, baseOffset),
        sundayMorning: UByte = sundayMorning(index, baseOffset),
        sundayLunch: UByte = sundayLunch(index, baseOffset),
        sundayTea: UByte = sundayTea(index, baseOffset),
        sundayEvening: UByte = sundayEvening(index, baseOffset),
        sundayNight: UByte = sundayNight(index, baseOffset),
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
        bytes[offset + OFF_MONDAY_MORNING] = mondayMorning.toByte()
        bytes[offset + OFF_MONDAY_LUNCH] = mondayLunch.toByte()
        bytes[offset + OFF_MONDAY_TEA] = mondayTea.toByte()
        bytes[offset + OFF_MONDAY_EVENING] = mondayEvening.toByte()
        bytes[offset + OFF_MONDAY_NIGHT] = mondayNight.toByte()
        bytes[offset + OFF_TUESDAY_MORNING] = tuesdayMorning.toByte()
        bytes[offset + OFF_TUESDAY_LUNCH] = tuesdayLunch.toByte()
        bytes[offset + OFF_TUESDAY_TEA] = tuesdayTea.toByte()
        bytes[offset + OFF_TUESDAY_EVENING] = tuesdayEvening.toByte()
        bytes[offset + OFF_TUESDAY_NIGHT] = tuesdayNight.toByte()
        bytes[offset + OFF_WEDNESDAY_MORNING] = wednesdayMorning.toByte()
        bytes[offset + OFF_WEDNESDAY_LUNCH] = wednesdayLunch.toByte()
        bytes[offset + OFF_WEDNESDAY_TEA] = wednesdayTea.toByte()
        bytes[offset + OFF_WEDNESDAY_EVENING] = wednesdayEvening.toByte()
        bytes[offset + OFF_WEDNESDAY_NIGHT] = wednesdayNight.toByte()
        bytes[offset + OFF_THURSDAY_MORNING] = thursdayMorning.toByte()
        bytes[offset + OFF_THURSDAY_LUNCH] = thursdayLunch.toByte()
        bytes[offset + OFF_THURSDAY_TEA] = thursdayTea.toByte()
        bytes[offset + OFF_THURSDAY_EVENING] = thursdayEvening.toByte()
        bytes[offset + OFF_THURSDAY_NIGHT] = thursdayNight.toByte()
        bytes[offset + OFF_FRIDAY_MORNING] = fridayMorning.toByte()
        bytes[offset + OFF_FRIDAY_LUNCH] = fridayLunch.toByte()
        bytes[offset + OFF_FRIDAY_TEA] = fridayTea.toByte()
        bytes[offset + OFF_FRIDAY_EVENING] = fridayEvening.toByte()
        bytes[offset + OFF_FRIDAY_NIGHT] = fridayNight.toByte()
        bytes[offset + OFF_SATURDAY_MORNING] = saturdayMorning.toByte()
        bytes[offset + OFF_SATURDAY_LUNCH] = saturdayLunch.toByte()
        bytes[offset + OFF_SATURDAY_TEA] = saturdayTea.toByte()
        bytes[offset + OFF_SATURDAY_EVENING] = saturdayEvening.toByte()
        bytes[offset + OFF_SATURDAY_NIGHT] = saturdayNight.toByte()
        bytes[offset + OFF_SUNDAY_MORNING] = sundayMorning.toByte()
        bytes[offset + OFF_SUNDAY_LUNCH] = sundayLunch.toByte()
        bytes[offset + OFF_SUNDAY_TEA] = sundayTea.toByte()
        bytes[offset + OFF_SUNDAY_EVENING] = sundayEvening.toByte()
        bytes[offset + OFF_SUNDAY_NIGHT] = sundayNight.toByte()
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
