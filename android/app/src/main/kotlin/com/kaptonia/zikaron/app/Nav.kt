package com.kaptonia.zikaron.app

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue

data class Place(val page: String, val arg: String = "")

val AUTHOR_TABS = listOf("home", "works", "grants", "verify", "settings")

val GRANTEE_TABS = listOf("home", "held", "verify", "settings")

fun tabsOf(role: String): List<String> = if (role == "grantee") GRANTEE_TABS else AUTHOR_TABS

private val PAGES_OF: Map<String, List<String>> = buildMap {
    fun put(pages: String, vararg places: String) = places.forEach { put(it, pages.split(' ')) }
    put("home", "home")
    put("works", "works", "work", "recordqr")
    put("ledger", "ledger", "entry", "check", "note", "notepick", "olddata")
    put("alerts", "notices")
    put("grants", "grants", "grant", "newgrant", "relicensed")
    put("held grants", "relicense")
    put("held", "held", "heldone", "addheld")
    put("verify", "verify", "kitread", "grantread", "bookread", "bookentry", "bookface")
    put("kit", "kitnew", "kits", "kitone", "linkcode", "publish", "clean")
    put("kit ledger", "kitpick")
    put("code", "reccode")
    put("persona", "identity", "faceaccount", "facekey")
    put("settings persona", "reroot")
    put("send settings", "keys", "rotate")
    put(
        "settings", "settings", "security", "pinchange", "restore", "keysnew", "keysin", "keyout", "words", "signin", "addressqr", "net", "chain", "netadd", "proxy",
        "lang", "look", "notify", "about", "ownlicence", "parts", "part", "data", "dataadv", "backup", "fullrestore",
    )
}

private val CARDS = mapOf("newgrant" to "grant", "relicense" to "grant", "rotate" to "rotate", "reroot" to "reroot")

fun cardOf(place: String): String = CARDS[place].orEmpty()

val PLACES: Set<String> = PAGES_OF.keys

fun snapsOf(place: String): List<String> = PAGES_OF.getValue(place)

fun snapOf(place: String): String = snapsOf(place).last()

fun asked(open: Boolean, absent: Boolean, sending: Boolean, recording: Boolean, place: String): List<String> {
    val here = if (open) snapsOf(place) else emptyList()
    val before = buildList {
        add("vault")
        add("shell")
        if (open || absent) add("wizard")
        if (open && sending) add("send")
        if (open && recording) add("record")
    }
    return before.filter { it !in here } + here
}

class Nav {
    var tab by mutableStateOf("home")
        private set
    private var stacks by mutableStateOf<Map<String, List<Place>>>(emptyMap())
    var how by mutableStateOf("fade")
        private set
    var toTop by mutableIntStateOf(0)
        private set

    val here: Place get() = stacks[tab]?.lastOrNull() ?: Place(tab)

    val root: Boolean get() = stacks[tab].isNullOrEmpty()

    fun depth(): Int = stacks[tab]?.size ?: 0

    fun push(p: Place) {
        how = "in"
        stacks = stacks + (tab to (stacks[tab].orEmpty() + p))
    }

    fun swap(p: Place) {
        how = "in"
        stacks = stacks + (tab to (stacks[tab].orEmpty().dropLast(1) + p))
    }

    fun pop(): Boolean {
        val s = stacks[tab].orEmpty()
        if (s.isEmpty()) return false
        how = "out"
        stacks = stacks + (tab to s.dropLast(1))
        return true
    }

    fun go(to: String) {
        if (to == tab) {
            if (root) toTop++ else {
                how = "out"
                stacks = stacks - tab
            }
            return
        }
        how = "fade"
        tab = to
    }

    fun open(to: String, vararg pages: Place) {
        how = "fade"
        tab = to
        stacks = stacks + (to to pages.toList())
    }

    fun back(): Boolean {
        if (pop()) return true
        if (tab == "home") return false
        how = "fade"
        tab = "home"
        return true
    }

    fun seat(role: String) {
        if (tab !in tabsOf(role)) open("home")
    }

    fun reset() {
        how = "fade"
        tab = "home"
        stacks = emptyMap()
    }
}
