package com.kaptonia.zikaron.app

import com.google.zxing.BinaryBitmap
import com.google.zxing.DecodeHintType
import com.google.zxing.PlanarYUVLuminanceSource
import com.google.zxing.common.GlobalHistogramBinarizer
import com.google.zxing.common.HybridBinarizer
import com.google.zxing.qrcode.QRCodeReader

class Yuv(val y: ByteArray, val yRow: Int, val u: ByteArray, val v: ByteArray, val uvRow: Int, val uvPixel: Int, val width: Int, val height: Int)

data class Area(val left: Int, val top: Int, val right: Int, val bottom: Int)

class Gray(val bytes: ByteArray, val width: Int, val height: Int)

class Planes(val luma: Gray, val red: Gray?)

enum class Plane { LUMA, RED }

data class Way(val plane: Plane, val hybrid: Boolean, val hard: Boolean)

object Qr {
    val BEFORE = Way(Plane.LUMA, hybrid = true, hard = false)

    val WAYS: List<Way> = listOf(
        Way(Plane.LUMA, hybrid = false, hard = false),
        Way(Plane.RED, hybrid = true, hard = false),
        BEFORE,
    )

    fun read(f: Yuv, box: Area): String? {
        val p = planes(f, box) ?: return null
        first(p)?.let { return it }
        if (p.luma.width == f.width && p.luma.height == f.height) return null
        return decode(PlanarYUVLuminanceSource(f.y, f.yRow, f.height, 0, 0, f.width, f.height, false), BEFORE)
    }

    fun read(argb: IntArray, width: Int, height: Int, box: Area): String? = planes(argb, width, height, box)?.let { first(it) }

    fun first(p: Planes, ways: List<Way> = WAYS): String? {
        for (way in ways) decode(p, way)?.let { return it }
        return null
    }

    fun decode(p: Planes, way: Way): String? {
        val g = (if (way.plane == Plane.RED) p.red else p.luma) ?: return null
        return decode(PlanarYUVLuminanceSource(g.bytes, g.width, g.height, 0, 0, g.width, g.height, false), way)
    }

    private fun decode(src: PlanarYUVLuminanceSource, way: Way): String? {
        val bin = if (way.hybrid) HybridBinarizer(src) else GlobalHistogramBinarizer(src)
        val hints = if (way.hard) mapOf(DecodeHintType.TRY_HARDER to true) else null
        return try {
            QRCodeReader().decode(BinaryBitmap(bin), hints).text
        } catch (e: Exception) {
            null
        }
    }

    fun clip(box: Area, width: Int, height: Int): Area {
        val b = Area(box.left.coerceIn(0, width), box.top.coerceIn(0, height), box.right.coerceIn(0, width), box.bottom.coerceIn(0, height))
        return if (b.right > b.left && b.bottom > b.top) b else Area(0, 0, width, height)
    }

    fun planes(f: Yuv, box: Area): Planes? {
        val (w, h) = f.width to f.height
        if (w <= 0 || h <= 0 || f.yRow < w || f.y.size.toLong() < (h - 1).toLong() * f.yRow + w) return null
        val b = clip(box, w, h)
        val bw = b.right - b.left
        val bh = b.bottom - b.top
        val luma = ByteArray(bw * bh)
        for (y in 0 until bh) System.arraycopy(f.y, (b.top + y) * f.yRow + b.left, luma, y * bw, bw)
        val need = ((h + 1) / 2 - 1).toLong() * f.uvRow + ((w + 1) / 2 - 1).toLong() * f.uvPixel + 1
        val chroma = f.uvRow > 0 && f.uvPixel > 0 && f.u.size >= need && f.v.size >= need
        val red = if (!chroma) null else ByteArray(bw * bh).also { out ->
            for (y in 0 until bh) {
                val fy = b.top + y
                val row = (fy / 2) * f.uvRow
                for (x in 0 until bw) {
                    val fx = b.left + x
                    val yy = luma[y * bw + x].toInt() and 0xff
                    val vv = (f.v[row + (fx / 2) * f.uvPixel].toInt() and 0xff) - 128
                    out[y * bw + x] = (yy + (1436 * vv shr 10)).coerceIn(0, 255).toByte()
                }
            }
        }
        return Planes(Gray(luma, bw, bh), red?.let { Gray(it, bw, bh) })
    }

    fun planes(argb: IntArray, width: Int, height: Int, box: Area): Planes? {
        if (width <= 0 || height <= 0 || argb.size.toLong() < width.toLong() * height) return null
        val b = clip(box, width, height)
        val bw = b.right - b.left
        val bh = b.bottom - b.top
        val luma = ByteArray(bw * bh)
        val red = ByteArray(bw * bh)
        for (y in 0 until bh) for (x in 0 until bw) {
            val p = argb[(b.top + y) * width + b.left + x]
            val r = p shr 16 and 0xff
            val g = p shr 8 and 0xff
            val bl = p and 0xff
            luma[y * bw + x] = ((77 * r + 150 * g + 29 * bl) shr 8).toByte()
            red[y * bw + x] = r.toByte()
        }
        return Planes(Gray(luma, bw, bh), Gray(red, bw, bh))
    }

    fun box(crop: Area, rotation: Int, u0: Float, v0: Float, u1: Float, v1: Float): Area {
        val cw = (crop.right - crop.left).toFloat()
        val ch = (crop.bottom - crop.top).toFloat()
        val at = { u: Float, v: Float ->
            val (a, b) = when (((rotation % 360) + 360) % 360) {
                90 -> v to 1f - u
                180 -> 1f - u to 1f - v
                270 -> 1f - v to u
                else -> u to v
            }
            crop.left + a * cw to crop.top + b * ch
        }
        val (x0, y0) = at(u0.coerceIn(0f, 1f), v0.coerceIn(0f, 1f))
        val (x1, y1) = at(u1.coerceIn(0f, 1f), v1.coerceIn(0f, 1f))
        return Area(minOf(x0, x1).toInt(), minOf(y0, y1).toInt(), kotlin.math.ceil(maxOf(x0, x1)).toInt(), kotlin.math.ceil(maxOf(y0, y1)).toInt())
    }
}
