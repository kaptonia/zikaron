package com.kaptonia.zikaron.app

import android.content.Context
import android.view.OrientationEventListener
import android.view.Surface
import androidx.activity.compose.BackHandler
import androidx.camera.core.AspectRatio
import androidx.camera.core.Camera
import androidx.camera.core.CameraSelector
import androidx.camera.core.CameraState
import androidx.camera.core.FocusMeteringAction
import androidx.camera.core.ImageCapture
import androidx.camera.core.ImageCaptureException
import androidx.camera.core.Preview
import androidx.camera.core.resolutionselector.AspectRatioStrategy
import androidx.camera.core.resolutionselector.ResolutionSelector
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.camera.view.PreviewView
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.IconButtonDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.scale
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.core.content.ContextCompat
import androidx.lifecycle.compose.LocalLifecycleOwner
import java.io.File
import java.time.LocalDateTime
import java.time.format.DateTimeFormatter
import kotlinx.coroutines.delay
import org.json.JSONObject

private const val RISE = 980L

private val SHUT = setOf(CameraState.ERROR_CAMERA_IN_USE, CameraState.ERROR_MAX_CAMERAS_IN_USE, CameraState.ERROR_STREAM_CONFIG)

private val STAMP = DateTimeFormatter.ofPattern("yyyyMMdd_HHmmss")

fun shotName(at: LocalDateTime): String = "IMG_${at.format(STAMP)}.jpg"

fun surfaceFor(degrees: Int): Int = when (degrees) {
    in 45 until 135 -> Surface.ROTATION_270
    in 135 until 225 -> Surface.ROTATION_180
    in 225 until 315 -> Surface.ROTATION_90
    else -> Surface.ROTATION_0
}

class Lens {
    var camera by mutableStateOf<Camera?>(null)
    var capture: ImageCapture? = null
    var view: PreviewView? = null
    var bad by mutableStateOf("")
    var round by mutableStateOf(0)

    fun shoot(ctx: Context, host: Host, flash: () -> Unit) {
        val c = capture ?: return
        flash()
        host.room("shot") { dir ->
            val at = File(dir, shotName(LocalDateTime.now()))
            c.takePicture(ImageCapture.OutputFileOptions.Builder(at).build(), ContextCompat.getMainExecutor(ctx), object : ImageCapture.OnImageSavedCallback {
                override fun onImageSaved(output: ImageCapture.OutputFileResults) = host.files.keepShot(at)

                override fun onError(e: ImageCaptureException) {
                    host.run { x -> x.done(dir) }
                    host.trouble(Trouble("", w("ShotFailed"), w("FaultNextNonceUsed"), e.message ?: e.toString(), ""))
                }
            })
        }
    }

    fun focus(at: Offset) {
        val v = view ?: return
        val action = FocusMeteringAction.Builder(v.meteringPointFactory.createPoint(at.x, at.y)).build()
        runCatching { camera?.cameraControl?.startFocusAndMetering(action) }
    }
}

@Composable
private fun Viewfinder(lens: Lens, torch: Boolean) {
    val owner = LocalLifecycleOwner.current
    val ctx = LocalContext.current
    DisposableEffect(lens.round) {
        val turned = object : OrientationEventListener(ctx) {
            override fun onOrientationChanged(degrees: Int) {
                if (degrees != ORIENTATION_UNKNOWN) lens.capture?.targetRotation = surfaceFor(degrees)
            }
        }
        turned.enable()
        onDispose {
            turned.disable()
            runCatching { ProcessCameraProvider.getInstance(ctx).get().unbindAll() }
            lens.camera = null
            lens.capture = null
        }
    }
    LaunchedEffect(torch, lens.camera) { lens.camera?.takeIf { it.cameraInfo.hasFlashUnit() }?.cameraControl?.enableTorch(torch) }
    AndroidView(factory = { c ->
        PreviewView(c).also { view ->
            view.implementationMode = PreviewView.ImplementationMode.COMPATIBLE
            lens.view = view
            val future = ProcessCameraProvider.getInstance(c)
            future.addListener({
                try {
                    val provider = future.get()
                    val ratio = ResolutionSelector.Builder().setAspectRatioStrategy(AspectRatioStrategy.RATIO_4_3_FALLBACK_AUTO_STRATEGY).build()
                    val preview = Preview.Builder().setResolutionSelector(ratio).build().also { it.surfaceProvider = view.surfaceProvider }
                    val capture = ImageCapture.Builder().setResolutionSelector(ratio).setCaptureMode(ImageCapture.CAPTURE_MODE_MAXIMIZE_QUALITY).setFlashMode(ImageCapture.FLASH_MODE_OFF).build()
                    provider.unbindAll()
                    val got = provider.bindToLifecycle(owner, CameraSelector.DEFAULT_BACK_CAMERA, preview, capture)
                    got.cameraInfo.cameraState.observe(owner) { st -> st.error?.takeIf { it.type == CameraState.ErrorType.CRITICAL || it.code in SHUT }?.let { lens.bad = "${it.code}" } }
                    lens.capture = capture
                    lens.camera = got
                } catch (e: Exception) {
                    lens.bad = e.message ?: e.toString()
                }
            }, ContextCompat.getMainExecutor(c))
        }
    }, modifier = Modifier.fillMaxSize())
}

@Composable
fun CameraScreen(host: Host, act: MainActivity) {
    val ui = host.ui
    val cap = ui.cap
    val lens = remember { Lens() }
    val items = ui.shown("record").arr("items").objects()
    val n = items.size
    val ctx = LocalContext.current
    fun leave() {
        if (n > 0) ui.dialog = "quit" else {
            cap.camera = ""
            cap.clear()
            host.look()
        }
    }
    BackHandler { leave() }
    LaunchedEffect(cap.shots) {
        if (cap.shots != 1) return@LaunchedEffect
        delay(RISE)
        if (cap.shots == 1 && ui.sheet.isEmpty() && ui.dialog.isEmpty() && ui.shown("record").arr("items").length() == 1) ui.lift("newwork")
    }
    Column(Modifier.fillMaxSize().background(Color.Black).pointerInput(Unit) { detectTapGestures { } }.safeDrawingPadding()) {
        Row(Modifier.fillMaxWidth().height(64.dp).padding(horizontal = 4.dp), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
            IconButton(onClick = { leave() }) { Icon(Sym.close, contentDescription = w("ToastClose"), tint = Color.White) }
            if (cap.camera == "live" && lens.camera?.cameraInfo?.hasFlashUnit() == true) IconButton(onClick = { cap.torch = !cap.torch }, colors = IconButtonDefaults.iconButtonColors(containerColor = if (cap.torch) Color.White.copy(alpha = 0.24f) else Color.Transparent)) {
                Icon(if (cap.torch) Sym.flashlightOn else Sym.flashlightOff, contentDescription = w("Torch"), tint = Color.White)
            }
        }
        when {
            cap.camera == "denied" -> NoCamera(host, act, Sym.noPhotography, w("CameraDenied"), w("CameraDeniedNext"), w("GoSystemSettings")) { act.appSettings() }
            cap.camera != "live" -> {}
            lens.bad.isNotEmpty() -> NoCamera(host, act, Sym2.photoCamera, w("CameraShut"), w("CameraShutNext"), w("U3Retry")) {
                lens.bad = ""
                lens.round++
            }
            else -> Live(host, act, lens, items) { flash -> lens.shoot(ctx, host) { cap.shots++; flash() } }
        }
    }
}

@Composable
private fun Live(host: Host, act: MainActivity, lens: Lens, items: List<JSONObject>, shoot: (() -> Unit) -> Unit) {
    val cap = host.ui.cap
    val flash = remember { Animatable(0f) }
    var flashes by remember { mutableStateOf(0) }
    var ring by remember { mutableStateOf<Offset?>(null) }
    LaunchedEffect(flashes) {
        if (flashes == 0) return@LaunchedEffect
        flash.snapTo(0.85f)
        flash.animateTo(0f, tween(240))
    }
    LaunchedEffect(ring) {
        if (ring == null) return@LaunchedEffect
        delay(1100)
        ring = null
    }
    Column(Modifier.fillMaxSize()) {
        Box(Modifier.fillMaxWidth().aspectRatio(3f / 4f).clip(RoundedCornerShape(24.dp)).background(Color(0xFF15130F)).pointerInput(Unit) {
            detectTapGestures { at ->
                ring = at
                lens.focus(at)
            }
        }) {
            androidx.compose.runtime.key(lens.round) { Viewfinder(lens, cap.torch) }
            if (host.ui.sheet == "newwork") items.lastOrNull { it.optString("from") == "shot" }?.let { ItemPicture(it, 1080) }
            Box(Modifier.fillMaxSize().alpha(flash.value).background(Color.White))
            ring?.let { at ->
                val d = LocalDensity.current
                Box(Modifier.offset(with(d) { at.x.toDp() } - 36.dp, with(d) { at.y.toDp() } - 36.dp).size(72.dp).border(1.5.dp, Color.White, CircleShape))
            }
        }
        Row(Modifier.fillMaxWidth().weight(1f).padding(horizontal = 8.dp), verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.weight(1f), contentAlignment = Alignment.Center) {
                Column(Modifier.clip(RoundedCornerShape(16.dp)).clickable { album(host, act) }.width(112.dp).padding(top = 8.dp, bottom = 8.dp), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Box(Modifier.size(56.dp).background(Color.White.copy(alpha = 0.16f), CircleShape), contentAlignment = Alignment.Center) { Icon(Sym.photoLibrary, contentDescription = null, tint = Color.White) }
                    Text(w("FromAlbum"), fontSize = 13.sp, lineHeight = 18.sp, color = Color.White, textAlign = TextAlign.Center)
                }
            }
            Box(Modifier.weight(1f), contentAlignment = Alignment.Center) { Shutter(lens.camera != null) { shoot { flashes++ } } }
            Box(Modifier.weight(1f), contentAlignment = Alignment.Center) { items.lastOrNull()?.let { Taken(host, it, items.size) } }
        }
    }
}

private fun album(host: Host, act: MainActivity) = act.pickPhotos { uris ->
    if (uris.isEmpty()) return@pickPhotos
    host.files.keepAll(uris, "album")
    host.ui.lift("newwork")
}

@Composable
private fun Shutter(ready: Boolean, press: () -> Unit) {
    val source = remember { MutableInteractionSource() }
    val down by source.collectIsPressedAsState()
    val name = w("TakePhoto")
    Box(Modifier.size(80.dp).border(4.dp, Color.White, CircleShape).clip(CircleShape).clickable(source, null, enabled = ready, onClick = press).semantics { contentDescription = name }, contentAlignment = Alignment.Center) {
        Box(Modifier.scale(if (down) 0.88f else 1f).size(64.dp).background(Color.White.copy(alpha = if (ready) 1f else 0.4f), CircleShape))
    }
}

@Composable
private fun Taken(host: Host, last: JSONObject, n: Int) {
    Column(Modifier.clip(RoundedCornerShape(16.dp)).clickable { host.ui.lift("newwork") }.width(112.dp).padding(vertical = 8.dp), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Box {
            Box(Modifier.size(56.dp).clip(RoundedCornerShape(14.dp)).border(2.dp, Color.White, RoundedCornerShape(14.dp))) { ItemPicture(last) }
            Text("$n", fontSize = 13.sp, lineHeight = 22.sp, fontWeight = FontWeight.SemiBold, color = Color(0xFF002D6F), textAlign = TextAlign.Center, modifier = Modifier.align(Alignment.TopEnd).offset(x = 8.dp, y = (-7).dp).widthIn(min = 22.dp).height(22.dp).background(Color(0xFFAFC6FF), CircleShape).padding(horizontal = 6.dp))
        }
        Text(if (n > 1) Words.fill("ReviewShots", "$n") else w("ReviewShot"), fontSize = 13.sp, lineHeight = 18.sp, fontWeight = FontWeight.Medium, color = Color.White)
    }
}

@Composable
private fun NoCamera(host: Host, act: MainActivity, icon: ImageVector, title: String, said: String, key: String, go: () -> Unit) {
    Column(Modifier.fillMaxSize().padding(horizontal = 24.dp), horizontalAlignment = Alignment.CenterHorizontally) {
        Spacer(Modifier.height(136.dp))
        Icon(icon, contentDescription = null, tint = Color.White.copy(alpha = 0.8f), modifier = Modifier.size(56.dp))
        Text(title, fontSize = 22.sp, lineHeight = 28.sp, color = Color.White, textAlign = TextAlign.Center, modifier = Modifier.padding(top = 12.dp))
        Text(said, fontSize = 14.sp, lineHeight = 20.sp, color = Color.White.copy(alpha = 0.76f), textAlign = TextAlign.Center, modifier = Modifier.padding(top = 12.dp, start = 16.dp, end = 16.dp))
        Spacer(Modifier.weight(1f))
        Column(Modifier.fillMaxWidth().padding(bottom = 32.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Button(onClick = go, colors = ButtonDefaults.buttonColors(containerColor = Color.White, contentColor = Color(0xFF111111)), modifier = Modifier.fillMaxWidth().height(56.dp)) { Text(key, fontSize = 16.sp) }
            Button(onClick = { album(host, act) }, colors = ButtonDefaults.buttonColors(containerColor = Color.White.copy(alpha = 0.16f), contentColor = Color.White), modifier = Modifier.fillMaxWidth().height(56.dp)) {
                Icon(Sym.photoLibrary, contentDescription = null)
                Spacer(Modifier.width(8.dp))
                Text(w("FromAlbum"), fontSize = 16.sp)
            }
        }
    }
}

@Composable
fun ItemPicture(item: JSONObject, side: Int = 480, scale: ContentScale = ContentScale.Crop) {
    val host = LocalHost.current
    val fresh = host.photos.fresh[item.optLong("id")]
    val content = item.text("content")
    when {
        fresh != null -> Image(fresh.asImageBitmap(), contentDescription = null, contentScale = scale, modifier = Modifier.fillMaxSize())
        content != null && item.optString("state") == "ready" -> Thumb(content, Modifier.fillMaxSize(), side, scale)
        else -> {}
    }
}
