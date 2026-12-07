package market.femi.ui

import io.github.vinceglb.filekit.FileKit
import io.github.vinceglb.filekit.dialogs.FileKitType
import io.github.vinceglb.filekit.dialogs.openFilePicker
import io.github.vinceglb.filekit.name
import io.github.vinceglb.filekit.readBytes
import io.ktor.client.request.get
import kotlin.math.roundToInt
import kotlinx.datetime.number
import kotlinx.datetime.plus

suspend fun UiScope.stepNavigate(block: UiBlock) {
    navigate(block)
}

suspend fun UiScope.stepBack() {
    run.state.nav.goBack()
}

suspend fun UiScope.stepReopen() {
    run.keep()
    uiReopens.intValue += 1
}

// reload: a page's file is read again and shown in place of the tree the page had, wherever that page is open.
// `screen` names the page; with none it is the page on top, whichever page runs the step. Every route kept in the
// router for that file gets the new text, so the page is never opened from an older one, and each one whose screen is
// shown goes on with it at once: every value it holds is kept as it is, a record the new text has is read, and a state
// the page did not have is made with its own value. The new text's load is not run: the page goes on from where it is.
// A page open nowhere is left alone: its file is read when it is opened.
suspend fun UiScope.stepReload(block: UiBlock) {
    val nav = run.state.nav
    val top = nav.route
    val named = if (block.attr("screen") != null) text(eval(block.required("screen"))) else if (top != null) top.name else return
    // The page named nothing is chat.hcl (fetchPage), so that name and "chat" are one file.
    var screen: UiBlock? = null
    for (route in nav.pages.keys.toList()) if (route is UiRoute && (if (route.name.isEmpty()) "chat" else route.name) == (if (named.isEmpty()) "chat" else named)) {
        val read = screen ?: nav.fetchPage(named)
        if (read.kind != "screen") error("the file of $named does not hold a screen")
        screen = read
        nav.pages[route] = read
        val open = nav.runs[route]
        if (open != null && open.tree != null) {
            for (declared in read.blocks("record")) open.records[declared.label] = uiRecord(declared)
            for (kept in read.blocks("state")) if (!open.values.containsKey(kept.label)) open.values[kept.label] = open.scope.eval(kept.required("value"))
            open.applySeed(read)
            open.tree = read
        }
    }
}

suspend fun UiScope.stepOpenUri(block: UiBlock) {
    run.uriHandler.openUri(text(eval(block.required("url"))))
}

suspend fun UiScope.stepPickFile(block: UiBlock) {
    val kind = block.literal("type")
    val type =
        when (kind) {
            "image" -> FileKitType.Image
            "video" -> FileKitType.Video
            "document" -> FileKitType.File("pdf")
            "audio" -> FileKitType.File("mp3", "m4a", "wav", "ogg", "flac", "aac")
            else -> error("pick_file knows image, video, document and audio, not $kind")
        }
    val file = FileKit.openFilePicker(type = type)
    // file_into: the picked file itself, for http.file to copy a piece at a time; into: its bytes, read whole.
    if (block.attr("file_into") != null) run.values[block.literal("file_into")] = file
    if (block.attr("into") != null) run.values[block.literal("into")] = if (file == null) null else file.readBytes()
    // name_into: the picked file's own name, as it was on the phone.
    if (block.attr("name_into") != null) run.values[block.literal("name_into")] = if (file == null) "" else file.name
}

suspend fun UiScope.stepScrollTo(block: UiBlock) {
    val list = block.attr("list")
    if (list == null)
        run.scroll(block.literal("scroll"))
            .scrollTo(
                (number(eval(block.required("offset"))) * run.density).roundToInt(),
            )
    else
        run.list(text(eval(list)))
            .animateScrollToItem(number(eval(block.required("index"))).toInt())
}
