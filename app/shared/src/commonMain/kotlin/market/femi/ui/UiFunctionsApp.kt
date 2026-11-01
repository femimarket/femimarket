package market.femi.ui


fun UiScope.functionBackCount(): Any? = run.state.nav.backStack.size.toDouble()

fun UiScope.functionApiUrl(): Any? = run.state.apiUrl

fun UiScope.functionBasicUsername(args: List<Any?>): Any? = run.state.http.basicUsername(text(args.single()))
