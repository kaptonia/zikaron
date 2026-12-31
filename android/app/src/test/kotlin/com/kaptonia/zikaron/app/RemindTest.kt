package com.kaptonia.zikaron.app

import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class RemindTest {
    @Test
    fun everyPlaceANoticeCanNameIsOnePlaceTheAppOpens() {
        val source = File("../../crates/app/src/handset/lookout.rs").readText().substringBefore("#[cfg(test)]")
        val go = Regex(""""(\w+)"(?:\.to_string\(\))?, (?:true|false|acts)\)|format!\("(\w+):\{\w+}"\), (?:true|false)\)|, "(\w+)"\)(?:, \(|])""")
        val names = go.findAll(source).map { m -> m.groupValues.drop(1).first { it.isNotEmpty() } }.toSet()
        assertEquals(setOf("grant", "held", "entry", "rotate", "net", "about", "ledger"), names)
        for (n in names) assertTrue("victim: one who taps a notice and is left where they were: $n", listOf("author", "grantee").any { placeFor("$n:0x1", it) != null })
    }

    @Test
    fun eachNoticeOpensAPageThereIsForThatSeat() {
        for (go in listOf("grant:0x1", "held:0x1", "entry:0x1", "rotate", "net", "about", "ledger")) for (role in listOf("author", "grantee")) {
            val (tab, pages) = placeFor(go, role) ?: continue
            assertTrue("$go for $role: no tab $tab", tab in tabsOf(role))
            for (p in pages) assertTrue("$go for $role: no page ${p.page}", p.page in PLACES)
        }
        assertEquals(Place("heldone", "0x1"), placeFor("held:0x1", "grantee")?.second?.last())
        assertEquals(Place("rotate"), placeFor("rotate", "author")?.second?.last())
    }

    @Test
    fun aNoticeForTheOtherSeatOrOfNoKnownKindOpensNothing() {
        assertNull("victim: one sent to a page that seat does not have", placeFor("held:0x1", "author"))
        assertNull(placeFor("anything", "author"))
    }

    @Test
    fun aResultSaidOnItsOwnPageIsNotSaidTwice() {
        for (kind in listOf("verify", "check", "book", "diligence")) for (p in resultOf(kind).orEmpty()) assertTrue("$kind: $p", p in PLACES)
        assertNull(resultOf("anchor"))
    }
}
