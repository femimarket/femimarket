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
