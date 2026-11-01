//package market.femi.music.song
//
//import androidx.compose.foundation.layout.Arrangement
//import androidx.compose.foundation.layout.Column
//import androidx.compose.foundation.layout.Row
//import androidx.compose.foundation.layout.fillMaxSize
//import androidx.compose.foundation.layout.fillMaxWidth
//import androidx.compose.foundation.layout.padding
//import androidx.compose.foundation.layout.widthIn
//import androidx.compose.foundation.layout.wrapContentWidth
//import androidx.compose.foundation.rememberScrollState
//import androidx.compose.foundation.verticalScroll
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.automirrored.filled.ArrowBack
//import androidx.compose.material3.Button
//import androidx.compose.material3.ExperimentalMaterial3Api
//import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
//import androidx.compose.material3.Icon
//import androidx.compose.material3.IconButton
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.material3.OutlinedButton
//import androidx.compose.material3.Scaffold
//import androidx.compose.material3.Text
//import androidx.compose.material3.TopAppBar
//import androidx.compose.material3.TopAppBarDefaults
//import androidx.compose.runtime.Composable
//import androidx.compose.ui.Alignment
//import androidx.compose.ui.Modifier
//import androidx.compose.ui.text.style.TextOverflow
//import androidx.compose.ui.unit.dp
//import androidx.window.core.layout.WindowSizeClass
//import market.femi.State
//
//@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
//@Composable
//fun ExtraProject(state: State, songId: Long) {
//    Scaffold(
//        topBar = {
//            TopAppBar(
//                title = { Text("Song $songId project - ExtraProject.kt", maxLines = 1, overflow = TextOverflow.Ellipsis) },
//                subtitle = { Text("Extraction process") },
//                navigationIcon = {
//                    IconButton(onClick = { state.nav.goBack() }) {
//                        Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back")
//                    }
//                },
//                colors = TopAppBarDefaults.topAppBarColors(
//                    containerColor = MaterialTheme.colorScheme.primaryContainer,
//                    titleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
//                ),
//            )
//        },
//    ) { padding ->
//        Column(
//            modifier = Modifier
//                .fillMaxSize()
//                .padding(padding)
//                .verticalScroll(rememberScrollState())
//                .wrapContentWidth(Alignment.CenterHorizontally)
//                .widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp)
//                .fillMaxWidth()
//                .padding(24.dp),
//            verticalArrangement = Arrangement.spacedBy(24.dp),
//        ) {
//            Text(
//                text = "Extract the project from song $songId?",
//                style = MaterialTheme.typography.headlineMedium,
//            )
//            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
//                Button(
//                    onClick = {},
//                    enabled = false,
//                ) { Text("Extract") }
//                OutlinedButton(
//                    onClick = { /* state.nav.openMusicSongs() */ },
//                ) { Text("Skip") }
//            }
//        }
//    }
//}
//