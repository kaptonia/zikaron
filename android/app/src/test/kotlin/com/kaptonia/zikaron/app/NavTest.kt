package com.kaptonia.zikaron.app

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class NavTest {
    @Test
    fun backLeavesTheInnermostPageThenTheTabThenTheApp() {
        val n = Nav()
        n.go("settings")
        n.push(Place("security"))
        n.push(Place("pinchange"))
        assertTrue(n.back())
        assertEquals("security", n.here.page)
        assertTrue(n.back())
        assertEquals("settings", n.here.page)
        assertTrue(n.back())
        assertEquals("home", n.here.page)
        assertFalse("the system takes the next back", n.back())
    }

    @Test
    fun eachTabKeepsItsOwnPagesAndTheTabPressedAgainGoesToItsRoot() {
        val n = Nav()
        n.push(Place("ledger"))
        n.go("works")
        n.push(Place("work", "0x1"))
        n.go("home")
        assertEquals("ledger", n.here.page)
        n.go("home")
        assertTrue(n.root)
        val top = n.toTop
        n.go("home")
        assertEquals(top + 1, n.toTop)
        n.go("works")
        assertEquals("0x1", n.here.arg)
    }

    @Test
    fun aSeatWithoutTheTabGoesHome() {
        val n = Nav()
        n.go("works")
        n.seat("grantee")
        assertEquals("home", n.tab)
        n.go("settings")
        n.seat("grantee")
        assertEquals("settings", n.tab)
    }
}
