package com.kaptonia.zikaron.app

import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.io.File
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import java.nio.file.Files as Disk
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test

class TakeTest {
    private class Node(override val name: String, val body: ByteArray? = null, val inside: List<Node>? = null, override val away: Boolean = false, val shut: Boolean = false, override val size: Long = body?.size?.toLong() ?: -1) : Leaf {
        override val dir get() = body == null

        override fun kids(): List<Leaf>? = inside

        override fun open(): InputStream? = if (shut) null else ByteArrayInputStream(body)
    }

    private fun file(name: String, text: String = name) = Node(name, text.toByteArray())

    private fun into(root: Node): File = File(Disk.createTempDirectory("zk").toFile(), root.name).also { takeTree(root, it) }

    @Test
    fun aNameIsKeptAsItIsButForWhatNoFileMayHold() {
        assertEquals("海边 夜景.jpg", fileName("海边 夜景.jpg"))
        assertEquals("a_b", fileName("a/b"))
        assertEquals("a_b", fileName("a\u0000b"))
        for (none in listOf(null, "", "  ", ".", "..")) assertEquals("file", fileName(none))
    }

    @Test
    fun aFolderComesInWholeWithEveryNameAndEmptyFolder() {
        val got = into(Node("set", inside = listOf(file("a.txt"), Node("空", inside = emptyList()), Node("in", inside = listOf(file("b c.txt"))))))
        assertEquals("a.txt", File(got, "a.txt").readText())
        assertEquals("b c.txt", File(got, "in/b c.txt").readText())
        assertTrue(File(got, "空").isDirectory)
    }

    @Test
    fun aFolderWithOneItemThatCannotBeReadIsNotTakenAndTheItemIsNamed() {
        val odd = mapOf(
            "set/in/gone.txt" to Node("set", inside = listOf(file("a"), Node("in", inside = listOf(Node("gone.txt", ByteArray(1), shut = true))))),
            "set/twice" to Node("set", inside = listOf(file("twice"), file("twice"))),
            "set/cloud" to Node("set", inside = listOf(Node("cloud", ByteArray(0), away = true))),
            "set/a/b" to Node("set", inside = listOf(file("a/b"))),
            "set/short" to Node("set", inside = listOf(Node("short", ByteArray(3), size = 9))),
            "set/shut" to Node("set", inside = listOf(Node("shut"))),
        )
        for ((at, root) in odd) try {
            into(root)
            fail("victim: one whose folder is signed without $at")
        } catch (e: Untaken) {
            assertEquals("odd", e.kind)
            assertEquals(at, e.raw)
        }
    }

    @Test
    fun whatIsStoredHalfwayIsRemovedAndSaid() {
        var dropped = 0
        val whole = ByteArrayOutputStream()
        val bytes = ByteArray(200_000) { it.toByte() }
        assertEquals(Stored.Done, store({ whole }, { ByteArrayInputStream(bytes) }, { dropped++ }))
        assertArrayEquals(bytes, whole.toByteArray())
        assertEquals(0, dropped)
        val full = object : OutputStream() {
            var n = 0

            override fun write(b: Int) = throw IOException("one byte")

            override fun write(b: ByteArray, off: Int, len: Int) {
                n += len
                if (n > 70_000) throw IOException("write failed: ENOSPC (No space left on device)")
            }
        }
        val got = store({ full }, { ByteArrayInputStream(bytes) }, { dropped++ })
        assertTrue(got is Stored.Failed && "ENOSPC" in got.raw)
        assertEquals("victim: one who finds an empty backup under the right name", 1, dropped)
        assertTrue(store({ null }, { ByteArrayInputStream(bytes) }, { dropped++ }) is Stored.Failed)
        assertEquals(2, dropped)
    }

    @Test
    fun whyAFileDidNotComeInIsToldApart() {
        assertEquals("space", untaken(IOException("write failed", IOException("ENOSPC (No space left on device)"))).kind)
        assertEquals("perm", untaken(SecurityException("no")).kind)
        assertEquals("gone", untaken(java.io.FileNotFoundException("x")).kind)
        assertFalse(untaken(IOException()).raw.isEmpty())
    }

    @Test
    fun aShotIsNamedByItsMomentAndItsOwnTimeIsReadOnlyWhenWhole() {
        assertEquals("IMG_20261228_141207.jpg", shotName(java.time.LocalDateTime.of(2026, 12, 28, 14, 12, 7)))
        assertEquals("2026-12-28 14:12:07", shotAt("2026:12:28 14:12:07"))
        for (none in listOf(null, "", "0000:00:00 00:00:00", "2026-12-28")) assertEquals("", shotAt(none))
    }

    @Test
    fun aLongNameKeepsItsEnding() {
        assertEquals("short.jpg", middle("short.jpg", 20))
        val cut = middle("a very long name of a photo taken by the sea.jpg", 20)
        assertTrue(cut.endsWith("he sea.jpg".takeLast(8)) && "…" in cut && wide(cut) <= 20)
        assertTrue(wide(middle("海边夜景海边夜景海边夜景海边夜景.jpg", 20)) <= 20)
    }
}
