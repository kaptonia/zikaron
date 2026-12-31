package com.kaptonia.zikaron.app

import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Badge
import androidx.compose.material3.BadgedBox
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExtendedFloatingActionButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay

private val EASE = CubicBezierEasing(0.2f, 0f, 0f, 1f)

private val RISE = CubicBezierEasing(0.05f, 0.7f, 0.1f, 1f)

private const val NAV = 80

private const val FOOT = 72

private const val FAB = 72

@Composable
fun Root(host: Host, act: MainActivity) {
    val ui = host.ui
    CompositionLocalProvider(LocalContentColor provides MaterialTheme.colorScheme.onBackground) {
        Box(Modifier.fillMaxSize().background(MaterialTheme.colorScheme.background)) {
            val fatal = ui.fatal
            when {
                fatal != null -> Selectable(Modifier.safeDrawingPadding()) { Text(fatal, color = MaterialTheme.colorScheme.error, modifier = Modifier.padding(24.dp)) }
                ui.vault == null || ui.shell == null -> {}
                ui.card != "none" -> GateScreen(host, act)
                else -> {
                    if (ui.open && !ui.wiz.open) MainScreen(host, act)
                    AnimatedVisibility(ui.wiz.open, enter = slideInVertically(tween(320, easing = RISE)) { it }, exit = slideOutVertically(tween(240)) { it }) {
                        Box(Modifier.fillMaxSize().background(MaterialTheme.colorScheme.background)) { if (ui.snap("wizard") != null && ui.wiz.open) WizardScreen(host, act) }
                    }
                }
            }
            if (ui.dialog == "keyfile") KeyUnsaved(host)
            ui.raw?.let { f -> Tell(f.human, { ui.raw = null }, msg = f.next, raw = f.detail) }
            SaidNowhereElse(host)
            Said(host, Modifier.align(Alignment.BottomCenter))
        }
    }
}

@Composable
private fun Said(host: Host, modifier: Modifier) {
    val ui = host.ui
    val t = ui.toast
    val c = MaterialTheme.colorScheme
    LaunchedEffect(t?.id) {
        val now = t ?: return@LaunchedEffect
        delay(now.ms)
        ui.hush(now.id)
    }
    val lift = if (ui.card != "none") 0 else if (ui.wiz.open || !ui.open) FOOT else ui.raised
    AnimatedVisibility(t != null, modifier = modifier.navigationBarsPadding().imePadding().padding(start = 16.dp, end = 16.dp, bottom = (lift + 16).dp), enter = fadeIn(tween(150)) + slideInVertically(tween(250, easing = RISE)) { it / 2 }, exit = fadeOut(tween(120))) {
        val shown = remember { mutableStateOf(t) }
        if (t != null) shown.value = t
        val s = shown.value ?: return@AnimatedVisibility
        Row(Modifier.fillMaxWidth().background(c.inverseSurface, RoundedCornerShape(4.dp)).padding(start = 16.dp, end = 8.dp), verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f).padding(vertical = 14.dp, horizontal = 0.dp)) {
                Text(s.text, fontSize = 14.sp, lineHeight = 20.sp, color = c.inverseOnSurface)
                if (s.next.isNotEmpty()) Text(s.next, fontSize = 14.sp, lineHeight = 20.sp, color = c.inverseOnSurface)
            }
            if (s.key.isNotEmpty()) TextButton(onClick = { ui.hush(s.id); s.act?.invoke() }) { Text(s.key, color = c.inversePrimary) }
        }
    }
}

class Fab(val icon: androidx.compose.ui.graphics.vector.ImageVector, val text: String, val go: () -> Unit)

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun Shell(
    title: String,
    sub: String = "",
    root: Boolean = false,
    held: Boolean = false,
    actions: @Composable RowScope.() -> Unit = {},
    under: (@Composable () -> Unit)? = null,
    fab: Fab? = null,
    foot: (@Composable () -> Unit)? = null,
    refresh: (() -> Unit)? = null,
    body: LazyListScope.() -> Unit,
) {
    val host = LocalHost.current
    val ui = host.ui
    val bar = TopAppBarDefaults.pinnedScrollBehavior()
    val list = rememberLazyListState()
    val small by remember { derivedStateOf { list.firstVisibleItemIndex > 2 || list.firstVisibleItemScrollOffset > 160 } }
    val top = remember { mutableIntStateOf(ui.nav.toTop) }
    LaunchedEffect(ui.nav.toTop) {
        if (root && top.intValue != ui.nav.toTop) list.animateScrollToItem(0)
        top.intValue = ui.nav.toTop
    }
    if (held) BackHandler {}
    val up = (if (root) NAV else if (foot != null) FOOT else 0) + if (fab != null) FAB else 0
    SideEffect { ui.raised = up }
    Scaffold(
        modifier = Modifier.nestedScroll(bar.nestedScrollConnection),
        containerColor = MaterialTheme.colorScheme.background,
        contentWindowInsets = androidx.compose.foundation.layout.WindowInsets(0),
        topBar = {
            Column(Modifier.statusBarsPadding()) {
                TopAppBar(
                    title = {
                        Column {
                            Text(title, fontSize = 22.sp, lineHeight = 28.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
                            if (sub.isNotEmpty()) Text(sub, fontSize = 12.sp, lineHeight = 16.sp, color = MaterialTheme.colorScheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        }
                    },
                    navigationIcon = { if (!root) IconButton(onClick = { host.back() }, enabled = !held) { Icon(Sym.arrowBack, contentDescription = w("OldDataBack")) } },
                    actions = actions,
                    scrollBehavior = bar,
                    windowInsets = androidx.compose.foundation.layout.WindowInsets(0),
                    colors = TopAppBarDefaults.topAppBarColors(containerColor = MaterialTheme.colorScheme.background, scrolledContainerColor = MaterialTheme.colorScheme.surfaceContainer),
                )
                under?.invoke()
            }
        },
        bottomBar = { if (foot != null) Column(Modifier.let { if (root) it else it.navigationBarsPadding() }.imePadding()) { foot() } },
        floatingActionButton = {
            if (fab != null) ExtendedFloatingActionButton(onClick = fab.go, expanded = !small, icon = { Icon(fab.icon, contentDescription = fab.text) }, text = { Text(fab.text) }, modifier = Modifier.let { if (root) it else it.navigationBarsPadding() })
        },
    ) { pad ->
        Box(Modifier.padding(pad).consumeWindowInsets(pad).fillMaxSize().let { if (foot == null) it.imePadding() else it }) {
            val rows = @Composable {
                LazyColumn(state = list, modifier = Modifier.fillMaxSize()) {
                    item(key = "top") { Gap(1) }
                    body()
                    item(key = "end") { Gap(if (fab != null) 96 else 24) }
                }
            }
            if (refresh != null) Pull(ui.shell?.optBoolean("reading") == true || ui.flying("chain") || ui.flying("audit"), refresh) { rows() } else rows()
        }
    }
}

private val TAB_ICONS = mapOf(
    "grants" to (Sym2.approvalDelegation to Sym2.approvalDelegationFill),
    "held" to (Sym2.approvalDelegation to Sym2.approvalDelegationFill),
    "verify" to (Sym2.verified to Sym2.verifiedFill),
    "home" to (Sym.home to Sym2.homeFill),
    "works" to (Sym2.libraryBooks to Sym2.libraryBooksFill),
    "settings" to (Sym.settings to Sym2.settingsFill),
)

fun tabName(tab: String): String = when (tab) {
    "works" -> w("TagAnchor")
    "grants" -> w("KindGrant")
    "held" -> w("NavMyGrantsView")
    "verify" -> w("NavVerifyView")
    "settings" -> w("NavSettings")
    else -> w("NavHome")
}

private data class Spot(val tab: String, val depth: Int, val place: Place)

@Composable
fun MainScreen(host: Host, act: MainActivity) {
    val ui = host.ui
    val nav = ui.nav
    val held = rememberSaveableStateHolder()
    BackHandler(enabled = !(nav.root && nav.tab == "home")) { host.back() }
    Column(Modifier.fillMaxSize()) {
        AnimatedContent(
            targetState = Spot(nav.tab, nav.depth(), nav.here),
            transitionSpec = {
                val side = 96
                when (nav.how) {
                    "in" -> (slideInHorizontally(tween(300, easing = EASE)) { side * 2 } + fadeIn(tween(300, easing = EASE))) togetherWith fadeOut(tween(200))
                    "out" -> fadeIn(tween(200)) togetherWith (slideOutHorizontally(tween(300, easing = EASE)) { side * 2 } + fadeOut(tween(200)))
                    else -> fadeIn(tween(180)) togetherWith fadeOut(tween(90))
                }
            },
            contentKey = { "${it.tab}:${it.depth}:${it.place.page}:${it.place.arg}" },
            modifier = Modifier.weight(1f),
            label = "page",
        ) { spot ->
            held.SaveableStateProvider("${spot.tab}:${spot.depth}:${spot.place.page}:${spot.place.arg}") { PageOf(host, act, spot.place) }
        }
        if (nav.root) NavigationBar(containerColor = MaterialTheme.colorScheme.surfaceContainer) {
            for (t in tabsOf(ui.role)) {
                val (plain, full) = TAB_ICONS.getValue(t)
                NavigationBarItem(selected = nav.tab == t, onClick = { host.tab(t) }, icon = { Icon(if (nav.tab == t) full else plain, contentDescription = null) }, label = { Text(tabName(t), fontSize = 12.sp, lineHeight = 16.sp, fontWeight = FontWeight.Medium) })
            }
        }
    }
    Sheets(host, act)
    Covers(host, act)
}

@Composable
private fun PageOf(host: Host, act: MainActivity, p: Place) = when (p.page) {
    "works" -> WorksPage(host, act)
    "work", "entry" -> EntryPage(host, act, p)
    "ledger" -> LedgerPage(host)
    "check" -> CheckPage(host)
    "note" -> NotePage(host)
    "notepick" -> NotePickPage(host)
    "notices" -> NoticesPage(host)
    "restore" -> RestorePage(host, act)
    "olddata" -> OldDataPage(host)
    "recordqr" -> RecordQrPage(host, act, p.arg)
    "reccode" -> RecordCodePage(host, act)
    "grants" -> GrantsPage(host, sub = false)
    "relicensed" -> GrantsPage(host, sub = true)
    "grant" -> GrantPage(host, act, p.arg)
    "newgrant" -> NewGrantPage(host, act)
    "relicense" -> RelicensePage(host, act, p.arg)
    "held" -> HeldPage(host, act)
    "heldone" -> HeldOnePage(host, act, p.arg)
    "addheld" -> AddHeldPage(host, act)
    "verify" -> VerifyPage(host, act)
    "kitread" -> KitReadPage(host, act)
    "grantread" -> GrantReadPage(host, act)
    "bookread" -> BookReadPage(host, act)
    "bookentry" -> BookEntryPage(host, p.arg)
    "bookface" -> BookFacePage(host)
    "kits" -> KitsPage(host)
    "kitnew" -> NewKitPage(host, act)
    "kitpick" -> KitPickPage(host)
    "kitone" -> KitOnePage(host, act, p.arg)
    "linkcode" -> LinkCodePage(host, act, p.arg)
    "publish" -> PublishPage(host)
    "clean" -> CleanPage(host)
    "identity" -> IdentityPage(host)
    "faceaccount" -> FaceAccountPage(host)
    "facekey" -> FaceKeyPage(host, act)
    "reroot" -> RerootPage(host)
    "keys" -> KeysPage(host)
    "keysnew" -> NewKeysPage(host)
    "keysin" -> ImportKeysPage(host, act)
    "keyout" -> KeyOutPage(host)
    "words" -> WordsPage(host)
    "signin" -> SignInPage(host, act)
    "addressqr" -> AddressQrPage(host, act)
    "rotate" -> RotatePage(host, act)
    "net" -> NetPage(host)
    "chain" -> ChainPage(host, p.arg.toLongOrNull() ?: 0)
    "netadd" -> NetAddPage(host)
    "proxy" -> ProxyPage(host)
    "lang" -> LangPage(host)
    "look" -> LookPage(host)
    "notify" -> NotifyPage(host, act)
    "about" -> AboutPage(host, act)
    "ownlicence" -> OwnLicencePage()
    "parts" -> PartsPage(host)
    "part" -> PartPage(p.arg)
    "data" -> DataPage(host, act)
    "dataadv" -> DataMorePage(host)
    "backup" -> BackupPage(host, act) { host.back() }
    "fullrestore" -> FullRestorePage(host, act)
    "settings" -> SettingsPage(host)
    "security" -> SecurityPage(host, act)
    "pinchange" -> PinChangePage(host)
    else -> HomePage(host)
}

@Composable
private fun Sheets(host: Host, act: MainActivity) {
    val ui = host.ui
    when (ui.sheet) {
        "ids" -> IdsSheet(host)
        "clash" -> ClashSheet(host)
        "send" -> SendSheet(host)
        "bump" -> BumpSheet(host)
        "last" -> LastSheet(host)
        "upgrade" -> UpgradeSheet(host)
        "newfrom" -> NewFromSheet(host, act)
        "newwork" -> NewWorkSheet(host, act)
        "proof" -> ProofSheet(host)
        "scanurl" -> ScanUrlSheet(host)
        "people" -> PeopleSheet(host)
        "works" -> WorksSheet(host)
        "grantsign" -> GrantSignSheet(host, act)
        "grantqr" -> GrantQrSheet(host, act)
        "grantpack" -> GrantPackSheet(host)
        "revoke" -> RevokeSheet(host, act)
        "badge" -> BadgeSheet(host)
        "upstream" -> UpstreamSheet(host, act)
        "helddir" -> HeldDirSheet(host, act)
        "ledgersrc" -> LedgerSrcSheet(host, act)
        "takeout" -> TakeOutSheet(host, act)
        "book" -> AddressBookSheet(host)
        "clashwork" -> ClashWorkSheet(host)
        "kitgo" -> KitGoSheet(host)
        "publishlocal" -> PublishLocalSheet(host)
        "faceone" -> FaceOneSheet(host)
        "facebook" -> FaceBookSheet(host)
        "facehist" -> FaceHistSheet(host)
        "facehome" -> FaceHomeSheet(host)
        "rerootfee" -> RerootFeeSheet(host)
        "avatar" -> AvatarSheet(host, act)
        "primary" -> PrimarySheet(host)
        "deleteid" -> DeleteIdSheet(host)
        "movechain" -> MoveChainSheet(host)
        "bridge" -> BridgeSheet(host)
        "deposit" -> DepositSheet(host)
        "fund" -> FundSheet(host)
        "peek" -> PeekSheet(host, act)
        "fullreplace" -> FullReplaceSheet(host)
        "mirror" -> MirrorSheet(host, act)
        "hand" -> HandSheet(host)
        "recv" -> RecvSheet(host, act)
        "originals" -> OriginalsSheet(host)
        "wizadopt" -> AdoptSheet(host, act)
    }
    when (ui.dialog) {
        "idle" -> IdleDialog(host)
        "bio" -> BioDialog(host, act)
        "delete" -> DeleteDialog(host)
        "quit" -> QuitDialog(host)
        "conflict" -> {}
        "recname" -> Tell(w("U3WorkName"), { ui.dialog = "" }, msg = ui.dialogArg)
        "grantclash" -> GrantClashDialog(host)
        "heldnotes" -> HeldNotesDialog(host)
        "nosnapshot" -> NoSnapshotDialog(host)
        "kitlink" -> KitLinkDialog(host)
        "kitdrop" -> KitDropDialog(host)
        "publish" -> PublishDialog(host)
        "rename" -> RenameDialog(host)
        "primarydelete" -> PrimaryDeleteDialog(host)
        "every" -> EveryDialog(host)
        "facename", "facerelease", "facereseat", "faceenter" -> FaceDialogs(host)
        "logasks", "node", "logindex", "rest", "restkey", "dropchain", "finddeposit" -> NetDialogs(host)
        "recheck", "cap" -> DataDialogs(host)
    }
    PinAskDialog(host)
}

@Composable
private fun Covers(host: Host, act: MainActivity) {
    val ui = host.ui
    AnimatedVisibility(ui.cap.camera.isNotEmpty(), enter = fadeIn(tween(180)), exit = fadeOut(tween(120))) { CameraScreen(host, act) }
    val top = ui.cover.lastOrNull()
    AnimatedVisibility(top != null, enter = EnterTransition.None, exit = ExitTransition.None) {
        val p = remember { mutableStateOf(top) }
        if (top != null) p.value = top
        when (p.value?.page) {
            "shot" -> ShotView(host, p.value?.arg.orEmpty())
            "photo" -> PhotoView(host, p.value?.arg.orEmpty())
            "written" -> WrittenPage(host, act)
            "bigcode" -> BigCode(host, act, p.value?.arg.orEmpty())
        }
    }
    AnimatedVisibility(ui.scan.on.isNotEmpty(), enter = fadeIn(tween(180)), exit = fadeOut(tween(120))) { ScanPage(host, act) }
}

@Composable
fun Banner(host: Host) {
    val ui = host.ui
    val b = ui.shell?.obj("banner") ?: return
    val go = b.optString("go")
    Column(Modifier.padding(vertical = 8.dp)) {
        Bann("", b.optString("word"), bad = b.optString("shade") == "bad", key = b.text("key")) {
            when (go) {
                "writer" -> host.act("TakeWriter")
                "back" -> host.act("LeaveOldData")
                else -> host.go(Place("restore"))
            }
        }
    }
}

@Composable
fun Bell(host: Host) {
    val n = host.ui.shell?.optInt("alerts") ?: 0
    IconButton(onClick = { host.go(Place("notices")) }) {
        BadgedBox(badge = { if (n > 0) Badge(containerColor = MaterialTheme.colorScheme.secondaryContainer, contentColor = MaterialTheme.colorScheme.onSecondaryContainer) { androidx.compose.runtime.CompositionLocalProvider(androidx.compose.ui.platform.LocalDensity provides androidx.compose.ui.unit.Density(androidx.compose.ui.platform.LocalDensity.current.density, androidx.compose.ui.platform.LocalDensity.current.fontScale.coerceAtMost(1.15f))) { Text("$n", maxLines = 1) } } }) { Icon(Sym.notifications, contentDescription = w("NavAlertsView")) }
    }
}

@Composable
fun Avatar(size: Int = 40, id: String = "") {
    val host = LocalHost.current
    val f = if (id.isEmpty()) null else host.avatarFile(id)
    val bmp = androidx.compose.runtime.remember(id, f?.lastModified(), host.ui.avatars) { if (f?.isFile == true) portrait(f, size * 3) else null }
    Box(Modifier.size(size.dp).clip(androidx.compose.foundation.shape.CircleShape).background(MaterialTheme.colorScheme.primaryContainer), contentAlignment = Alignment.Center) {
        if (bmp != null) androidx.compose.foundation.Image(bmp.asImageBitmap(), contentDescription = null, contentScale = androidx.compose.ui.layout.ContentScale.Crop, modifier = Modifier.size(size.dp))
        else Icon(Sym.key, contentDescription = null, tint = MaterialTheme.colorScheme.onPrimaryContainer, modifier = Modifier.size((size / 2).dp))
    }
}

private fun portrait(f: java.io.File, side: Int): android.graphics.Bitmap? {
    val o = android.graphics.BitmapFactory.Options().apply { inJustDecodeBounds = true }
    android.graphics.BitmapFactory.decodeFile(f.path, o)
    var n = 1
    while (minOf(o.outWidth, o.outHeight) / (n * 2) >= side) n *= 2
    return android.graphics.BitmapFactory.decodeFile(f.path, android.graphics.BitmapFactory.Options().apply { inSampleSize = n })
}

@Composable
fun Between(content: @Composable RowScope.() -> Unit) = Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically, content = content)
