package market.femi.services

import io.ktor.client.request.get
import io.ktor.client.statement.readRawBytes
import io.ktor.http.isSuccess
import market.femi.models.HistoryLogRef

interface HistoryService {
    suspend fun log(): HistoryLogRef
}

fun createRealHistoryService(kv: KvService, http: HttpService): HistoryService = RealHistoryService(kv, http)

class RealHistoryService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealHistoryService"),
    private val url: String = "${kv.apiUrl}/api/history",
) : HistoryService {

    override suspend fun log(): HistoryLogRef {
        val response = http.client.get("$url/log")
        if (!response.status.isSuccess()) {
            log.e { "[log] ${response.status}" }
            error("[log] ${response.status}")
        }
        return HistoryLogRef(response.readRawBytes())
    }
}
