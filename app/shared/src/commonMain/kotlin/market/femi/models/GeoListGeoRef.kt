package market.femi.models

private const val OFF_COUNTRY = 0
private const val OFF_ID = 2
private const val OFF_LAT = 16
private const val OFF_LONG = 24

private const val LEN_COUNTRY = 2
private const val LEN_ID = 10

const val GEO_LIST_GEO_RECORD_STRIDE = 32

@JvmInline
value class GeoListGeoRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / GEO_LIST_GEO_RECORD_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * GEO_LIST_GEO_RECORD_STRIDE
    }

    fun country(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_COUNTRY, LEN_COUNTRY)

    fun id(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_ID, LEN_ID)

    fun lat(index: Int = 0, baseOffset: Int = 0): Double = Double.fromBits(bytes.readLongLe(offsetOf(index, baseOffset) + OFF_LAT))

    fun long(index: Int = 0, baseOffset: Int = 0): Double = Double.fromBits(bytes.readLongLe(offsetOf(index, baseOffset) + OFF_LONG))

    fun write(
        index: Int = 0,
        baseOffset: Int = 0,
        country: String = country(index, baseOffset),
        id: String = id(index, baseOffset),
        lat: Double = lat(index, baseOffset),
        long: Double = long(index, baseOffset),
    ) {
        val offset = offsetOf(index, baseOffset)
        bytes.writeText(offset + OFF_COUNTRY, LEN_COUNTRY, country)
        bytes.writeText(offset + OFF_ID, LEN_ID, id)
        bytes.writeLongLe(offset + OFF_LAT, lat.toRawBits())
        bytes.writeLongLe(offset + OFF_LONG, long.toRawBits())
    }
}
