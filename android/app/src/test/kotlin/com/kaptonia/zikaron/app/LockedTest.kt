package com.kaptonia.zikaron.app

import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class LockedTest {
    @Test
    fun onceLockedNoPageAndNothingTypedIsLeft() {
        val ui = Ui()
        assertTrue(ui.bare())
        ui.wiz.first = "Kx7mPq2w"
        ui.wiz.shown = List(12) { "grab" }
        ui.wiz.answers = listOf("grab", "", "")
        ui.wiz.password = "p"
        ui.wiz.import.words = List(12) { "grab" }
        ui.wiz.import.hex = "0x01"
        ui.wiz.import.password = "p"
        ui.wiz.import.filePassword = "p"
        ui.backup.password = "p"
        ui.backup.again = "p"
        ui.backup.pin = "1"
        ui.backup.ready = File("b")
        ui.restorePassword = "p"
        ui.pc.old = "1"
        ui.pc.first = "1"
        ui.pc.typed = "1"
        ui.pc.bio = "1"
        ui.note.text = "n"
        ui.cap.name = "n"
        ui.cap.identity = "0x"
        ui.lift("newwork")
        ui.ask("quit", "x")
        ui.cover(Place("photo", "0x1"))
        ui.nav.go("settings")
        ui.nav.push(Place("security"))
        ui.scan.on = "live"
        ui.deal.grantee = "0x"
        ui.held.code = "zikaron-grant:"
        ui.check.code = "zikaron-grant:"
        ui.other.who = "0x"
        ui.pack.note = "n"
        ui.fresh.shown = List(12) { "grab" }
        ui.fresh.answers = listOf("grab", "", "")
        ui.face.consent = "c"
        ui.own.password = "p"
        ui.net.second = "key"
        ui.net.cells = listOf("h", "1", "u", "p")
        ui.store.password = "p"
        ui.pinAsk = PinAsk("t", "") { _, _ -> }
        assertFalse(ui.bare())
        ui.locked()
        assertTrue("victim: one whose phone is picked up while locked", ui.bare())
        assertEquals(null, ui.backup.ready)
        assertEquals("and the page one was on is kept", "security", ui.nav.here.page)
    }

    @Test
    fun theGateForgetsWhatWasTypedWhenItOpens() {
        val g = Gate()
        g.leaf("file")
        g.pin = "1"
        g.first = "1"
        g.password = "p"
        g.words = List(12) { "grab" }
        g.clear()
        assertTrue(g.blank())
        assertEquals("", g.page)
    }
}
