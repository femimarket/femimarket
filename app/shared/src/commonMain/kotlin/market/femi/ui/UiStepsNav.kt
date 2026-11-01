package market.femi.ui

import io.github.vinceglb.filekit.FileKit
import io.github.vinceglb.filekit.dialogs.FileKitType
import io.github.vinceglb.filekit.dialogs.openFilePicker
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
            else -> error("pick_file knows image, video and document, not $kind")
        }
    val file = FileKit.openFilePicker(type = type)
    run.values[block.literal("into")] = if (file == null) null else file.readBytes()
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
