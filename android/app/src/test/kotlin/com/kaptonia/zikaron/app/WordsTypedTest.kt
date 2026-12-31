package com.kaptonia.zikaron.app

import org.junit.Assert.assertEquals
import org.junit.Test

class WordsTypedTest {
    private val twelve = (1..12).map { "w$it" }

    @Test
    fun aWholePhrasePastedInAnyCellIsSpreadFromThere() {
        assertEquals(twelve, wordsTyped(emptyWords(), 0, twelve.joinToString(" ")).first)
        assertEquals(twelve, wordsTyped(emptyWords(), 0, twelve.joinToString("\n  ") { it.uppercase() }).first)
        val late = wordsTyped(emptyWords(), 10, "a b c d").first
        assertEquals(listOf("a", "b"), late.takeLast(2))
        assertEquals(12, late.size)
    }

    @Test
    fun aSpaceAfterAWordMovesOnAndNeverPastTheLast() {
        assertEquals(1, wordsTyped(emptyWords(), 0, "grab ").second)
        assertEquals(null, wordsTyped(emptyWords(), 0, "grab").second)
        assertEquals(null, wordsTyped(emptyWords(), 11, "grab ").second)
        assertEquals("grab", wordsTyped(emptyWords(), 0, "Grab ").first[0])
    }
}
