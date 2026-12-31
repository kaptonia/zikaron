package com.kaptonia.zikaron.app

import androidx.activity.compose.BackHandler
import androidx.camera.core.Camera
import androidx.camera.core.CameraSelector
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.ImageProxy
import androidx.camera.core.Preview
import androidx.camera.core.UseCaseGroup
import androidx.camera.core.resolutionselector.ResolutionSelector
import androidx.camera.core.resolutionselector.ResolutionStrategy
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.camera.view.PreviewView
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.ClipOp
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.core.content.ContextCompat
import androidx.lifecycle.compose.LocalLifecycleOwner
import java.util.concurrent.Executors
import kotlinx.coroutines.delay
import org.json.JSONObject

private const val FINDER_DP = 264
private const val FINDER_TOP_DP = 136
private const val SLOW_MS = 8000L
private val PALE = Color(0xFFFFB4AB)

fun startScan(host: Host, act: MainActivity, want: String = "", fill: ((JSONObject) -> Unit)? = null) {
    val s = host.ui.scan
    s.clear()
    s.want = want
    s.fill = fill
    s.on = "asking"
    act.askCamera { ok -> if (s.on.isNotEmpty()) s.on = if (ok) "live" else "denied" }
}

private fun bytes(p: ImageProxy.PlaneProxy): ByteArray {
    val buf = p.buffer
    return ByteArray(buf.remaining()).also { buf.get(it) }
}

private fun frame(img: ImageProxy, view: android.view.View): String? {
    val (y, u, v) = img.planes
    val f = Yuv(bytes(y), y.rowStride, bytes(u), bytes(v), v.rowStride, v.pixelStride, img.width, img.height)
    val w = view.width.toFloat()
    val h = view.height.toFloat()
    val c = img.cropRect
    val crop = Area(c.left, c.top, c.right, c.bottom)
    if (w <= 0f || h <= 0f) return Qr.read(f, crop)
    val d = view.resources.displayMetrics.density
    val side = FINDER_DP * d
    val pad = side / 8f
    val left = (w - side) / 2f
    val top = FINDER_TOP_DP * d
    val box = Qr.box(crop, img.imageInfo.rotationDegrees, (left - pad) / w, (top - pad) / h, (left + side + pad) / w, (top + side + pad) / h)
    return Qr.read(f, box)
}

private fun fromPhoto(host: Host, act: MainActivity) = act.pickPhoto { uri ->
    if (uri == null) return@pickPhoto
    host.files.later {
        val text = readQr(act, uri)
        host.main.post { if (text == null) missed(host, w("ScanNoPhoto")) else seenText(host, text) }
    }
}

private fun pasted(host: Host, act: MainActivity) = act.pasted().orEmpty().let { t -> if (t.isBlank()) missed(host, w("ScanEmpty")) else seenText(host, t) }

@Composable
private fun Glass(icon: ImageVector, text: String, go: () -> Unit) {
    Button(onClick = go, colors = ButtonDefaults.buttonColors(containerColor = Color.White.copy(alpha = 0.16f), contentColor = Color.White), modifier = Modifier.height(48.dp)) {
        Icon(icon, contentDescription = null)
        Spacer(Modifier.width(8.dp))
        Text(text, fontSize = 14.sp, maxLines = 1)
    }
}

@Composable
fun ScanPage(host: Host, act: MainActivity) {
    val s = host.ui.scan
    val hand = LocalHapticFeedback.current
    BackHandler { s.clear() }
    LaunchedEffect(s.on, s.bad, s.hit) {
        if (s.on != "live" || s.hit) return@LaunchedEffect
        delay(SLOW_MS)
        s.bad = ""
        s.slow = true
    }
    LaunchedEffect(s.hit) { if (s.hit) hand.performHapticFeedback(HapticFeedbackType.LongPress) }
    Box(Modifier.fillMaxSize().background(Color.Black).pointerInput(Unit) { detectTapGestures { } }) {
        val live = s.on == "live" && s.shut.isEmpty()
        if (live) {
            if (!s.hit) Viewfinder(s) { seenText(host, it, camera = true) }
            Canvas(Modifier.fillMaxSize()) {
                val side = FINDER_DP.dp.toPx()
                val top = Offset((size.width - side) / 2f, FINDER_TOP_DP.dp.toPx())
                val hole = Path().apply { addRoundRect(androidx.compose.ui.geometry.RoundRect(top.x, top.y, top.x + side, top.y + side, CornerRadius(28.dp.toPx()))) }
                clipPath(hole, ClipOp.Difference) { drawRect(Color.Black.copy(alpha = 0.52f)) }
                drawRoundRect(Color.White, top, Size(side, side), CornerRadius(28.dp.toPx()), style = Stroke(4.dp.toPx()))
            }
        }
        Column(Modifier.fillMaxSize().safeDrawingPadding()) {
            Row(Modifier.fillMaxWidth().height(64.dp).padding(horizontal = 4.dp), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                IconButton(onClick = { s.clear() }) { Icon(Sym.close, contentDescription = w("ToastClose"), tint = Color.White) }
                if (live && s.lamp) IconButton(onClick = { s.torch = !s.torch }) { Icon(if (s.torch) Sym.flashlightOn else Sym.flashlightOff, contentDescription = w("Torch"), tint = Color.White) }
            }
            if (live) {
                Spacer(Modifier.height(72.dp + FINDER_DP.dp + 28.dp))
                Box(Modifier.fillMaxWidth().padding(horizontal = 32.dp), contentAlignment = Alignment.Center) { Row(Modifier.background(Color.Black.copy(alpha = 0.6f), androidx.compose.foundation.shape.RoundedCornerShape(24.dp)).padding(horizontal = 16.dp, vertical = 10.dp).semantics { liveRegion = LiveRegionMode.Polite }, horizontalArrangement = Arrangement.Center, verticalAlignment = Alignment.CenterVertically) {
                    val bad = s.bad.isNotEmpty()
                    if (bad) {
                        Icon(Sym.error, contentDescription = null, tint = PALE, modifier = Modifier.size(20.dp))
                        Spacer(Modifier.width(8.dp))
                    }
                    Text(if (bad) s.bad else if (s.hit) w("ScanSeen") else if (s.slow) w("ScanCloser") else w("ScanAim"), color = if (bad) PALE else Color.White, fontSize = 16.sp, lineHeight = 24.sp, textAlign = TextAlign.Center)
                } }
            } else if (s.on != "asking") {
                Column(Modifier.fillMaxWidth().padding(top = 136.dp, start = 40.dp, end = 40.dp), horizontalAlignment = Alignment.CenterHorizontally) {
                    val shut = s.shut.isNotEmpty()
                    Icon(if (shut) Sym2.photoCamera else Sym.noPhotography, contentDescription = null, tint = Color.White.copy(alpha = 0.8f), modifier = Modifier.size(56.dp))
                    Text(if (shut) w("CameraShut") else w("CameraDenied"), color = Color.White, fontSize = 22.sp, lineHeight = 28.sp, textAlign = TextAlign.Center, modifier = Modifier.padding(top = 12.dp))
                    Text(if (shut) w("CameraShutNext") else w("CameraDeniedNext"), color = Color.White.copy(alpha = 0.76f), fontSize = 14.sp, lineHeight = 20.sp, textAlign = TextAlign.Center, modifier = Modifier.padding(top = 12.dp))
                    if (s.bad.isNotEmpty()) Text(s.bad, color = PALE, fontSize = 14.sp, lineHeight = 20.sp, textAlign = TextAlign.Center, modifier = Modifier.padding(top = 12.dp))
                }
            }
            Spacer(Modifier.weight(1f))
            Column(Modifier.fillMaxWidth().padding(start = 24.dp, end = 24.dp, bottom = 32.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                if (s.on == "denied") Button(onClick = { act.appSettings() }, colors = ButtonDefaults.buttonColors(containerColor = Color.White, contentColor = Color(0xFF111111)), modifier = Modifier.fillMaxWidth().height(56.dp)) { Text(w("GoSystemSettings"), fontSize = 16.sp) }
                if (s.shut.isNotEmpty()) Button(onClick = { s.shut = "" }, colors = ButtonDefaults.buttonColors(containerColor = Color.White, contentColor = Color(0xFF111111)), modifier = Modifier.fillMaxWidth().height(56.dp)) { Text(w("U3Retry"), fontSize = 16.sp) }
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(12.dp, Alignment.CenterHorizontally)) {
                    Glass(Sym.photoLibrary, w("FromAlbum")) { fromPhoto(host, act) }
                    Glass(Sym.contentPaste, w("MenuPaste")) { pasted(host, act) }
                }
            }
        }
    }
}

@Composable
private fun Viewfinder(s: Scan, onText: (String) -> Unit) {
    val owner = LocalLifecycleOwner.current
    val context = LocalContext.current
    var camera by remember { mutableStateOf<Camera?>(null) }
    val worker = remember { Executors.newSingleThreadExecutor() }
    DisposableEffect(Unit) {
        onDispose {
            runCatching { ProcessCameraProvider.getInstance(context).get().unbindAll() }
            worker.shutdown()
        }
    }
    LaunchedEffect(s.torch, camera) { camera?.takeIf { it.cameraInfo.hasFlashUnit() }?.cameraControl?.enableTorch(s.torch) }
    AndroidView(factory = { c ->
        PreviewView(c).also { view ->
            view.implementationMode = PreviewView.ImplementationMode.COMPATIBLE
            val future = ProcessCameraProvider.getInstance(c)
            future.addListener({
                val provider = runCatching { future.get() }.getOrElse { s.shut = it.message ?: it.toString(); return@addListener }
                fun bind() {
                    val port = view.viewPort ?: run { view.post { bind() }; return }
                    val preview = Preview.Builder().build().also { it.surfaceProvider = view.surfaceProvider }
                    val sharp = ResolutionSelector.Builder().setResolutionStrategy(ResolutionStrategy(android.util.Size(1920, 1080), ResolutionStrategy.FALLBACK_RULE_CLOSEST_HIGHER_THEN_LOWER)).build()
                    val analysis = ImageAnalysis.Builder().setBackpressureStrategy(ImageAnalysis.STRATEGY_KEEP_ONLY_LATEST).setResolutionSelector(sharp).build()
                    analysis.setAnalyzer(worker) { img ->
                        val text = runCatching { frame(img, view) }.getOrNull()
                        img.close()
                        if (text != null) view.post { onText(text) }
                    }
                    provider.unbindAll()
                    val group = UseCaseGroup.Builder().setViewPort(port).addUseCase(preview).addUseCase(analysis).build()
                    runCatching { provider.bindToLifecycle(owner, CameraSelector.DEFAULT_BACK_CAMERA, group) }.onSuccess {
                        camera = it
                        s.lamp = it.cameraInfo.hasFlashUnit()
                    }.onFailure { s.shut = it.message ?: it.toString() }
                }
                bind()
            }, ContextCompat.getMainExecutor(c))
        }
    }, modifier = Modifier.fillMaxSize())
}
