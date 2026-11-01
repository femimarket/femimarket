//package market.femi.chat
//
//import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
//import androidx.compose.material3.MaterialShapes
//import io.ktor.client.request.get
//import io.ktor.client.statement.bodyAsText
//import io.ktor.http.ContentType
//import io.ktor.http.contentType
//import io.ktor.http.isSuccess
//import market.femi.State
//import market.femi.models.ChatListReplyRef
//import market.femi.services.ChatService
//
//const val CHAT_FIELD = "\u001F"
//const val CHAT_COMMENT = "\u001E"
//
//@OptIn(ExperimentalMaterial3ExpressiveApi::class)
//val CHAT_SHAPES = listOf(
//    MaterialShapes.Cookie9Sided,
//    MaterialShapes.Circle,
//    MaterialShapes.Clover4Leaf,
//    MaterialShapes.Sunny,
//    MaterialShapes.Cookie6Sided,
//    MaterialShapes.Arch,
//    MaterialShapes.SoftBurst,
//    MaterialShapes.Pill,
//)
//
//suspend fun chatComments(state: State, namespace: String, replies: ChatListReplyRef, postId: ULong): List<Pair<ULong, List<String>>> {
//    val comments = ArrayList<Pair<ULong, List<String>>>()
//    for (index in 0 until replies.size) {
//        if (replies.postId(index) != postId) continue
//        val response = state.http.client.get("${state.kv.apiUrl}/$namespace/${replies.assetId(index)}.txt")
//        if (!response.status.isSuccess() || response.contentType()?.match(ContentType.Text.Plain) != true) error("reply ${replies.id(index)} has no text file: ${response.status}")
//        for (comment in response.bodyAsText().removeSuffix(CHAT_COMMENT).split(CHAT_COMMENT)) {
//            if (comment.isEmpty()) continue
//            val fields = comment.split(CHAT_FIELD)
//            if (fields.size != 14) error("a comment of reply ${replies.id(index)} has ${fields.size} fields, not 14")
//            comments.add(replies.userId(index) to fields)
//        }
//    }
//    comments.sortBy { it.second[0].toLong() }
//    return comments
//}
//
//suspend fun chatRead(state: State, namespace: String, postId: Long, timestamp: ULong) {
//    val me = state.userListId.id().toLong()
//    val reads = state.chat.listRead(namespace = namespace, userId = me, postId = postId, ops = ChatService.ListRead.OPS_USER_ID_EQ or ChatService.ListRead.OPS_POST_ID_EQ)
//    if (reads.size == 0) {
//        state.chat.createListRead(namespace = namespace, userId = me, postId = postId, timestamp = timestamp)
//    } else {
//        state.chat.patchListReadTimestamp(namespace = namespace, id = reads.id(0).toLong(), timestamp = timestamp)
//    }
//}
//
//interface AppChatThread
//