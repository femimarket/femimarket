//package market.femi.splashdemo
//
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.filled.Apps
//import androidx.compose.material.icons.filled.Description
//import androidx.compose.material.icons.filled.Event
//import androidx.compose.material.icons.filled.Folder
//import androidx.compose.material.icons.filled.Insights
//import androidx.compose.material.icons.filled.Inventory
//import androidx.compose.material.icons.filled.Mail
//import androidx.compose.material.icons.filled.MusicNote
//import androidx.compose.material.icons.filled.Schedule
//import androidx.compose.material.icons.filled.Star
//import androidx.compose.material.icons.filled.VolunteerActivism
//import androidx.compose.material.icons.filled.Work
//import androidx.compose.ui.graphics.Color
//
//val splashDemoWords = listOf("Alpha", "Bravo", "Charlie", "Delta", "Echo", "Foxtrot", "Golf", "Hotel", "India", "Juliett", "Kilo", "Lima", "Mike", "November", "Oscar", "Papa", "Quebec", "Romeo", "Sierra", "Tango", "Uniform", "Victor", "Whiskey", "Xray", "Yankee", "Zulu")
//val splashDemoPalette = listOf(Color(0xFF5E35B1), Color(0xFF1E88E5), Color(0xFF43A047), Color(0xFFE53935), Color(0xFF6D4C41), Color(0xFF3949AB), Color(0xFFD81B60), Color(0xFF00838F))
//val splashDemoIcons = listOf(Icons.Filled.Apps, Icons.Filled.Folder, Icons.Filled.Star, Icons.Filled.Description, Icons.Filled.Inventory, Icons.Filled.Insights, Icons.Filled.Event, Icons.Filled.Mail)
//
//val splashDemoNames = listOf("Homecare", "Timesheet", "Music", "Care work") + splashDemoWords.flatMap { listOf("$it 1", "$it 2") }.map { if (it == "Zulu 2") "Zulu with a long name" else it }
//val splashDemoAppIcons = listOf(Icons.Filled.VolunteerActivism, Icons.Filled.Schedule, Icons.Filled.MusicNote, Icons.Filled.Work) + (0 until 52).map { splashDemoIcons[it % splashDemoIcons.size] }
//val splashDemoColors = listOf(Color(0xFF00897B), Color(0xFFEF6C00), Color(0xFF8E24AA), Color(0xFF1565C0)) + (0 until 52).map { splashDemoPalette[it % splashDemoPalette.size] }
//val splashDemoKeywords = listOf(listOf("rota", "shift", "clock in", "clock out", "chat", "care"), listOf("hours", "pay", "timesheet"), listOf("songs", "lyrics"), listOf("jobs", "vacancies")) + (0 until 52).map { emptyList<String>() }
//val splashDemoBadges = listOf(2, 0, 0, 0) + (0 until 52).map { 0 }
//
//val splashDemoCarerApps = listOf(0, 1)
//val splashDemoCarerRecent = listOf(0, 1)
//val splashDemoManagerApps = splashDemoNames.indices.toList()
//val splashDemoManagerRecent = listOf(0, 3, 1, 2)
//
//fun splashDemoOrder(apps: List<Int>): List<Int> = apps.sortedBy { index -> splashDemoNames[index].lowercase().replace(Regex("\\d+")) { it.value.padStart(4, '0') } }
//
//fun splashDemoMatches(query: String, apps: List<Int>): List<Int> {
//    val wanted = query.trim().lowercase()
//    if (wanted.isEmpty()) return splashDemoOrder(apps)
//    return splashDemoOrder(apps).filter { index ->
//        val name = splashDemoNames[index].lowercase()
//        name.contains(wanted) ||
//            splashDemoKeywords[index].any { it.startsWith(wanted) || wanted.startsWith(it) } ||
//            (wanted.length >= 4 && name.split(' ').any { splashDemoDistance(it, wanted) <= 1 })
//    }
//}
//
//fun splashDemoDistance(a: String, b: String): Int {
//    val previous = IntArray(b.length + 1) { it }
//    val current = IntArray(b.length + 1)
//    for (i in 1..a.length) {
//        current[0] = i
//        for (j in 1..b.length) current[j] = minOf(previous[j] + 1, current[j - 1] + 1, previous[j - 1] + if (a[i - 1] == b[j - 1]) 0 else 1)
//        current.copyInto(previous)
//    }
//    return previous[b.length]
//}
//