package com.kaptonia.zikaron.app

import com.google.zxing.BarcodeFormat
import com.google.zxing.EncodeHintType
import com.google.zxing.common.BitMatrix
import com.google.zxing.qrcode.QRCodeWriter
import com.google.zxing.qrcode.decoder.ErrorCorrectionLevel
import java.util.Random
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class QrTest {
    private val link: String = StringBuilder("zikaron-record:A").also { sb ->
        val rnd = Random(7)
        val abc = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_"
        while (sb.length < 270) sb.append(abc[rnd.nextInt(abc.length)])
    }.toString()

    private val matrix: BitMatrix = QRCodeWriter().encode(link, BarcodeFormat.QR_CODE, 0, 0, mapOf(EncodeHintType.ERROR_CORRECTION to ErrorCorrectionLevel.L, EncodeHintType.MARGIN to 0))

    private enum class Light(val word: String) { CLEAN(""), WASHED(" washed"), GLARE(" glare") }

    private class Shot(val cell: Double, val light: Light, val phase: Double, val argb: IntArray, val plate: Area) {
        val name = "${cell}px${light.word}${if (phase > 0) " +$phase" else ""}"
    }

    private val fw = 1280
    private val fh = 720
    private val ink = 0x1d1d1f
    private val blue = 0x3b82f6

    private fun inRound(px: Double, py: Double, x0: Double, y0: Double, x1: Double, y1: Double, r: Double): Boolean {
        if (px < x0 || px > x1 || py < y0 || py > y1) return false
        val dx = maxOf(x0 + r - px, px - (x1 - r), 0.0)
        val dy = maxOf(y0 + r - py, py - (y1 - r), 0.0)
        return dx * dx + dy * dy <= r * r
    }

    private fun shoot(cell: Double, light: Light, phase: Double, blueFinders: Boolean = true, at: Pair<Int, Int>? = null): Shot {
        val n = matrix.width
        val side = n * cell
        val pad = 12.0 / 160.0 * side
        val plate = side + 2 * pad
        val ox = (at?.first ?: ((fw - plate) / 2).toInt()) + phase
        val oy = (at?.second ?: ((fh - plate) / 2).toInt()) + phase
        val qx = ox + pad
        val qy = oy + pad
        val finders = listOf(0 to 0, n - 7 to 0, 0 to n - 7)
        fun colour(px: Double, py: Double): Int {
            if (!inRound(px, py, ox, oy, ox + plate, oy + plate, pad / 2)) return 0xf2f2f4
            val mx = ((px - qx) / cell).let { kotlin.math.floor(it).toInt() }
            val my = ((py - qy) / cell).let { kotlin.math.floor(it).toInt() }
            if (mx < 0 || my < 0 || mx >= n || my >= n) return 0xffffff
            val f = finders.firstOrNull { (fx, fy) -> mx >= fx && mx < fx + 7 && my >= fy && my < fy + 7 }
            if (f != null) {
                if (!blueFinders) return if (matrix.get(mx, my)) ink else 0xffffff
                val (fx, fy) = f
                val x0 = qx + fx * cell
                val y0 = qy + fy * cell
                val ring = inRound(px, py, x0, y0, x0 + 7 * cell, y0 + 7 * cell, 2.4 * cell) && !inRound(px, py, x0 + cell, y0 + cell, x0 + 6 * cell, y0 + 6 * cell, 1.4 * cell)
                val eye = inRound(px, py, x0 + 2 * cell, y0 + 2 * cell, x0 + 5 * cell, y0 + 5 * cell, cell)
                return if (ring || eye) blue else 0xffffff
            }
            if (!matrix.get(mx, my)) return 0xffffff
            val cx = qx + (mx + 0.5) * cell
            val cy = qy + (my + 0.5) * cell
            val r = 0.43 * cell
            return if ((px - cx) * (px - cx) + (py - cy) * (py - cy) <= r * r) ink else 0xffffff
        }
        val k = 4
        val out = IntArray(fw * fh) { 0xf2f2f4 }
        val x0 = maxOf(0, ox.toInt() - 1)
        val y0 = maxOf(0, oy.toInt() - 1)
        val x1 = minOf(fw, (ox + plate).toInt() + 2)
        val y1 = minOf(fh, (oy + plate).toInt() + 2)
        for (y in y0 until y1) for (x in x0 until x1) {
            var r = 0
            var g = 0
            var b = 0
            for (sy in 0 until k) for (sx in 0 until k) {
                val c = colour(x + (sx + 0.5) / k, y + (sy + 0.5) / k)
                r += c shr 16 and 0xff
                g += c shr 8 and 0xff
                b += c and 0xff
            }
            val m = k * k
            out[y * fw + x] = (r / m shl 16) or (g / m shl 8) or (b / m)
        }
        val image = when (light) {
            Light.CLEAN -> out
            Light.WASHED -> wash(blur(out), 0.72, 62.0)
            Light.GLARE -> wash(blur(blur(out)), 0.55, 105.0)
        }
        return Shot(cell, light, phase, image, Area(ox.toInt(), oy.toInt(), (ox + plate).toInt() + 1, (oy + plate).toInt() + 1))
    }

    private fun blur(px: IntArray): IntArray {
        val w = intArrayOf(1, 2, 1, 2, 4, 2, 1, 2, 1)
        val out = px.copyOf()
        for (y in 1 until fh - 1) for (x in 1 until fw - 1) {
            var r = 0
            var g = 0
            var b = 0
            for (j in 0 until 9) {
                val c = px[(y + j / 3 - 1) * fw + x + j % 3 - 1]
                r += (c shr 16 and 0xff) * w[j]
                g += (c shr 8 and 0xff) * w[j]
                b += (c and 0xff) * w[j]
            }
            out[y * fw + x] = (r / 16 shl 16) or (g / 16 shl 8) or (b / 16)
        }
        return out
    }

    private fun wash(px: IntArray, k: Double, lift: Double): IntArray = IntArray(px.size) { i ->
        val f = { v: Int -> (v * k + lift).toInt().coerceIn(0, 255) }
        val c = px[i]
        (f(c shr 16 and 0xff) shl 16) or (f(c shr 8 and 0xff) shl 8) or f(c and 0xff)
    }

    private fun yuv(px: IntArray): Yuv {
        val (w, h) = fw to fh
        val y = ByteArray(w * h)
        val luma = IntArray(w * h)
        for (i in px.indices) {
            val r = px[i] shr 16 and 0xff
            val gr = px[i] shr 8 and 0xff
            val b = px[i] and 0xff
            luma[i] = (77 * r + 150 * gr + 29 * b) shr 8
            y[i] = luma[i].toByte()
        }
        val row = w
        val u = ByteArray(row * (h / 2))
        val v = ByteArray(row * (h / 2))
        for (cy in 0 until h / 2) for (cx in 0 until w / 2) {
            var dr = 0.0
            var db = 0.0
            for ((dx, dy) in listOf(0 to 0, 1 to 0, 0 to 1, 1 to 1)) {
                val i = (cy * 2 + dy) * w + cx * 2 + dx
                dr += (px[i] shr 16 and 0xff) - luma[i]
                db += (px[i] and 0xff) - luma[i]
            }
            v[cy * row + cx * 2] = (128 + 0.713 * dr / 4).toInt().coerceIn(0, 255).toByte()
            u[cy * row + cx * 2] = (128 + 0.564 * db / 4).toInt().coerceIn(0, 255).toByte()
        }
        return Yuv(y, w, u, v, row, 2, w, h)
    }

    private fun around(a: Area): Area {
        val m = (a.right - a.left) / 8
        return Area(a.left - m, a.top - m, a.right + m, a.bottom + m)
    }

    private val shots: List<Shot> by lazy {
        listOf(3.5, 4.0, 5.0, 6.0).flatMap { c -> Light.values().toList().flatMap { l -> listOf(0.0, 0.5).map { p -> shoot(c, l, p) } } }
    }

    @Test
    fun the_desktop_code_reads_clean_and_washed_at_every_size_and_under_glare_from_five_pixels() {
        val lines = StringBuilder("readings · ${matrix.width} modules · Y read, . not read\n")
        lines.append("way".padEnd(34)).append(shots.joinToString(" ") { it.name.padEnd(17) }).append('\n')
        val whole = Area(0, 0, fw, fh)
        val before = shots.map { s -> Qr.decode(Qr.planes(yuv(s.argb), whole)!!, Qr.BEFORE) == link }
        lines.append("before: luma, hybrid, whole frame".padEnd(34)).append(before.joinToString(" ") { (if (it) "Y" else ".").padEnd(17) }).append('\n')
        val every = Plane.values().flatMap { pl -> listOf(true, false).flatMap { hy -> listOf(false, true).map { hard -> Way(pl, hy, hard) } } }
        for (way in every) {
            val got = shots.map { s -> Qr.decode(Qr.planes(yuv(s.argb), around(s.plate))!!, way) == link }
            lines.append("${way.plane} ${if (way.hybrid) "hybrid" else "global"}${if (way.hard) " hard" else ""}, box".padEnd(34)).append(got.joinToString(" ") { (if (it) "Y" else ".").padEnd(17) }).append('\n')
        }
        val camera = shots.map { s -> Qr.read(yuv(s.argb), around(s.plate)) == link }
        val photo = shots.map { s -> Qr.read(s.argb, fw, fh, whole) == link }
        lines.append("read, camera".padEnd(34)).append(camera.joinToString(" ") { (if (it) "Y" else ".").padEnd(17) }).append('\n')
        lines.append("read, photo".padEnd(34)).append(photo.joinToString(" ") { (if (it) "Y" else ".").padEnd(17) }).append('\n')
        println(lines)
        val held = shots.indices.filter { shots[it].light != Light.GLARE || shots[it].cell >= 5.0 }
        val missed = held.filter { !camera[it] || !photo[it] }.map { shots[it].name }
        assertTrue("not read: $missed", missed.isEmpty())
    }

    @Test
    fun a_frame_of_no_width_or_height_reads_nothing() {
        assertNull(Qr.read(Yuv(ByteArray(0), 0, ByteArray(0), ByteArray(0), 0, 2, 0, 720), Area(0, 0, 10, 10)))
        assertNull(Qr.read(Yuv(ByteArray(0), 1280, ByteArray(0), ByteArray(0), 1280, 2, 1280, 0), Area(0, 0, 10, 10)))
        assertNull(Qr.read(IntArray(0), 0, 0, Area(0, 0, 0, 0)))
    }

    @Test
    fun planes_shorter_than_their_frame_read_nothing() {
        val f = yuv(shoot(5.0, Light.CLEAN, 0.0).argb)
        assertNull(Qr.read(Yuv(f.y.copyOf(f.y.size - 1), f.yRow, f.u, f.v, f.uvRow, f.uvPixel, f.width, f.height), Area(0, 0, f.width, f.height)))
        assertNull(Qr.read(Yuv(f.y, f.width - 1, f.u, f.v, f.uvRow, f.uvPixel, f.width, f.height), Area(0, 0, f.width, f.height)))
        assertNull(Qr.read(IntArray(10), 4, 4, Area(0, 0, 4, 4)))
    }

    @Test
    fun a_frame_with_short_chroma_still_reads_a_black_code_by_luma() {
        val s = shoot(5.0, Light.CLEAN, 0.0, blueFinders = false)
        val f = yuv(s.argb)
        val p = Qr.planes(Yuv(f.y, f.yRow, ByteArray(3), ByteArray(3), f.uvRow, f.uvPixel, f.width, f.height), around(s.plate))!!
        assertNull(p.red)
        assertEquals(link, Qr.read(Yuv(f.y, f.yRow, ByteArray(3), ByteArray(3), f.uvRow, f.uvPixel, f.width, f.height), around(s.plate)))
    }

    @Test
    fun a_box_wholly_outside_the_frame_reads_the_whole_frame() {
        val s = shoot(5.0, Light.WASHED, 0.0)
        assertEquals(Area(0, 0, 1280, 720), Qr.clip(Area(2000, 2000, 2100, 2100), 1280, 720))
        assertEquals(link, Qr.read(yuv(s.argb), Area(-500, -500, -100, -100)))
    }

    @Test
    fun a_box_partly_outside_the_frame_is_clipped() {
        assertEquals(Area(0, 10, 300, 720), Qr.clip(Area(-40, 10, 300, 900), 1280, 720))
        val s = shoot(4.0, Light.WASHED, 0.0, at = 10 to 10)
        assertEquals(link, Qr.read(yuv(s.argb), Area(-60, -60, s.plate.right + 40, s.plate.bottom + 40)))
    }

    @Test
    fun a_code_the_box_misses_is_found_on_the_whole_frame() {
        val s = shoot(5.0, Light.CLEAN, 0.0, blueFinders = false, at = 40 to 40)
        assertEquals(link, Qr.read(yuv(s.argb), Area(900, 300, 1200, 600)))
    }

    @Test
    fun the_viewfinder_lands_in_the_buffer_for_each_rotation() {
        val crop = Area(100, 0, 1180, 720)
        assertEquals(Area(316, 144, 640, 360), Qr.box(crop, 0, 0.2f, 0.2f, 0.5f, 0.5f))
        assertEquals(Area(316, 360, 640, 576), Qr.box(crop, 90, 0.2f, 0.2f, 0.5f, 0.5f))
        assertEquals(Area(640, 360, 964, 576), Qr.box(crop, 180, 0.2f, 0.2f, 0.5f, 0.5f))
        assertEquals(Area(640, 144, 964, 360), Qr.box(crop, 270, 0.2f, 0.2f, 0.5f, 0.5f))
        assertEquals(Qr.box(crop, 0, 0.2f, 0.2f, 0.5f, 0.5f), Qr.box(crop, 45, 0.2f, 0.2f, 0.5f, 0.5f))
        assertEquals(Qr.box(crop, 90, 0.2f, 0.2f, 0.5f, 0.5f), Qr.box(crop, -270, 0.2f, 0.2f, 0.5f, 0.5f))
        assertEquals(crop, Qr.box(crop, 0, -0.3f, -0.3f, 1.4f, 1.4f))
    }
}
