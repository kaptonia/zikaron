package com.kaptonia.zikaron.app

import java.io.File
import java.io.RandomAccessFile

object Zone {
    private val places = listOf("/apex/com.android.tzdata/etc/tz/tzdata", "/system/usr/share/zoneinfo/tzdata")

    fun tzif(id: String): ByteArray? {
        for (p in places) {
            val f = File(p)
            if (!f.canRead()) continue
            val got = runCatching { find(f, id) }.getOrNull()
            if (got != null) return got
        }
        return null
    }

    private fun find(f: File, id: String): ByteArray? {
        RandomAccessFile(f, "r").use { r ->
            val head = ByteArray(12)
            r.readFully(head)
            if (!String(head, Charsets.US_ASCII).startsWith("tzdata")) return null
            val index = r.readInt()
            val data = r.readInt()
            r.readInt()
            val entry = 52
            val count = (data - index) / entry
            val name = ByteArray(40)
            for (i in 0 until count) {
                r.seek(index.toLong() + i.toLong() * entry)
                r.readFully(name)
                val n = String(name, Charsets.US_ASCII).trimEnd('\u0000')
                val at = r.readInt()
                val len = r.readInt()
                if (n == id) {
                    val out = ByteArray(len)
                    r.seek(data.toLong() + at)
                    r.readFully(out)
                    return out
                }
            }
        }
        return null
    }
}
