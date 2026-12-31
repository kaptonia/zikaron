package com.kaptonia.zikaron.app

import android.graphics.Bitmap
import android.graphics.ImageDecoder
import android.media.ExifInterface
import android.util.LruCache
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import java.nio.ByteBuffer
import java.util.concurrent.Executors
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.withContext

private const val CAP = 64L * 1024 * 1024

class Shot(val picture: Bitmap, val taken: String)

class Photos(private val host: Host) {
    private val held = object : LruCache<String, Shot>(48 * 1024) {
        override fun sizeOf(key: String, value: Shot): Int = value.picture.byteCount / 1024
    }

    val fresh = androidx.compose.runtime.mutableStateMapOf<Long, Bitmap>()

    @Volatile
    private var round = 0
    private val work = Executors.newSingleThreadExecutor { r -> Thread(r, "zikaron-photos").apply { isDaemon = true } }.asCoroutineDispatcher()

    fun clear() {
        round++
        held.evictAll()
        fresh.clear()
    }

    fun seed(id: Long, file: java.io.File) {
        val at = round
        val got = runCatching { small(ImageDecoder.createSource(file), 960) }.getOrNull() ?: return
        host.main.post { if (at == round) fresh[id] = got }
    }

    fun keepOnly(ids: Set<Long>) {
        for (k in fresh.keys.toList()) if (k !in ids) fresh.remove(k)
    }

    private fun small(from: ImageDecoder.Source, side: Int): Bitmap = ImageDecoder.decodeBitmap(from) { d, info, _ ->
        val most = maxOf(info.size.width, info.size.height)
        if (most > side) d.setTargetSize((info.size.width.toLong() * side / most).toInt().coerceAtLeast(1), (info.size.height.toLong() * side / most).toInt().coerceAtLeast(1))
        d.allocator = ImageDecoder.ALLOCATOR_SOFTWARE
    }

    fun held(content: String, side: Int): Shot? = held.get("$side:$content")

    suspend fun read(content: String, side: Int): Shot? {
        held(content, side)?.let { return it }
        val at = round
        return withContext(work) {
            runCatching {
                val bytes = host.engine?.original(content, CAP.toULong()) ?: return@runCatching null
                val taken = runCatching { ExifInterface(bytes.inputStream()).getAttribute(ExifInterface.TAG_DATETIME_ORIGINAL) }.getOrNull()
                val picture = small(ImageDecoder.createSource(ByteBuffer.wrap(bytes)), side)
                Shot(picture, shotAt(taken))
            }.getOrNull()?.also { if (at == round) held.put("$side:$content", it) }
        }
    }
}

fun shotAt(raw: String?): String {
    val m = Regex("""(\d{4}):(\d{2}):(\d{2}) (\d{2}:\d{2}:\d{2})""").matchEntire(raw?.trim().orEmpty()) ?: return ""
    val (y, mo, d, t) = m.destructured
    return if (y == "0000") "" else "$y-$mo-$d $t"
}

@Composable
fun rememberShot(content: String, side: Int): Shot? {
    val host = LocalHost.current
    var got by remember(content, side) { mutableStateOf(host.photos.held(content, side)) }
    LaunchedEffect(content, side) { if (got == null) got = host.photos.read(content, side) }
    return got
}

@Composable
fun Thumb(content: String, modifier: Modifier = Modifier, side: Int = 320, scale: ContentScale = ContentScale.Crop, name: String? = null) {
    val shot = rememberShot(content, side)
    Box(modifier.background(MaterialTheme.colorScheme.surfaceContainerHigh), contentAlignment = Alignment.Center) {
        if (shot != null) Image(shot.picture.asImageBitmap(), contentDescription = name, contentScale = scale, modifier = Modifier.fillMaxSize())
    }
}
