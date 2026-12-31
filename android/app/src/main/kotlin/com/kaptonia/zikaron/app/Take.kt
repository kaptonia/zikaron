package com.kaptonia.zikaron.app

import java.io.File
import java.io.FileNotFoundException
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream

private const val PIECE = 1 shl 16

fun fileName(shown: String?): String {
    val c = shown.orEmpty().replace('/', '_').replace('\u0000', '_')
    return if (c.isBlank() || c == "." || c == "..") "file" else c
}

fun pour(from: InputStream, to: OutputStream, tick: (Long) -> Unit = {}): Long {
    val buf = ByteArray(PIECE)
    var sum = 0L
    while (true) {
        val n = from.read(buf)
        if (n < 0) return sum
        to.write(buf, 0, n)
        sum += n
        tick(sum)
    }
}

sealed interface Stored {
    data object Done : Stored
    data object Cancelled : Stored
    data class Failed(val raw: String) : Stored
}

fun store(open: () -> OutputStream?, from: () -> InputStream, drop: () -> Unit): Stored {
    val raw = try {
        val out = open() ?: throw IOException("no stream")
        out.use { o -> from().use { pour(it, o) } }
        return Stored.Done
    } catch (e: Exception) {
        e.message ?: e.toString()
    }
    runCatching { drop() }
    return Stored.Failed(raw)
}

class Untaken(val kind: String, val raw: String) : IOException(raw)

fun untaken(e: Throwable): Untaken {
    if (e is Untaken) return e
    val raw = e.message ?: e.toString()
    val causes = generateSequence(e) { it.cause }.take(6).toList()
    val kind = when {
        causes.any { it.message?.contains("ENOSPC") == true || it.message?.contains("No space left") == true } -> "space"
        causes.any { it is SecurityException } -> "perm"
        causes.any { it is FileNotFoundException } -> "gone"
        else -> "gone"
    }
    return Untaken(kind, raw)
}

interface Leaf {
    val name: String
    val dir: Boolean
    val away: Boolean
    val size: Long

    fun kids(): List<Leaf>?

    fun open(): InputStream?
}

fun takeTree(root: Leaf, into: File, tick: (Long) -> Unit = {}): Long {
    var sum = 0L
    fun odd(at: String): Nothing = throw Untaken("odd", at)
    fun walk(node: Leaf, at: String, dest: File) {
        if (!dest.mkdir() && !dest.isDirectory) throw IOException(dest.name)
        val kids = node.kids() ?: odd(at)
        val seen = HashSet<String>()
        for (k in kids) {
            val here = "$at/${k.name}"
            if (k.name.isEmpty() || k.name == "." || k.name == ".." || k.name.any { it == '/' || it == '\u0000' } || !seen.add(k.name)) odd(here)
            if (k.dir) {
                walk(k, here, File(dest, k.name))
                continue
            }
            if (k.away) odd(here)
            val input = try {
                k.open()
            } catch (e: Exception) {
                null
            } ?: odd(here)
            val got = File(dest, k.name).outputStream().use { out -> input.use { pour(it, out) { n -> tick(sum + n) } } }
            if (k.size >= 0 && got != k.size) odd(here)
            sum += got
        }
    }
    walk(root, root.name, into)
    return sum
}

interface Shelf {
    fun names(): Set<String>

    fun file(name: String): Slot

    fun room(name: String): Pair<Shelf, () -> Unit>
}

class Slot(val open: () -> OutputStream?, val drop: () -> Unit)

fun shelve(files: List<File>, shelf: Shelf): Pair<Int, String?> {
    val taken = shelf.names()
    if (files.any { f -> taken.any { it.equals(f.name, ignoreCase = true) } }) return 0 to null
    val made = ArrayList<() -> Unit>()
    var n = 0
    fun put(f: File, at: Shelf, top: Boolean) {
        if (f.isDirectory) {
            val (inside, drop) = at.room(f.name)
            if (top) made += drop
            for (k in f.listFiles().orEmpty().sortedBy { it.name }) put(k, inside, false)
            return
        }
        val spot = at.file(f.name)
        if (top) made += spot.drop
        val got = store(spot.open, { f.inputStream() }, {})
        if (got is Stored.Failed) throw IOException(got.raw)
        n++
    }
    return try {
        for (f in files) put(f, shelf, true)
        n to ""
    } catch (e: Exception) {
        made.asReversed().forEach { runCatching { it() } }
        0 to (e.message ?: e.toString()).ifEmpty { e.toString() }
    }
}
