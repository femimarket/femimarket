package market.femi.ui

import market.femi.Ffi

actual suspend fun hclToAst(text: String): String = Ffi.hclToAst(text)
