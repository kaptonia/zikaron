package com.kaptonia.zikaron.app

import org.junit.Assert.assertEquals
import org.junit.Test

class PinTest {
    @Test
    fun fullWidthIsTurnedAndOnlyLettersAndDigitsAreTakenUpToEight() {
        assertEquals("Kx7mPq2w", pinTyped("Kx7mPq2w"))
        assertEquals("Kx7mPq2w", pinTyped("Ｋｘ７ｍＰｑ２ｗ"))
        assertEquals("Kx7mPq2w", pinTyped(" Kx7m-Pq2w 99"))
        assertEquals("", pinTyped("口令·"))
        assertEquals("ab", pinTyped("aéb"))
    }

    @Test
    fun aPasswordIsJudgedWithEverySpaceItHas() {
        assertEquals(true, pwFit("a b c d ", "a b c d "))
        assertEquals("victim: one whose desktop backup opens only with the space typed there", false, pwFit("a b c d ", "a b c d"))
        assertEquals(false, pwFit("seven c", "seven c"))
    }
}
