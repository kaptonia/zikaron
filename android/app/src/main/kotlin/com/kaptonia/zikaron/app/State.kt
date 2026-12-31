package com.kaptonia.zikaron.app

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import org.json.JSONArray
import org.json.JSONObject

class Scan {
    var on by mutableStateOf("")
    var want = ""
    var fill: ((JSONObject) -> Unit)? = null
    var bad by mutableStateOf("")
    var hit by mutableStateOf(false)
    var slow by mutableStateOf(false)
    var torch by mutableStateOf(false)
    var lamp by mutableStateOf(false)
    var shut by mutableStateOf("")
    var url by mutableStateOf<JSONObject?>(null)

    fun clear() {
        on = ""
        want = ""
        fill = null
        bad = ""
        hit = false
        slow = false
        torch = false
        lamp = false
        shut = ""
    }
}

class Deal {
    var q by mutableStateOf("")
    var from by mutableStateOf("")
    var to by mutableStateOf("")
    var wq by mutableStateOf("")
    var wfrom by mutableStateOf("")
    var wto by mutableStateOf("")
    var aq by mutableStateOf("")
    var up by mutableStateOf("")
    var grantee by mutableStateOf("")
    var work by mutableStateOf("")
    var named by mutableStateOf("")
    var terms by mutableStateOf("")
    var file by mutableStateOf<Picked?>(null)
    var size by mutableStateOf("")
    var hashing by mutableStateOf(false)
    var span by mutableStateOf("30")
    var day by mutableStateOf("")
    var at by mutableStateOf(listOf("", ""))
    var lasts by mutableStateOf(listOf("", "", ""))
    var end by mutableStateOf("")
    var none by mutableStateOf(false)
    var alone by mutableStateOf(false)
    var scope by mutableStateOf("")
    var upstream by mutableStateOf("")
    var after by mutableStateOf(false)
    var case by mutableStateOf("")
    var caseName by mutableStateOf("")
    var code by mutableStateOf("")
    var original by mutableStateOf(false)
    var seal by mutableStateOf(false)
    var made by mutableStateOf<Picked?>(null)
    val told = mutableStateMapOf<String, Boolean>()

    val custom: Boolean get() = span == "x"

    fun form(): JSONObject = json(
        "grantee" to grantee, "work" to work, "terms" to terms, "termsFile" to if (file == null) null else terms, "upstream" to upstream, "scope" to scope, "exclusive" to alone,
        "days" to if (custom) 0 else span.toInt(), "none" to none, "day" to day, "at" to JSONArray(at), "lasts" to JSONArray(lasts), "end" to end,
    )

    fun blank() {
        up = ""
        grantee = ""
        work = ""
        named = ""
        terms = ""
        file = null
        size = ""
        hashing = false
        span = "30"
        day = ""
        at = listOf("", "")
        lasts = listOf("", "", "")
        end = ""
        none = false
        alone = false
        scope = ""
        upstream = ""
        after = false
    }

    fun clear() {
        blank()
        listOf<(String) -> Unit>({ q = it }, { from = it }, { to = it }, { wq = it }, { wfrom = it }, { wto = it }, { aq = it }, { case = it }, { caseName = it }, { code = it }).forEach { it("") }
        original = false
        seal = false
        made = null
        told.clear()
    }

    fun empty(): Boolean = listOf(grantee, work, terms, scope, upstream, case, code, q, wq, aq).all { it.isEmpty() } && file == null && made == null
}

class Held {
    var q by mutableStateOf("")
    var from by mutableStateOf("")
    var to by mutableStateOf("")
    var by by mutableStateOf("all")
    var note by mutableStateOf("")
    var issuer by mutableStateOf("")
    var code by mutableStateOf("")
    var file by mutableStateOf<Picked?>(null)
    var text by mutableStateOf("")
    var paths by mutableStateOf<List<String>>(emptyList())
    var up by mutableStateOf<Picked?>(null)
    var dir by mutableStateOf<Picked?>(null)
    var left by mutableStateOf<List<JSONObject>>(emptyList())
    var said by mutableStateOf("")

    fun add() {
        note = ""
        issuer = ""
        code = ""
        file = null
    }

    fun badge() {
        text = ""
        paths = emptyList()
    }

    fun clear() {
        add()
        badge()
        q = ""
        from = ""
        to = ""
        by = "all"
        up = null
        dir = null
        left = emptyList()
        said = ""
    }

    fun empty(): Boolean = listOf(q, note, issuer, code, text).all { it.isEmpty() } && file == null && up == null && dir == null
}

class Src(val name: String, val url: String = "", val file: Picked? = null) {
    fun cell(): JSONObject = if (url.isNotEmpty()) json("url" to url) else json("path" to file!!.file.path)
}

class Check {
    var tab by mutableStateOf("kit")
    var pack by mutableStateOf<Picked?>(null)
    var url by mutableStateOf("")
    var hash by mutableStateOf("")
    var file by mutableStateOf<Picked?>(null)
    var code by mutableStateOf("")
    var doc by mutableStateOf<Picked?>(null)
    var gfile by mutableStateOf<Picked?>(null)
    var gterms by mutableStateOf<Picked?>(null)
    var srcs by mutableStateOf<List<Src?>>(emptyList())
    var nodes by mutableStateOf<String?>(null)
    var registry by mutableStateOf("")
    var from by mutableStateOf<String?>(null)
    var day by mutableStateOf("")
    var typed by mutableStateOf("")
    var home by mutableStateOf("")

    var tree by mutableStateOf<android.net.Uri?>(null)
    var into by mutableStateOf("")
    var bad by mutableStateOf<Trouble?>(null)
    var taking by mutableStateOf(false)

    fun picks(): List<Picked> = listOfNotNull(pack, file, doc, gfile, gterms) + srcs.mapNotNull { it?.file }

    fun clear() {
        tab = "kit"
        pack = null
        url = ""
        hash = ""
        file = null
        code = ""
        doc = null
        gfile = null
        gterms = null
        srcs = emptyList()
        nodes = null
        registry = ""
        from = null
        day = ""
        typed = ""
        home = ""

        tree = null
        into = ""
        bad = null
        taking = false
    }

    fun empty(): Boolean = picks().isEmpty() && listOf(url, hash, code, registry, typed, home).all { it.isEmpty() }
}

class Other {
    var who by mutableStateOf("")
    var src by mutableStateOf<Src?>(null)
    var view by mutableStateOf("sum")
    var work by mutableStateOf("")
    var from by mutableStateOf("")
    var to by mutableStateOf("")
    var q by mutableStateOf("")
    var typed by mutableStateOf("")
    var hop by mutableIntStateOf(0)
    var clash by mutableStateOf(false)

    fun clear() {
        who = ""
        src = null
        view = "sum"
        work = ""
        from = ""
        to = ""
        q = ""
        typed = ""
        hop = 0
        clash = false
    }

    fun empty(): Boolean = who.isEmpty() && src == null && typed.isEmpty() && q.isEmpty()
}

class Pack {
    var ids by mutableStateOf<List<String>>(emptyList())
    var off by mutableStateOf<Set<String>>(emptySet())
    var back by mutableStateOf<Set<String>>(emptySet())
    var att by mutableStateOf<List<Picked>>(emptyList())
    var note by mutableStateOf("")
    var folder by mutableStateOf(false)
    var companion by mutableStateOf(true)
    var seal by mutableStateOf(false)
    var to by mutableStateOf("")
    var key by mutableStateOf("")
    var pick by mutableStateOf<Set<String>>(emptySet())
    var pq by mutableStateOf("")
    var pfrom by mutableStateOf("")
    var pto by mutableStateOf("")
    var link by mutableStateOf("")
    var local by mutableStateOf("")

    fun blank() {
        ids = emptyList()
        off = emptySet()
        back = emptySet()
        att = emptyList()
        note = ""
        folder = false
        companion = true
        seal = false
        to = ""
        key = ""
        pick = emptySet()
        pq = ""
        pfrom = ""
        pto = ""
    }

    fun clear() {
        blank()
        link = ""
        local = ""
    }

    fun empty(): Boolean = ids.isEmpty() && att.isEmpty() && listOf(note, to, key, pq, link).all { it.isEmpty() }
}

class PinAsk(val title: String, val sub: String, val go: (String, (JSONObject) -> Unit) -> Unit)

class Fresh {
    var page by mutableIntStateOf(0)
    var bare by mutableStateOf(false)
    var seen by mutableStateOf(false)
    var shown by mutableStateOf<List<String>>(emptyList())
    var answers by mutableStateOf(List(3) { "" })
    var label by mutableStateOf("")
    var network by mutableStateOf("mainnet")

    fun clear() {
        page = 0
        bare = false
        seen = false
        shown = emptyList()
        answers = List(3) { "" }
        label = ""
        network = "mainnet"
    }

    fun empty(): Boolean = shown.isEmpty() && answers.all { it.isEmpty() }
}

class Face {
    var tab by mutableStateOf("0")
    var platform by mutableStateOf("")
    var handle by mutableStateOf("")
    var address by mutableStateOf("")
    var role by mutableStateOf("")
    var note by mutableStateOf("")
    var consent by mutableStateOf("")
    var mine by mutableStateOf("")
    var wrong by mutableStateOf("")
    var again by mutableStateOf(false)
    var name by mutableStateOf("")
    var chain by mutableStateOf("")

    fun blank() {
        platform = ""
        handle = ""
        address = ""
        role = ""
        note = ""
        consent = ""
        mine = ""
        wrong = ""
        again = false
        name = ""
    }

    fun clear() {
        tab = "0"
        chain = ""
        blank()
    }

    fun empty(): Boolean = listOf(platform, handle, address, role, note, consent, name).all { it.isEmpty() }
}

class Keys {
    var password by mutableStateOf("")
    var again by mutableStateOf("")
    var identity by mutableStateOf("")
    var role by mutableStateOf("")
    var consent by mutableStateOf("")
    var label by mutableStateOf("")
    var wrong by mutableStateOf("")
    var deleting by mutableStateOf<JSONObject?>(null)
    var way by mutableStateOf("same-words")
    var given by mutableStateOf("")
    var vetted by mutableStateOf("")
    var source by mutableStateOf("words")
    var to by mutableStateOf("")

    fun blank() {
        password = ""
        again = ""
        identity = ""
        role = ""
        consent = ""
        label = ""
        wrong = ""
        deleting = null
    }

    fun clear() {
        blank()
        way = "same-words"
        given = ""
        vetted = ""
        source = "words"
        to = ""
    }

    fun empty(): Boolean = listOf(password, again, consent, given, to, identity, label).all { it.isEmpty() } && deleting == null
}

class NetForm {
    var chain by mutableStateOf(0L)
    var typed by mutableStateOf("")
    var second by mutableStateOf("")
    var was by mutableStateOf("")
    var wrong by mutableStateOf("")
    var mode by mutableStateOf("")
    var kind by mutableStateOf("HTTP")
    var cells by mutableStateOf(listOf("", "", "", ""))
    var from by mutableStateOf(0L)
    var to by mutableStateOf(0L)
    var amount by mutableStateOf("")
    var sure by mutableStateOf(false)

    fun clear() {
        chain = 0
        typed = ""
        second = ""
        was = ""
        wrong = ""
        mode = ""
        kind = "HTTP"
        cells = listOf("", "", "", "")
        from = 0
        to = 0
        amount = ""
        sure = false
    }

    fun empty(): Boolean = typed.isEmpty() && second.isEmpty() && cells.all { it.isEmpty() } && amount.isEmpty()
}

class Store {
    var file by mutableStateOf<Picked?>(null)
    var password by mutableStateOf("")
    var cap by mutableStateOf("")
    var out by mutableStateOf("")
    var at by mutableIntStateOf(0)
    var all by mutableIntStateOf(0)
    var stop = false
    var saving by mutableStateOf(false)
    var other by mutableStateOf(false)

    fun clear() {
        file = null
        password = ""
        cap = ""
        out = ""
        at = 0
        all = 0
        stop = false
        saving = false
        other = false
    }

    fun empty(): Boolean = password.isEmpty() && file == null
}
