//package market.femi.splashdemo
//
//import androidx.compose.animation.AnimatedContent
//import androidx.compose.animation.AnimatedVisibilityScope
//import androidx.compose.animation.ExperimentalSharedTransitionApi
//import androidx.compose.animation.SharedTransitionLayout
//import androidx.compose.animation.SharedTransitionScope
//import androidx.compose.animation.core.tween
//import androidx.compose.animation.fadeIn
//import androidx.compose.animation.fadeOut
//import androidx.compose.animation.togetherWith
//import androidx.compose.foundation.background
//import androidx.compose.foundation.clickable
//import androidx.compose.foundation.layout.Arrangement
//import androidx.compose.foundation.layout.Box
//import androidx.compose.foundation.layout.BoxWithConstraints
//import androidx.compose.foundation.layout.Column
//import androidx.compose.foundation.layout.Row
//import androidx.compose.foundation.layout.fillMaxHeight
//import androidx.compose.foundation.layout.fillMaxSize
//import androidx.compose.foundation.layout.fillMaxWidth
//import androidx.compose.foundation.layout.padding
//import androidx.compose.foundation.layout.size
//import androidx.compose.foundation.layout.width
//import androidx.compose.foundation.layout.widthIn
//import androidx.compose.foundation.layout.wrapContentWidth
//import androidx.compose.foundation.lazy.LazyColumn
//import androidx.compose.foundation.lazy.grid.GridCells
//import androidx.compose.foundation.lazy.grid.GridItemSpan
//import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
//import androidx.compose.foundation.lazy.grid.rememberLazyGridState
//import androidx.compose.foundation.shape.CircleShape
//import androidx.compose.foundation.text.input.clearText
//import androidx.compose.foundation.text.input.rememberTextFieldState
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.automirrored.filled.ArrowBack
//import androidx.compose.material.icons.filled.Clear
//import androidx.compose.material.icons.filled.Search
//import androidx.compose.material3.Badge
//import androidx.compose.material3.BadgedBox
//import androidx.compose.material3.ExperimentalMaterial3Api
//import androidx.compose.material3.HorizontalDivider
//import androidx.compose.material3.Icon
//import androidx.compose.material3.IconButton
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.material3.SearchBarDefaults
//import androidx.compose.material3.AppBarWithSearch
//import androidx.compose.material3.ExpandedDockedSearchBar
//import androidx.compose.material3.ListItem
//import androidx.compose.material3.ListItemDefaults
//import androidx.compose.material3.SearchBarValue
//import androidx.compose.material3.rememberSearchBarState
//import androidx.compose.material3.Scaffold
//import androidx.compose.material3.Text
//import androidx.compose.material3.TopAppBar
//import androidx.compose.material3.TopAppBarDefaults
//import androidx.compose.runtime.Composable
//import androidx.compose.runtime.LaunchedEffect
//import androidx.compose.runtime.getValue
//import androidx.compose.runtime.mutableStateOf
//import androidx.compose.runtime.remember
//import androidx.compose.runtime.rememberCoroutineScope
//import androidx.compose.runtime.setValue
//import androidx.compose.runtime.snapshotFlow
//import androidx.compose.ui.Alignment
//import androidx.compose.ui.Modifier
//import androidx.compose.ui.draw.clip
//import androidx.compose.ui.graphics.Color
//import androidx.compose.ui.semantics.contentDescription
//import androidx.compose.ui.semantics.selected
//import androidx.compose.ui.semantics.semantics
//import androidx.compose.ui.text.font.FontWeight
//import androidx.compose.ui.text.style.TextAlign
//import androidx.compose.ui.text.style.TextOverflow
//import androidx.compose.ui.unit.dp
//import androidx.compose.ui.unit.sp
//import kotlinx.coroutines.launch
//
//@OptIn(ExperimentalMaterial3Api::class, ExperimentalSharedTransitionApi::class)
//@Composable
//fun SplashImproved(apps: List<Int>, startRecent: List<Int>) {
//    val textFieldState = rememberTextFieldState()
//    val searchBarState = rememberSearchBarState()
//    val query = textFieldState.text.toString()
//    var recent by remember { mutableStateOf(startRecent) }
//    var openedKey by remember { mutableStateOf("") }
//    var highlighted by remember { mutableStateOf(splashDemoNames[splashDemoOrder(apps).first()].first()) }
//    val grid = rememberLazyGridState()
//    val scope = rememberCoroutineScope()
//    SharedTransitionLayout {
//        AnimatedContent(targetState = openedKey, transitionSpec = { fadeIn(tween(450)) togetherWith fadeOut(tween(450)) }) { key ->
//            if (key.isEmpty()) {
//                Scaffold(
//                    topBar = {
//                        val inputField = @Composable {
//                            SearchBarDefaults.InputField(
//                                textFieldState = textFieldState,
//                                searchBarState = searchBarState,
//                                onSearch = { scope.launch { searchBarState.animateToCollapsed() } },
//                                placeholder = { Text("Search apps") },
//                                leadingIcon = {
//                                    if (searchBarState.currentValue == SearchBarValue.Expanded) {
//                                        IconButton(onClick = { scope.launch { searchBarState.animateToCollapsed() } }) { Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Close search") }
//                                    } else {
//                                        Icon(Icons.Filled.Search, contentDescription = null)
//                                    }
//                                },
//                                trailingIcon = {
//                                    if (query.isNotEmpty()) {
//                                        IconButton(onClick = { textFieldState.clearText() }) { Icon(Icons.Filled.Clear, contentDescription = "Clear search") }
//                                    }
//                                },
//                            )
//                        }
//                        AppBarWithSearch(state = searchBarState, inputField = inputField)
//                        ExpandedDockedSearchBar(state = searchBarState, inputField = inputField) {
//                            if (splashDemoMatches(query, apps).isEmpty()) {
//                                ListItem(headlineContent = { Text("No apps match \"$query\"") }, colors = ListItemDefaults.colors(containerColor = Color.Transparent))
//                            }
//                            LazyColumn {
//                                items(splashDemoMatches(query, apps).size) { position ->
//                                    ListItem(
//                                        headlineContent = { Text(splashDemoNames[splashDemoMatches(query, apps)[position]]) },
//                                        leadingContent = {
//                                            Box(modifier = Modifier.size(40.dp).clip(MaterialTheme.shapes.medium).background(splashDemoColors[splashDemoMatches(query, apps)[position]]), contentAlignment = Alignment.Center) {
//                                                Icon(splashDemoAppIcons[splashDemoMatches(query, apps)[position]], contentDescription = null, tint = Color.White)
//                                            }
//                                        },
//                                        colors = ListItemDefaults.colors(containerColor = Color.Transparent),
//                                        modifier = Modifier
//                                            .clickable(onClickLabel = "Open ${splashDemoNames[splashDemoMatches(query, apps)[position]]}") {
//                                                openedKey = "grid-${splashDemoMatches(query, apps)[position]}"
//                                                recent = listOf(splashDemoMatches(query, apps)[position]) + recent.filter { it != splashDemoMatches(query, apps)[position] }.take(3)
//                                                scope.launch { searchBarState.animateToCollapsed() }
//                                            }
//                                            .semantics { contentDescription = "Search result ${splashDemoNames[splashDemoMatches(query, apps)[position]]}" },
//                                    )
//                                }
//                            }
//                        }
//                    },
//                ) { padding ->
//                    LaunchedEffect(grid) {
//                        snapshotFlow { grid.layoutInfo.visibleItemsInfo.first { it.offset.y >= 0 }.index }.collect { index ->
//                            if (grid.isScrollInProgress) highlighted = splashDemoNames[splashDemoOrder(apps)[(index - recent.size - 2).coerceIn(0, apps.size - 1)]].first()
//                        }
//                    }
//                    Column(modifier = Modifier.fillMaxSize().padding(padding).wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = 760.dp).padding(horizontal = 16.dp)) {
//                        Row(modifier = Modifier.fillMaxSize()) {
//                            LazyVerticalGrid(
//                                columns = GridCells.Adaptive(88.dp),
//                                state = grid,
//                                modifier = Modifier.weight(1f).fillMaxHeight(),
//                                verticalArrangement = Arrangement.spacedBy(16.dp),
//                                horizontalArrangement = Arrangement.spacedBy(4.dp),
//                            ) {
//                                if (apps.size > 4) {
//                                    item(span = { GridItemSpan(maxLineSpan) }) {
//                                        Text("Recent", style = MaterialTheme.typography.titleSmall, color = MaterialTheme.colorScheme.primary)
//                                    }
//                                    items(recent.size) { position ->
//                                        SplashDemoTile(recent[position], "recent-${recent[position]}", this@SharedTransitionLayout, this@AnimatedContent) {
//                                            openedKey = "recent-${recent[position]}"
//                                            recent = listOf(recent[position]) + recent.filter { it != recent[position] }
//                                        }
//                                    }
//                                    item(span = { GridItemSpan(maxLineSpan) }) {
//                                        HorizontalDivider(modifier = Modifier.padding(vertical = 4.dp))
//                                    }
//                                }
//                                items(splashDemoOrder(apps).size) { position ->
//                                    SplashDemoTile(splashDemoOrder(apps)[position], "grid-${splashDemoOrder(apps)[position]}", this@SharedTransitionLayout, this@AnimatedContent) {
//                                        openedKey = "grid-${splashDemoOrder(apps)[position]}"
//                                        recent = listOf(splashDemoOrder(apps)[position]) + recent.filter { it != splashDemoOrder(apps)[position] }.take(3)
//                                    }
//                                }
//                            }
//                            if (apps.size > 20) {
//                                BoxWithConstraints(modifier = Modifier.fillMaxHeight().padding(start = 8.dp, bottom = 16.dp)) {
//                                    Column(
//                                        modifier = Modifier.fillMaxHeight().width(32.dp).clip(CircleShape).background(MaterialTheme.colorScheme.surfaceContainerHigh).padding(vertical = 8.dp),
//                                        horizontalAlignment = Alignment.CenterHorizontally,
//                                    ) {
//                                        for (letter in splashDemoOrder(apps).map { splashDemoNames[it].first() }.distinct()) {
//                                            Box(
//                                                modifier = Modifier.weight(1f).fillMaxWidth()
//                                                    .clickable(onClickLabel = "Jump to $letter") {
//                                                        highlighted = letter
//                                                        scope.launch { grid.scrollToItem(recent.size + 2 + splashDemoOrder(apps).indexOfFirst { splashDemoNames[it].first() == letter }) }
//                                                    }
//                                                    .semantics { selected = letter == highlighted },
//                                                contentAlignment = Alignment.Center,
//                                            ) {
//                                                Box(
//                                                    modifier = Modifier.size(((this@BoxWithConstraints.maxHeight.value - 16f) / splashDemoOrder(apps).map { splashDemoNames[it].first() }.distinct().size).coerceIn(14f, 26f).dp)
//                                                        .clip(CircleShape).background(if (letter == highlighted) MaterialTheme.colorScheme.primary else Color.Transparent),
//                                                    contentAlignment = Alignment.Center,
//                                                ) {
//                                                    Text(
//                                                        "$letter",
//                                                        fontSize = ((this@BoxWithConstraints.maxHeight.value - 16f) / splashDemoOrder(apps).map { splashDemoNames[it].first() }.distinct().size * 0.5f).coerceIn(9f, 13f).sp,
//                                                        fontWeight = if (letter == highlighted) FontWeight.Bold else FontWeight.Medium,
//                                                        color = if (letter == highlighted) MaterialTheme.colorScheme.onPrimary else MaterialTheme.colorScheme.onSurfaceVariant,
//                                                    )
//                                                }
//                                            }
//                                        }
//                                    }
//                                }
//                            }
//                        }
//                    }
//                }
//            } else {
//                Scaffold(
//                    modifier = Modifier.fillMaxSize().sharedBounds(
//                        rememberSharedContentState(key),
//                        this@AnimatedContent,
//                        boundsTransform = { _, _ -> tween(450) },
//                        clipInOverlayDuringTransition = OverlayClip(MaterialTheme.shapes.large),
//                    ),
//                    topBar = {
//                        TopAppBar(
//                            title = { Text(splashDemoNames[key.substringAfter('-').toInt()]) },
//                            navigationIcon = { IconButton(onClick = { openedKey = "" }) { Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back") } },
//                            colors = TopAppBarDefaults.topAppBarColors(containerColor = splashDemoColors[key.substringAfter('-').toInt()], titleContentColor = Color.White, navigationIconContentColor = Color.White),
//                        )
//                    },
//                ) { padding ->
//                    Box(modifier = Modifier.fillMaxSize().padding(padding), contentAlignment = Alignment.Center) {
//                        Icon(splashDemoAppIcons[key.substringAfter('-').toInt()], contentDescription = null, modifier = Modifier.size(120.dp), tint = splashDemoColors[key.substringAfter('-').toInt()])
//                    }
//                }
//            }
//        }
//    }
//}
//
//@OptIn(ExperimentalSharedTransitionApi::class)
//@Composable
//fun SplashDemoTile(index: Int, key: String, sharedTransitionScope: SharedTransitionScope, animatedVisibilityScope: AnimatedVisibilityScope, onClick: () -> Unit) {
//    Column(
//        horizontalAlignment = Alignment.CenterHorizontally,
//        verticalArrangement = Arrangement.spacedBy(6.dp),
//        modifier = Modifier.clip(MaterialTheme.shapes.medium).clickable(onClick = onClick).padding(vertical = 4.dp)
//            .semantics(mergeDescendants = true) { contentDescription = if (splashDemoBadges[index] > 0) "${splashDemoNames[index]}, ${splashDemoBadges[index]} new" else splashDemoNames[index] },
//    ) {
//        BadgedBox(badge = { if (splashDemoBadges[index] > 0) Badge { Text("${splashDemoBadges[index]}") } }) {
//            Box(
//                modifier = with(sharedTransitionScope) {
//                    Modifier.sharedBounds(sharedTransitionScope.rememberSharedContentState(key), animatedVisibilityScope, boundsTransform = { _, _ -> tween(450) })
//                        .size(60.dp).clip(MaterialTheme.shapes.large).background(splashDemoColors[index])
//                },
//                contentAlignment = Alignment.Center,
//            ) {
//                Icon(splashDemoAppIcons[index], contentDescription = null, modifier = Modifier.size(28.dp), tint = Color.White)
//            }
//        }
//        Text(splashDemoNames[index], style = MaterialTheme.typography.labelMedium, maxLines = 2, overflow = TextOverflow.Ellipsis, textAlign = TextAlign.Center)
//    }
//}
//