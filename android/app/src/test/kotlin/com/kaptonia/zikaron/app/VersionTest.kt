package com.kaptonia.zikaron.app

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class VersionTest {
    private fun of(product: String, small: Int): String = System.getProperty("zikaron.androidVersion.$product.$small") ?: error("the build script gave no version for $product small $small")

    private fun code(product: String, small: Int): Int = of(product, small).substringBefore(' ').toInt()

    @Test
    fun a_release_is_the_product_version_itself() {
        assertEquals("20501 0.2.5", of("0.2.5", 0))
    }

    @Test
    fun a_small_version_says_its_fourth_number_and_outranks_the_release() {
        assertEquals("20502 0.2.5.1", of("0.2.5", 1))
        assertEquals("20599 0.2.5.98", of("0.2.5", 98))
        assertTrue(code("0.2.5", 1) > code("0.2.5", 0))
    }

    @Test
    fun the_next_product_version_starts_above_every_small_version_of_this_one() {
        assertEquals("20601 0.2.6", of("0.2.6", 0))
        assertTrue(code("0.2.6", 0) > code("0.2.5", 98))
    }

    @Test
    fun a_small_version_past_ninety_eight_is_refused_by_name() {
        for (n in listOf(-1, 99)) {
            val got = of("0.2.5", n)
            assertTrue(got, got.startsWith("refused: ") && got.contains("0 to 98") && got.contains("$n"))
        }
    }
}
