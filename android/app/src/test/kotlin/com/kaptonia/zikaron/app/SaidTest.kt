package com.kaptonia.zikaron.app

import org.junit.Assert.assertEquals
import org.junit.Test

class SaidTest {
    private val full = Trouble("ENOSPC", "no room", "free some", "", "")
    private val other = Trouble("", "refused", "", "", "")

    @Test
    fun aFailureNoScreenIsDrawingIsSaid() {
        val t = Troubles()
        t.put("queue", full)
        assertEquals("not judged before the screens have what came with it", emptyList<Trouble>(), t.unseen())
        t.land()
        assertEquals("victim: one whose record was not queued, and whose screen says nothing", listOf(full), t.unseen())
        assertEquals("said once", emptyList<Trouble>(), t.unseen())
        assertEquals("the page still has it when they come back", full, t.peek("queue"))
    }

    @Test
    fun aFailureOnTheScreenThatDrawsItIsNotSaidTwice() {
        val t = Troubles()
        t.draws("send", true)
        t.put("send", full)
        t.land()
        assertEquals(emptyList<Trouble>(), t.unseen())
        t.draws("send", false)
        t.land()
        assertEquals("they read it before they left", emptyList<Trouble>(), t.unseen())
    }

    @Test
    fun aFailureThatComesAfterThePageWasLeftIsSaid() {
        val t = Troubles()
        t.draws("kit", true)
        t.draws("kit", true)
        t.draws("kit", false)
        t.put("kit", full)
        t.land()
        assertEquals("one of two pages still draws it", emptyList<Trouble>(), t.unseen())
        t.draws("kit", false)
        t.put("kit", other)
        t.land()
        assertEquals("victim: one who left the page and never learns the package was not made", listOf(other), t.unseen())
    }

    @Test
    fun whatAScreenTookOrClearedIsNotSaid() {
        val t = Troubles()
        t.put("pinchange", full)
        t.put("chain", other)
        t.land()
        assertEquals(full, t.take("pinchange"))
        t.remove("chain")
        assertEquals(emptyList<Trouble>(), t.unseen())
        t.put("chain", other)
        t.clear()
        t.land()
        assertEquals("nothing of an open ledger is said over the lock", emptyList<Trouble>(), t.unseen())
        assertEquals(null, t.peek("chain"))
    }

    @Test
    fun aRowWithNoWordsOfItsOwnIsNamedByItsKind() {
        val bare = rowFace("", "Create ledger", "#0", "2026-12-29 03:53")
        assertEquals("victim: one who picks what goes into a package and meets a row with no name", "Create ledger" to "#0 \u00b7 2026-12-29 03:53", bare.title to bare.sub)
        val named = rowFace("dusk.jpg", "Record", "#1", null, "")
        assertEquals("dusk.jpg" to "#1 \u00b7 Record", named.title to named.sub)
        assertEquals("" , rowFace(" ", "Note").sub)
    }
}
