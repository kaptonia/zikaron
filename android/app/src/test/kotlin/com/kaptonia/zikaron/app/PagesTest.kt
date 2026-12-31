package com.kaptonia.zikaron.app

import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class PagesTest {
    @Test
    fun theContentPageIsAskedForLastSoTheEngineKnowsWhichIsOpen() {
        for (p in PLACES) {
            val all = asked(open = true, absent = false, sending = true, recording = true, place = p)
            assertEquals(snapOf(p), all.last())
            assertFalse("victim: one whose open card is never read on ($p)", all.last() in listOf("vault", "shell", "wizard", "send", "record"))
            assertEquals(all.size, all.toSet().size)
        }
    }

    @Test
    fun behindTheGateNoPageOfTheLedgerIsAskedFor() {
        assertEquals(listOf("vault", "shell"), asked(open = false, absent = false, sending = true, recording = true, place = "works"))
        assertFalse("home" in asked(open = false, absent = true, sending = false, recording = false, place = "home"))
    }

    @Test
    fun aPackageOfNothingIsNeverTakenForAPackageOfEverything() {
        assertNull("victim: one who unticks every record, presses Done and sends the whole ledger", chosenOf(emptySet(), 3))
        assertEquals(emptyList<String>(), chosenOf(setOf("a", "b", "c"), 3))
        assertEquals(listOf("a"), chosenOf(setOf("a"), 3))
        assertEquals("a ledger not counted yet is not a whole one", listOf("a"), chosenOf(setOf("a"), 0))
    }

    @Test
    fun aPictureOfFiftyMillionPointsIsReadInAStepThatFitsInMemory() {
        assertEquals(1, stillStep(4080, 3060))
        assertEquals("victim: one told there is no code in a picture the phone was too small to open", 2, stillStep(8160, 6120))
        assertEquals(4, stillStep(12000, 9000))
    }

    @Test
    fun everyCodeAScreenAnswersToIsOneTheEngineGives() {
        val engine = File("../../crates").walkTopDown().filter { it.extension == "rs" && "/src/" in it.path }.joinToString("") { it.readText() }
        val sources = File("src/main/kotlin/com/kaptonia/zikaron/app").listFiles { f -> f.extension == "kt" }.orEmpty()
        val ours = setOf("ENOSPC", "DEPRECATION")
        var seen = 0
        for (f in sources) for (m in Regex(""""([A-Z][A-Z0-9]*_[A-Z0-9_]+|[A-Z]{5,})"""").findAll(f.readText())) {
            val code = m.groupValues[1]
            if (code in ours) continue
            seen++
            assertTrue("victim: one refused and offered no way on, for the way on waits for a word nobody says: ${f.name} $code", "\"$code\"" in engine)
        }
        assertTrue("$seen", seen >= 4)
    }

    @Test
    fun aMirrorIsKnownByTheNameItIsWrittenUnder() {
        val name = Regex("""MANIFEST: &str = "([^"]+)"""").find(File("../../crates/zikaron-glue/src/mirror.rs").readText())!!.groupValues[1]
        assertEquals("victim: one whose other ledger's mirror is written over", name, MANIFEST)
        val mine = "0x" + "7b".repeat(32)
        assertFalse("a folder with no mirror in it is free to take", anothers(null, mine))
        assertFalse("this ledger's own mirror is topped up", anothers(mine.uppercase().replace("0X", "0x"), mine))
        for (theirs in listOf("0x" + "5a".repeat(32), "?", "")) assertTrue("victim: one whose other ledger's mirror is written over: $theirs", anothers(theirs, mine))
    }

    @Test
    fun aFailureSaidWhileASheetIsOpenIsSaidInTheSheet() {
        val ui = Ui()
        ui.say("before", bad = true)
        val opened = ui.toast?.id ?: -1
        assertEquals("what was said before the sheet opened is not the sheet's", null, ui.saidSince(opened))
        ui.say("kept")
        assertEquals(null, ui.saidSince(opened))
        ui.say("not saved", next = "another folder", raw = "EIO", bad = true)
        assertEquals("victim: one whose copy failed behind the sheet and saw nothing", Trouble("", "not saved", "another folder", "EIO", ""), ui.saidSince(opened))
        ui.hush(ui.toast!!.id)
        assertEquals(null, ui.saidSince(opened))
    }

    @Test
    fun whatIsSavedIsHandedOverUnderItsOwnKind() {
        val sources = File("src/main/kotlin/com/kaptonia/zikaron/app").listFiles { f -> f.extension == "kt" }.orEmpty()
        for (f in sources) for (l in f.readLines()) {
            assertFalse("victim: one whose second picture is saved as no picture (${f.name}): $l", "CreateDocument(" in l || ("createDocument(" in l && "OCTETS" in l))
        }
    }

    @Test
    fun everyPageAScreenGoesToIsOneThereIs() {
        val sources = File("src/main/kotlin/com/kaptonia/zikaron/app").listFiles { f -> f.extension == "kt" }.orEmpty()
        val to = Regex("""\b(?:go|push|swap|open)\(Place\("(\w+)"|nav\.open\("\w+", Place\("(\w+)"|to listOf\(Place\("(\w+)"""")
        var seen = 0
        for (f in sources) for (m in to.findAll(f.readText())) {
            val page = m.groupValues.drop(1).first { it.isNotEmpty() }
            assertTrue("victim: one whose app stops when they go there: ${f.name} goes to $page", page in PLACES)
            seen++
        }
        assertTrue("$seen", seen > 60)
    }
}
