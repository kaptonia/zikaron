package com.kaptonia.zikaron.app

import java.io.ByteArrayOutputStream
import java.io.File
import java.io.IOException
import java.io.OutputStream
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

private class Fake(private val held: MutableMap<String, Any> = linkedMapOf(), private val breaksAt: String = "") : Shelf {
    var made = 0

    override fun names(): Set<String> = held.keys.toSet()

    override fun file(name: String): Slot = Slot({
        made++
        if (name == breaksAt) object : OutputStream() {
            override fun write(b: Int) = throw IOException("No space left on device")
        } else ByteArrayOutputStream().also { held[name] = it }
    }, { held.remove(name) })

    override fun room(name: String): Pair<Shelf, () -> Unit> {
        val inside = Fake(breaksAt = breaksAt)
        held[name] = inside
        return inside to { held.remove(name) }
    }
}

class OutTest {
    @get:Rule
    val dir = TemporaryFolder()

    private fun files(vararg names: String): List<File> = names.map { n -> dir.newFile(n).apply { writeText("bytes of $n") } }

    @Test
    fun aNameAlreadyThereLeavesTheFolderAsItWas() {
        val shelf = Fake(linkedMapOf("Dusk.jpg" to "someone's"))
        assertEquals(0 to null, shelve(files("a.jpg", "dusk.jpg"), shelf))
        assertEquals("victim: one whose own file of that name was written over", 0, shelf.made)
        assertEquals(setOf("Dusk.jpg"), shelf.names())
    }

    @Test
    fun aWriteThatFailsHalfwayTakesBackWhatItWrote() {
        val shelf = Fake(linkedMapOf("mine" to "kept"), breaksAt = "c.jpg")
        val (n, raw) = shelve(files("a.jpg", "b.jpg", "c.jpg"), shelf)
        assertEquals(0, n)
        assertTrue(raw.orEmpty().contains("No space left"))
        assertEquals("victim: one left with part of the originals and told nothing was taken out", setOf("mine"), shelf.names())
    }

    @Test
    fun aFolderGoesOutWithWhatIsInIt() {
        val top = dir.newFolder("kit")
        File(top, "entries").mkdir()
        File(top, "manifest.json").writeText("{}")
        File(top, "entries/0.json").writeText("{}")
        val shelf = Fake()
        assertEquals(2 to "", shelve(listOf(top), shelf))
        assertEquals(setOf("kit"), shelf.names())
    }
}
