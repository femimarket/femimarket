package market.femi.ui

import org.w3c.dom.HTMLAudioElement

// The library rounds currentTime to whole seconds; the page's own audio element has it in milliseconds.
actual fun audioPositionMs(): Long? =
    (kotlinx.browser.document.querySelector("audio") as? HTMLAudioElement)?.let { (it.currentTime * 1000).toLong() }
