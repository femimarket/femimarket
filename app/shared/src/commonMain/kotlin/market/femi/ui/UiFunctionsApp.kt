package market.femi.ui


fun UiScope.functionBackCount(): Any? = run.state.nav.backStack.size.toDouble()

fun UiScope.functionApiUrl(): Any? = run.state.apiUrl

// uuid(): a new random UUID as text, "3f9c2e1a-7b4d-4c8e-9a1f-5d2e8b6c0a47" (Kotlin's Uuid.random).
@OptIn(kotlin.uuid.ExperimentalUuidApi::class)
fun UiScope.functionUuid(): Any? = kotlin.uuid.Uuid.random().toString()
