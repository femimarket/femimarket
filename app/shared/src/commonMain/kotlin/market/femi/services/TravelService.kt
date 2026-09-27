package market.femi.services

import io.ktor.client.request.post
import io.ktor.client.request.setBody
import io.ktor.client.statement.readRawBytes
import io.ktor.http.ContentType
import io.ktor.http.contentType
import io.ktor.http.isSuccess
import market.femi.models.TravelRef
import market.femi.models.TravelComputeJourneyRef

interface TravelService {
    }

fun createRealTravelService(kv: KvService, http: HttpService): TravelService = RealTravelService(kv, http)

class RealTravelService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealTravelService"),
    private val url: String = "${kv.apiUrl}/api/travel",
) : TravelService {

    }
