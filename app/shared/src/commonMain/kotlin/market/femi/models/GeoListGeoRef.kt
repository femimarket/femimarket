package market.femi.models

private const val OFF_ID = 0
private const val OFF_KIND = 8
private const val OFF_POSTCODE = 9
private const val OFF_COUNTRY = 19
private const val OFF_LAT = 24
private const val OFF_LONG = 32

private const val LEN_POSTCODE = 10
private const val LEN_COUNTRY = 2

const val GEO_LIST_GEO_RECORD_STRIDE = 40

@JvmInline
value class GeoListGeoRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / GEO_LIST_GEO_RECORD_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * GEO_LIST_GEO_RECORD_STRIDE
    }

    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()

    fun kind(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_KIND].toUByte()

    fun postcode(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_POSTCODE, LEN_POSTCODE)

    fun country(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_COUNTRY, LEN_COUNTRY)

    fun lat(index: Int = 0, baseOffset: Int = 0): Double = Double.fromBits(bytes.readLongLe(offsetOf(index, baseOffset) + OFF_LAT))

    fun long(index: Int = 0, baseOffset: Int = 0): Double = Double.fromBits(bytes.readLongLe(offsetOf(index, baseOffset) + OFF_LONG))

    fun write(
        index: Int = 0,
        baseOffset: Int = 0,
        id: ULong = id(index, baseOffset),
        postcode: String = postcode(index, baseOffset),
        country: String = country(index, baseOffset),
        lat: Double = lat(index, baseOffset),
        long: Double = long(index, baseOffset),
    ) {
        val offset = offsetOf(index, baseOffset)
        bytes.writeLongLe(offset + OFF_ID, id.toLong())
        bytes.writeText(offset + OFF_POSTCODE, LEN_POSTCODE, postcode)
        bytes.writeText(offset + OFF_COUNTRY, LEN_COUNTRY, country)
        bytes.writeLongLe(offset + OFF_LAT, lat.toRawBits())
        bytes.writeLongLe(offset + OFF_LONG, long.toRawBits())
    }
}
