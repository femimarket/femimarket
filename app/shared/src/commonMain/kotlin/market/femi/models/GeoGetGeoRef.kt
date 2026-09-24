package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_COUNTRY = 0
private const val OFF_ID = 2

private const val LEN_COUNTRY = 2
private const val LEN_ID = 10

const val GEO_GET_GEO_STRIDE = 12

@JvmInline
value class GeoGetGeoRef(val bytes: ByteArray) {

    companion object {
        operator fun invoke(): GeoGetGeoRef = GeoGetGeoRef(ByteArray(GEO_GET_GEO_STRIDE))
    }

    val country: String get() = bytes.text(OFF_COUNTRY, LEN_COUNTRY)

    val id: String get() = bytes.text(OFF_ID, LEN_ID)

    fun populate(country: String, id: String) {
        bytes.writeText(OFF_COUNTRY, LEN_COUNTRY, country)
        bytes.writeText(OFF_ID, LEN_ID, id)
    }
}
