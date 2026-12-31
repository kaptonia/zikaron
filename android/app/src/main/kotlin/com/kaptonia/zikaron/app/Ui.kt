package com.kaptonia.zikaron.app

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import java.io.File
import org.json.JSONArray
import org.json.JSONObject

data class Trouble(val code: String, val human: String, val next: String, val detail: String, val tail: String, val go: String = "", val with: String = "")

data class Toast(val text: String, val id: Int, val next: String = "", val raw: String = "", val key: String = "", val bad: Boolean = false, val ms: Long = 3200, val act: (() -> Unit)? = null)

data class Picked(val name: String, val file: File, val bytes: Long)

fun emptyWords(): List<String> = List(12) { "" }

class Gate {
    var recover by mutableStateOf(false)
    var reseal by mutableStateOf(false)
    var pin by mutableStateOf("")
    var first by mutableStateOf("")
    var words by mutableStateOf(emptyWords())
    var page by mutableStateOf("")
    var file by mutableStateOf<Picked?>(null)
    var password by mutableStateOf("")
    var bio by mutableStateOf(false)
    var bioSent = false
    var pinErr by mutableStateOf("")
    var info by mutableStateOf("")
    var shake by mutableIntStateOf(0)
    var aside by mutableStateOf<JSONObject?>(null)

    fun clear() {
        val asked = bio
        recover = false
        reseal = false
        words = emptyWords()
        leaf("")
        bio = asked
        bioSent = false
        info = ""
        aside = null
    }

    fun leaf(to: String) {
        page = to
        pin = ""
        first = ""
        pinErr = ""
        file = null
        password = ""
    }

    fun blank(): Boolean = pin.isEmpty() && first.isEmpty() && words.all { it.isEmpty() } && password.isEmpty() && file == null
}

class Import {
    var tab by mutableStateOf("words")
    var words by mutableStateOf(emptyWords())
    var hex by mutableStateOf("")
    var seat by mutableStateOf("author")
    var password by mutableStateOf("")
    var again by mutableStateOf("")
    var file by mutableStateOf<Picked?>(null)
    var filePassword by mutableStateOf("")
    var label by mutableStateOf("")
    var refused by mutableStateOf("")

    fun sig(): String = listOf(tab, words, hex, seat, password, again, file?.name, filePassword, label).joinToString("|").hashCode().toString()

    fun clear() {
        tab = "words"
        words = emptyWords()
        hex = ""
        seat = "author"
        password = ""
        again = ""
        file = null
        filePassword = ""
        label = ""
        refused = ""
    }
}

class Chain {
    var kind by mutableStateOf("own")
    var cells by mutableStateOf<List<String>>(emptyList())
    var missing by mutableStateOf(false)
    var asked by mutableStateOf(false)

    fun clear() {
        kind = "own"
        cells = emptyList()
        missing = false
        asked = false
    }
}

class Wiz {
    var open by mutableStateOf(false)
    var left by mutableStateOf(false)
    var step by mutableIntStateOf(1)
    var sub by mutableStateOf("")
    var page by mutableStateOf("")
    var dir by mutableIntStateOf(1)
    var pin by mutableStateOf("")
    var first by mutableStateOf("")
    var shake by mutableIntStateOf(0)
    var label by mutableStateOf("")
    var pinErr by mutableStateOf("")
    var seen by mutableStateOf(false)
    var bare by mutableStateOf(false)
    var missed by mutableStateOf(false)
    var arrived by mutableStateOf(false)
    var taking by mutableStateOf(false)
    var shown by mutableStateOf<List<String>>(emptyList())
    var answers by mutableStateOf(List(3) { "" })
    var pick by mutableStateOf("")
    var statement by mutableStateOf("")
    var adopt by mutableStateOf<Picked?>(null)
    var file by mutableStateOf<Picked?>(null)
    var password by mutableStateOf("")
    val import = Import()
    val chain = Chain()

    fun to(s: Int, under: String = "", way: Int? = null) {
        dir = way ?: if (s > step || (s == step && under.isNotEmpty())) 1 else -1
        step = s
        sub = under
        page = ""
    }

    fun pickOr(now: String): String = pick.ifEmpty { if (now == "custom") "custom" else "mainnet" }

    fun clear() {
        pin = ""
        first = ""
        pinErr = ""
        label = ""
        pick = ""
        missed = false
        arrived = false
        bare = false
        seen = false
        shown = emptyList()
        answers = List(3) { "" }
        statement = ""
        adopt = null
        file = null
        password = ""
        page = ""
        import.clear()
        chain.clear()
    }

    fun blank(): Boolean = pin.isEmpty() && first.isEmpty() && shown.isEmpty() && answers.all { it.isEmpty() } && password.isEmpty() && import.words.all { it.isEmpty() } && import.hex.isEmpty() && import.password.isEmpty() && import.filePassword.isEmpty()
}

class Backup {
    var password by mutableStateOf("")
    var again by mutableStateOf("")
    var pin by mutableStateOf("")
    var ready by mutableStateOf<File?>(null)
    var offered by mutableStateOf(false)
    var storing by mutableStateOf(false)

    fun clear() {
        offered = false
        storing = false
        password = ""
        again = ""
        pin = ""
        ready = null
    }
}

class Lists {
    var tab by mutableStateOf("all")
    var q by mutableStateOf("")
    var from by mutableStateOf("")
    var to by mutableStateOf("")
    var pending by mutableStateOf("")
    var kind by mutableStateOf("all")
    var lq by mutableStateOf("")
    var lfrom by mutableStateOf("")
    var lto by mutableStateOf("")
    var pq by mutableStateOf("")
    var pfrom by mutableStateOf("")
    var pto by mutableStateOf("")

    fun clearLedger() {
        lq = ""
        lfrom = ""
        lto = ""
    }

    fun clear() {
        tab = "all"
        kind = "all"
        listOf<(String) -> Unit>({ q = it }, { from = it }, { to = it }, { pending = it }, { lq = it }, { lfrom = it }, { lto = it }, { pq = it }, { pfrom = it }, { pto = it }).forEach { it("") }
    }
}

class Note {
    var text by mutableStateOf("")
    var aim by mutableStateOf("")
    var id by mutableStateOf("")
    var blank by mutableStateOf(false)
    var wrong by mutableStateOf("")

    fun clear() {
        text = ""
        aim = ""
        id = ""
        blank = false
        wrong = ""
    }
}

class PinChange {
    var at by mutableIntStateOf(0)
    var old by mutableStateOf("")
    var first by mutableStateOf("")
    var typed by mutableStateOf("")
    var wrong by mutableStateOf("")
    var bio by mutableStateOf("")
    var checking by mutableStateOf(false)
    var shake by mutableIntStateOf(0)

    fun clear() {
        checking = false
        at = 0
        old = ""
        first = ""
        typed = ""
        wrong = ""
        bio = ""
    }
}

class Capture {
    var camera by mutableStateOf("")
    var torch by mutableStateOf(false)
    var name by mutableStateOf("")
    var typed by mutableStateOf(false)
    var app by mutableStateOf("")
    var identity by mutableStateOf("")
    var ref by mutableStateOf("")
    var seat by mutableStateOf("")
    var judged by mutableStateOf(false)
    var way by mutableStateOf("file")
    var shots by mutableIntStateOf(0)
    var viewing by mutableStateOf(0L)
    var kept by mutableStateOf(false)
    val uris = java.util.concurrent.ConcurrentHashMap<Long, Pair<android.net.Uri, String>>()

    fun clear() {
        name = ""
        typed = false
        app = ""
        identity = ""
        ref = ""
        seat = ""
        judged = false
        shots = 0
        viewing = 0
        kept = false
        uris.clear()
    }

    fun blank(): Boolean = listOf(name, app, identity, ref, seat).all { it.isEmpty() }
}

class Ui {
    val snaps = mutableStateMapOf<String, JSONObject>()
    var card by mutableStateOf("none")
    var fatal by mutableStateOf<String?>(null)
    var bioOn by mutableStateOf(false)
    val nav = Nav()
    val gate = Gate()
    val wiz = Wiz()
    val backup = Backup()
    val lists = Lists()
    val note = Note()
    val pc = PinChange()
    val cap = Capture()
    val scan = Scan()
    val deal = Deal()
    val held = Held()
    val check = Check()
    val other = Other()
    val pack = Pack()
    val fresh = Fresh()
    val face = Face()
    val own = Keys()
    val net = NetForm()
    val store = Store()
    var pinAsk by mutableStateOf<PinAsk?>(null)
    var avatars by mutableIntStateOf(0)
    var watchAll by mutableStateOf(false)
    var album by mutableStateOf(true)
    var restoreFile by mutableStateOf<Picked?>(null)
    var restorePassword by mutableStateOf("")
    var conflict by mutableStateOf(false)
    var sheet by mutableStateOf("")
        private set
    var arg by mutableStateOf("")
        private set
    var dialog by mutableStateOf("")
    var dialogArg by mutableStateOf("")
    var cover by mutableStateOf<List<Place>>(emptyList())
    var raw by mutableStateOf<Trouble?>(null)
    var toast by mutableStateOf<Toast?>(null)
        private set
    val troubles = Troubles()
    val working = mutableStateMapOf<String, Boolean>()
    var resending by mutableStateOf(false)
    var raised by mutableIntStateOf(0)
    var sent by mutableIntStateOf(0)
    private var toasts = 0

    fun snap(page: String): JSONObject? = snaps[page]

    val vault: JSONObject? get() = snaps["vault"]
    val shell: JSONObject? get() = snaps["shell"]
    val open: Boolean get() = vault?.optBoolean("unlocked") == true
    val role: String get() = vault?.optString("role") ?: "author"

    fun shown(page: String): JSONObject = snaps[page]?.obj("shown") ?: JSONObject()

    val kept: Boolean get() = vault?.optBoolean("kept") == true

    fun busy(face: String): Boolean = working[face] == true

    fun flying(kind: String): Boolean {
        val f = shell?.optJSONArray("flying") ?: return false
        return (0 until f.length()).any { f.optString(it) == kind }
    }

    fun say(text: String, next: String = "", raw: String = "", key: String = "", bad: Boolean = false, ms: Long? = null, act: (() -> Unit)? = null) {
        if (text.isEmpty()) return
        toast = Toast(text, toasts++, next, raw, key, bad, ms ?: if (key.isNotEmpty() || raw.isNotEmpty()) 8000 else if (next.isNotEmpty()) 6000 else 3200, act)
    }

    fun saidSince(id: Int): Trouble? = toast?.takeIf { it.bad && it.id > id }?.let { Trouble("", it.text, it.next, it.raw, "") }

    fun hush(id: Int) {
        if (toast?.id == id) toast = null
    }

    fun hush() {
        toast = null
    }

    fun lift(name: String, with: String = "") {
        arg = with
        sheet = name
    }

    fun drop() {
        sheet = ""
        arg = ""
    }

    fun ask(name: String, with: String = "") {
        dialogArg = with
        dialog = name
    }

    fun cover(p: Place) {
        cover = cover + p
    }

    fun uncover() {
        cover = cover.dropLast(1)
    }

    fun locked() {
        for (k in snaps.keys.toList()) if (k != "vault" && k != "shell") snaps.remove(k)
        drop()
        dialog = ""
        raw = null
        toast = null
        cover = emptyList()
        troubles.clear()
        working.clear()
        wiz.clear()
        wiz.open = false
        backup.clear()
        lists.clear()
        note.clear()
        pc.clear()
        cap.clear()
        cap.camera = ""
        scan.clear()
        scan.url = null
        listOf(deal::clear, held::clear, check::clear, other::clear, pack::clear, fresh::clear, face::clear, own::clear, net::clear, store::clear).forEach { it() }
        pinAsk = null
        restoreFile = null
        restorePassword = ""
        conflict = false
        resending = false
    }

    fun bare(): Boolean = snaps.keys.all { it == "vault" || it == "shell" } && wiz.blank() && backup.password.isEmpty() && backup.again.isEmpty() && backup.pin.isEmpty() &&
        restorePassword.isEmpty() && pc.old.isEmpty() && pc.first.isEmpty() && pc.typed.isEmpty() && pc.bio.isEmpty() && note.text.isEmpty() && cap.blank() && scan.on.isEmpty() && scan.url == null && pinAsk == null &&
        deal.empty() && held.empty() && check.empty() && other.empty() && pack.empty() && fresh.empty() && face.empty() && own.empty() && net.empty() && store.empty() && cover.isEmpty() && sheet.isEmpty() && dialog.isEmpty()
}

fun JSONObject.text(key: String): String? = if (isNull(key) || !has(key)) null else optString(key)

fun JSONArray.objects(): List<JSONObject> = (0 until length()).mapNotNull { optJSONObject(it) }

fun JSONArray.texts(): List<String> = (0 until length()).map { optString(it) }
