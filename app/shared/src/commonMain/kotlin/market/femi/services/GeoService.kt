package market.femi.services

import io.ktor.client.request.get
import io.ktor.client.request.post
import io.ktor.client.request.setBody
import io.ktor.client.statement.readRawBytes
import io.ktor.http.ContentType
import io.ktor.http.contentType
import io.ktor.http.isSuccess
import market.femi.models.GeoListGeoRef
import market.femi.models.GeoGetGeoRef

interface GeoService {
    suspend fun getGeo(country: String, id: String): GeoListGeoRef
    suspend fun listGeo(): GeoListGeoRef
}

fun createRealGeoService(kv: KvService, http: HttpService): GeoService = RealGeoService(kv, http)

class RealGeoService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealGeoService"),
    private val url: String = "${kv.apiUrl}/api/geo",
) : GeoService {

    override suspend fun getGeo(country: String, id: String): GeoListGeoRef {
        val response = http.client.post("$url/get-geo") {
            contentType(ContentType.Application.OctetStream)
            setBody(GeoGetGeoRef().apply { populate(country, id) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[getGeo] ${response.status}" }
            error("[getGeo] ${response.status}")
        }
        return GeoListGeoRef(response.readRawBytes())
    }

    override suspend fun listGeo(): GeoListGeoRef {
        val response = http.client.get("$url/list-geo")
        if (!response.status.isSuccess()) {
            log.e { "[listGeo] ${response.status}" }
            error("[listGeo] ${response.status}")
        }
        return GeoListGeoRef(response.readRawBytes())
    }
}
