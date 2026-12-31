package com.kaptonia.zikaron.app

import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Handler
import android.os.Looper
import java.io.File
import java.util.TimeZone
import java.util.concurrent.Executors
import java.util.concurrent.ScheduledFuture
import java.util.concurrent.TimeUnit
import org.json.JSONArray
import org.json.JSONObject
import uniffi.zikaron_mobile.Engine
import uniffi.zikaron_mobile.Listener
import uniffi.zikaron_mobile.MobileException

fun json(vararg cells: Pair<String, Any?>): JSONObject = JSONObject().apply { for ((k, v) in cells) put(k, v) }

fun troubleOf(f: JSONObject): Trouble = Trouble(f.optString("code"), f.optString("human"), f.optString("next"), f.optString("detail"), f.optString("tail"), f.optString("go"), f.optString("with"))

class Host(val app: Context) : Listener {
    val ui = Ui()
    val bio = Bio(app, File(app.noBackupFilesDir, "bio").apply { mkdirs() })
    private val exec = Executors.newSingleThreadScheduledExecutor { r -> Thread(r, "zikaron-host").apply { isDaemon = true } }
    val main = Handler(Looper.getMainLooper())
    val files = Files(app, this)
    val photos = Photos(this)
    val kept = app.getSharedPreferences("host", Context.MODE_PRIVATE)
    private var next: ScheduledFuture<*>? = null

    @Volatile
    var engine: Engine? = null
        private set
    var activity: MainActivity? = null

    private class Waiting(val face: String, val busy: String = face, val done: (JSONObject) -> Unit)

    private val waiting = HashMap<String, Waiting>()
    private val last = HashMap<String, String>()
    private var stale = true
    private var started = false

    @Volatile
    var shown = false
    val later = ArrayDeque<() -> Unit>()

    fun start() {
        if (started) return
        started = true
        Touch.hit = { touch() }
        ui.bioOn = bio.on()
        ui.album = kept.getBoolean("album", true)
        ui.watchAll = kept.getBoolean("watchAll", false)
        exec.execute {
            try {
                zone()
                Watch.proxy(app)
                val e = Engine.start(app.noBackupFilesDir.path, Words.system(), now(), this)
                engine = e
                runCatching { Watch.resume(app, e) }
                turnHere(e)
                main.post { while (later.isNotEmpty()) later.removeFirst()() }
            } catch (e: MobileException) {
                main.post { ui.fatal = said(e) }
            } catch (e: Throwable) {
                main.post { ui.fatal = e.toString() }
            }
        }
    }

    fun whenUp(work: () -> Unit) {
        if (engine != null) work() else later.addLast(work)
    }

    private fun now(): ULong = System.currentTimeMillis().toULong()

    fun said(e: MobileException): String = when (e) {
        is MobileException.Refused -> e.said
    }

    fun raw(e: Throwable): String = if (e is MobileException) said(e) else e.message ?: e.toString()

    private fun zone() {
        val id = TimeZone.getDefault().id
        val tzif = Zone.tzif(id)
        if (tzif != null) {
            uniffi.zikaron_mobile.setZoneFile(tzif)
        }
    }

    fun run(block: (Engine) -> Unit) {
        exec.execute {
            val e = engine ?: return@execute
            try {
                block(e)
            } catch (x: MobileException) {
                main.post { ui.say(said(x), bad = true) }
            }
            stale = true
            turnHere(e)
        }
    }

    fun look() = run { }

    fun act(name: String, vararg cells: Pair<String, Any?>, face: String = "", busy: String = face, done: (JSONObject) -> Unit = {}) {
        val fields = json("do" to name, *cells)
        ui.troubles.remove(face)
        if (busy.isNotEmpty()) ui.working[busy] = true
        run { e ->
            val got = JSONObject(e.act(fields.toString()))
            main.post { took(got, Waiting(face, busy, done)) }
        }
    }

    private fun took(got: JSONObject, w: Waiting) {
        val refused = got.optString("said")
        when {
            got.optString("applied").isEmpty() && refused.isNotEmpty() -> {
                ui.working.remove(w.busy)
                if (w.face in listOf(CHECK, GRANT, BOOK)) ui.troubles.put(w.face, Trouble("", refused, "", "", "")) else ui.say(refused, bad = true)
                w.done(got)
            }
            got.optString("applied") == "Started" -> waiting.put(got.optString("kind"), w)?.let { ui.working.remove(it.busy) }
            else -> settle(got, w)
        }
    }

    private fun settle(got: JSONObject, w: Waiting?) {
        val f = got.obj("fault")?.let(::troubleOf)
        if (w != null) ui.working.remove(w.busy)
        effects(got.optString("applied"), f)
        if (f != null) {
            if (w != null && w.face.isNotEmpty()) ui.troubles.put(w.face, f) else if (w != null) trouble(f)
        }
        w?.done?.invoke(got)
    }

    fun fail(face: String, f: Trouble) {
        ui.troubles.put(face, f)
        look()
    }

    fun trouble(f: Trouble) = ui.say(f.human, f.next, f.detail, key = if (f.detail.isEmpty()) "" else w("U3RawError"), bad = true) { ui.raw = f }

    private fun effects(name: String, f: Trouble?) {
        when (name) {
            "Unlocked" -> {
                ui.gate.clear()
                reopen()
            }
            "Recovered", "KeyboxReset", "MachineAside", "BackupRestored", "PinChanged" -> {
                if (bio.on()) {
                    bio.void()
                    ui.bioOn = false
                    main.post { ui.toast?.let { t -> ui.say(t.text, listOf(t.next, w("BioOffSaid")).filter { it.isNotEmpty() }.joinToString("\n")) } ?: ui.say(w("BioOffSaid")) }
                }
                if (name != "PinChanged") ui.gate.clear()
                if (name == "MachineAside" || name == "KeyboxReset") {
                    ui.nav.reset()
                    ui.wiz.left = false
                    ui.wiz.to(1)
                }
                if (name == "BackupRestored") ui.nav.reset()
            }
        }
        if (f != null) {
            if (ui.gate.bioSent && f.code == "PIN_WRONG") {
                bio.void()
                ui.bioOn = false
                ui.gate.info = w("BioChanged")
            }
            ui.gate.bioSent = false
            if (f.code == "KDF_BELOW_FLOOR") {
                ui.gate.reseal = true
                look()
            }
        }
    }

    private var was = false

    private fun shut() {
        ui.locked()
        photos.clear()
        files.clearShared()
        was = true
    }

    private fun reopen() = run { e ->
        val left = JSONObject(e.snapshot("record", "")).obj("shown")?.arr("items")?.length() ?: 0
        if (left > 0) main.post { ui.lift("newwork") }
    }

    fun touch() = exec.execute {
        val e = engine ?: return@execute
        try {
            if (e.touch(now())) turnHere(e)
        } catch (_: MobileException) {
        }
    }

    fun foreground() {
        exec.execute {
            Watch.proxy(app)
            val e = engine
            if (e != null) turnHere(e)
        }
    }

    private var stood = ""

    private fun turnHere(e: Engine) {
        try {
            e.running()
            val wake = e.turn(now())
            next?.cancel(false)
            next = wake?.let { ms -> exec.schedule({ turnHere(e) }, ms.toLong().coerceAtLeast(1), TimeUnit.MILLISECONDS) }
            if (stale || (wake != null && wake <= 100uL)) {
                stale = false
                val at = refresh(e)
                if (at != stood) {
                    stood = at
                    stale = true
                    exec.execute { turnHere(e) }
                }
            }
        } catch (x: MobileException) {
            main.post { ui.fatal = said(x) }
        }
    }

    private fun lookOf(page: String, place: Place): JSONObject {
        val l = ui.lists
        val d = ui.deal
        val h = ui.held
        val p = ui.pack
        val n = ui.net
        return when (page) {
            "vault" -> json("recover" to ui.gate.recover, "reseal" to ui.gate.reseal)
            "wizard" -> json("step" to (ui.wiz.step - 1), "checking" to (ui.wiz.sub == "check"), "network" to ui.wiz.pick, "up" to (ui.wiz.open && ui.wiz.step == 6), "cells" to JSONArray(ui.wiz.chain.cells))
            "record" -> ui.cap.let { c -> json("asked" to c.judged, "for" to json("app" to c.app, "identity" to c.identity, "ref" to c.ref, "seat" to c.seat)) }
            "works" -> json("q" to if (l.tab == "queue") l.pending else l.q, "from" to l.from, "to" to l.to, "open" to place.arg)
            "ledger" -> when (place.page) {
                "notepick" -> json("q" to l.pq, "from" to l.pfrom, "to" to l.pto)
                "kitpick" -> json("q" to p.pq, "from" to p.pfrom, "to" to p.pto)
                "ledger" -> json("q" to l.lq, "from" to l.lfrom, "to" to l.lto, "filter" to listOf("all", "open", "grant").indexOf(l.kind))
                "note" -> json("open" to ui.note.aim)
                else -> json("open" to place.arg)
            }
            "grants" -> json("q" to d.q, "from" to d.from, "to" to d.to, "open" to if (place.page == "grant") place.arg else "", "wq" to d.wq, "wfrom" to d.wfrom, "wto" to d.wto).also { if (place.page in listOf("newgrant", "relicense")) it.put("form", d.form()) }
            "held" -> json("q" to h.q, "from" to h.from, "to" to h.to, "byIssuer" to (h.by == "issuer"), "open" to if (place.page == "heldone") place.arg else "", "upstream" to if (place.page == "relicense") place.arg else "", "add" to if (place.page == "addheld") h.file?.file?.path.orEmpty() else "")
            "verify" -> ui.check.let { c ->
                json(
                    "open" to if (place.page == "bookentry") place.arg else "", "hop" to ui.other.hop, "url" to c.url, "hash" to c.hash, "address" to ui.other.who, "nodes" to c.nodes.orEmpty(), "registry" to c.registry, "fromBlock" to c.from.orEmpty(), "when" to c.day,
                )
            }
            "kit" -> json(
                "ids" to p.ids.joinToString(","), "from" to "", "to" to "", "paths" to JSONArray(p.att.map { it.file.path }), "folder" to p.folder, "addressed" to p.seal, "recipient" to p.to, "recipientKey" to p.key,
                "copies" to (place.page in listOf("kits", "kitone", "publish")),
            )
            "persona" -> json("tab" to (ui.face.tab.toIntOrNull() ?: 0), "open" to if (ui.sheet == "faceone") ui.arg else "")
            "settings" -> json().also {
                if (ui.sheet == "movechain") it.put("chain", n.chain).put("move", true) else if (place.page == "chain") it.put("chain", place.arg.toLongOrNull() ?: 0)
                if (ui.sheet == "bridge") it.put("bridge", json("from" to n.from, "to" to n.to, "amount" to n.amount.trim()))
            }
            "send" -> json("newWords" to (place.page == "rotate" && ui.own.way == "new-words")).also { if (ui.sheet == "revoke") it.put("revoke", ui.arg) }
            else -> JSONObject()
        }
    }

    private fun refresh(e: Engine): String {
        val place = ui.nav.here
        val sending = ui.sheet == "send" || ui.sheet == "revoke" || ui.sheet == "bump" || ui.sheet == "last" || ui.sheet == "upgrade"
        val card = when (ui.sheet) {
            "send" -> "send"
            "upgrade" -> "upgrade"
            "bridge" -> "bridge"
            else -> cardOf(place.page)
        }
        val fresh = HashMap<String, JSONObject>()
        fun take(page: String): JSONObject {
            val l = lookOf(page, place)
            if (card.isNotEmpty() && page == snapOf(place.page)) l.put("card", card)
            val text = e.snapshot(page, l.toString())
            val now = JSONObject(text)
            if (last[page] != text) {
                last[page] = text
                fresh[page] = now
            }
            return now
        }
        val vault = take("vault")
        val open = vault.optBoolean("unlocked")
        val absent = vault.optString("vault") == "absent"
        for (page in asked(open, absent, sending, ui.sheet == "newwork" || ui.cover.isNotEmpty() || ui.cap.camera.isNotEmpty(), place.page).drop(1)) take(page)
        if (!open) for (k in last.keys.toList()) if (k != "vault" && k != "shell" && !(absent && k == "wizard")) last.remove(k)
        val card2 = e.gateCard(ui.gate.recover, ui.gate.reseal)
        val waits = if (ui.backup.ready == null) e.backupWaiting() else null
        val bare = ui.fresh.bare
        val words = if (bare || (ui.wiz.open && ui.wiz.sub == "words" && ui.wiz.bare)) e.shownWords() else emptyList()
        main.post {
            Words.lang = vault.optString("lang", "en")
            val before = ui.card
            for ((k, v) in fresh) ui.snaps[k] = v
            ui.card = card2
            if (!open && !absent && !was) shut()
            if (open) was = false
            if (absent) ui.wiz.open = true
            if (card2 != "none" && before == "none") {
                ui.gate.clear()
                ui.gate.bio = false
            }
            if (words.isNotEmpty()) if (bare) ui.fresh.shown = words else if (ui.wiz.shown != words) ui.wiz.shown = words
            if (waits != null) ui.backup.ready = File(waits)
            ui.nav.seat(ui.role)
            firstRun()
            arrived()
            reminded()
            sendWhenRead()
            ui.troubles.land()
        }
        return "$open ${place.page} $card"
    }

    private fun firstRun() {
        val steps = ui.shown("wizard").arr("steps").objects()
        if (ui.wiz.open || ui.wiz.left || steps.size < 3 || ui.card != "none") return
        val at = steps.take(3).indexOfFirst { !it.optBoolean("done") }
        if (at < 0) return
        ui.wiz.to(at + 1)
        ui.wiz.open = true
        look()
    }

    private var coming = ""
    
    fun arrive(what: String) {
        coming = what
        arrived()
    }

    fun shared(uris: List<Uri>) {
        if (uris.isEmpty()) return
        whenUp {
            val one = uris.singleOrNull()
            if (one == null) keepShared(uris) else files.peek(one) { kind, p ->
                if (kind == "other" || p == null) keepShared(uris) else {
                    came = kind to p
                    arrive("check")
                }
            }
        }
    }

    private var came: Pair<String, Picked>? = null

    private fun keepShared(uris: List<Uri>) {
        files.keepAll(uris, "share")
        arrive("share")
    }

    private fun checkShared() {
        val (kind, p) = came ?: return
        came = null
        ui.nav.open("verify")
        if (kind == "grant") checkGrantFile(p) else checkKit(p)
    }

    private var going = ""

    fun remind(go: String) {
        going = go
        reminded()
    }

    private fun reminded() {
        val go = going
        if (go.isEmpty() || !ui.open || ui.card != "none" || ui.wiz.open || ui.shell == null) return
        going = ""
        ui.drop()
        ui.dialog = ""
        ui.cover = emptyList()
        val to = placeFor(go, ui.role) ?: return
        ui.nav.open(to.first, *to.second.toTypedArray())
        look()
    }

    private fun arrived() {
        val what = coming
        if (what.isEmpty() || !ui.open || ui.card != "none" || ui.wiz.open || ui.shell == null) return
        coming = ""
        ui.drop()
        ui.dialog = ""
        ui.cover = emptyList()
        if (what == "check") return checkShared()
        if (what == "scan") {
            activity?.let { startScan(this, it) }
            return
        }
        val g = ui.shell?.obj("mayWrite")
        if (ui.role == "grantee" || g?.optString("kind") in listOf("key", "book")) {
            if (what == "share") run { e -> e.keepEnd() }
            ui.say(w("NoLedgerHere"), bad = true)
            return
        }
        when (what) {
            "photo" -> openCamera()
            "new" -> ui.lift("newfrom")
            else -> ui.lift("newwork")
        }
        look()
    }

    fun openCamera() {
        val a = activity ?: return
        ui.drop()
        ui.cap.camera = "asking"
        a.askCamera { ok -> ui.cap.camera = if (ok) "live" else "denied" }
    }

    fun after(work: () -> Unit) = exec.execute { main.post(work) }

    fun room(kind: String, then: (String) -> Unit) = run { e ->
        val at = e.room(kind)
        main.post { then(at) }
    }

    fun wizardAt(n: Int) {
        ui.wiz.to(n)
        ui.wiz.open = true
        look()
    }

    fun endWizard(finished: Boolean) {
        ui.wiz.clear()
        ui.wiz.open = false
        ui.wiz.left = true
        ui.troubles.remove(WIZ)
        ui.drop()
        if (finished) ui.say(w("WizFinishedShort"))
        look()
    }

    fun storeBackup(leave: () -> Unit) {
        val file = ui.backup.ready ?: return
        val a = activity ?: return
        ui.backup.storing = true
        a.place(file.name, "save-backup") { uri ->
            if (uri == null) {
                ui.backup.storing = false
                return@place
            }
            files.storeInto(uri, file) { got ->
                ui.backup.storing = false
                if (got is Stored.Failed) {
                    trouble(Trouble("", w("BackupNotKept"), w("SaveAgain"), got.raw, ""))
                    return@storeInto
                }
                backupStored(true)
                ui.backup.clear()
                ui.say(w("BackupMadeShort"))
                leave()
            }
        }
    }

    fun leaveBackup() {
        if (ui.backup.ready != null) backupStored(false)
        ui.backup.clear()
        ui.troubles.remove(BACKUP)
    }

    fun storeKey() = keyWaiting { file ->
        val a = activity
        if (file == null || a == null) return@keyWaiting
        a.place(file.name, "save-key") { uri ->
            if (uri == null) {
                ui.dialog = "keyfile"
                return@place
            }
            files.storeInto(uri, file) { got ->
                if (got is Stored.Failed) {
                    trouble(Trouble("", w("KeyFileUnsaved"), w("SaveAgain"), got.raw, ""))
                    ui.dialog = "keyfile"
                } else {
                    keyStored(true)
                    ui.say(w("KeyFileSaved"))
                }
            }
        }
    }

    fun sendAll() {
        val shell = ui.shell ?: return
        val fresh = shell.arr("unqueued").texts()
        if (fresh.isEmpty() || shell.has("mayWrite")) return openSend()
        run { e ->
            for (id in fresh) JSONObject(e.act(json("do" to "QueueEntry", "id" to id).toString()))
            sendOnce()
        }
    }

    private var sendBy = 0L

    fun sendOnce() {
        sendBy = android.os.SystemClock.elapsedRealtime() + 30_000
        look()
    }

    private fun sendWhenRead() {
        if (sendBy == 0L) return
        if (android.os.SystemClock.elapsedRealtime() > sendBy) sendBy = 0L
        else if (ui.shell?.obj("maySend")?.optBoolean("ok") == false || ui.shell?.obj("sendNow")?.optString("kind") in listOf("can", "out")) {
            sendBy = 0L
            openSend()
        }
    }

    fun openSend(sent: Int = 0) {
        val now = ui.shell?.obj("sendNow")
        val may = ui.shell?.obj("maySend")
        when {
            may?.optBoolean("ok") == false -> ui.say(may.optString("why"), bad = true)
            now?.optString("kind") == "can" -> {
                ui.troubles.remove(SEND)
                ui.sent = sent
                ui.lift("send")
                look()
            }
            now?.optString("kind") == "reading" -> ui.say(w("LedgerReading"))
            now?.optString("kind") == "out" -> ui.say(w("SendWaitOut"))
            else -> ui.say(w("U3QueueEmpty"))
        }
    }

    fun annotate(id: String) {
        ui.note.clear()
        ui.note.aim = id
        ui.troubles.remove("note")
        go(Place("note"))
    }

    fun askDelete(one: JSONObject) {
        if (one.optString("del") == "unchecked") ui.raw = Trouble("", w("FaultWhatNotAudited"), w("DeleteAfterCheck"), "", "")
        else ui.ask("delete", listOf(one.optString("id"), one.optString("del"), one.optString("name")).joinToString("\n"))
    }

    fun dropItem(id: Long) {
        ui.cap.uris.remove(id)
        run { e -> e.keepDrop(listOf(id.toULong())) }
    }

    fun view(id: Long) {
        ui.drop()
        ui.cover(Place("shot", "$id"))
        look()
    }

    fun record(items: List<JSONObject>, name: String) {
        val c = ui.cap
        val whom = listOf(c.app, c.identity, c.ref, c.seat).any { it.isNotBlank() }
        val files = JSONArray(items.map { it.optString("at") })
        val cells = arrayListOf<Pair<String, Any?>>("note" to name, "files" to files)
        if (whom) cells += "for" to json("app" to c.app.trim(), "identity" to c.identity.trim(), "ref" to c.ref.trim(), "seat" to c.seat.trim())
        fun go() = act("RecordWork", *cells.toTypedArray(), face = RECORD) { got -> if (got.optBoolean("ok")) after { wrote() } }
        if (!whom) return go()
        c.judged = true
        look()
        after { if ((ui.shown("record").obj("for")?.length() ?: 0) == 0) go() }
    }

    private fun wrote() {
        val v = ui.shown("record")
        if (v.has("stop")) return
        val ids = v.arr("written").objects().map { it.optString("id") }
        if (ids.isEmpty()) return
        ui.drop()
        ui.cap.camera = ""
        if (!kept.getBoolean("wrote", false)) {
            kept.edit().putBoolean("wrote", true).apply()
            ui.cap.kept = false
            ui.cover(Place("written"))
            look()
        } else {
            val (said, offline) = v.optString("said") to v.optBoolean("offline")
            landed(ids)
            if (!v.optBoolean("auto")) said(said, offline)
        }
        if (v.optBoolean("auto")) openSend()
    }

    private fun said(text: String, offline: Boolean) {
        if (offline) ui.say(text, w("OfflineCheckFirst")) else ui.say(text, key = w("U3SendAll")) { sendAll() }
    }

    fun landed(ids: List<String>) {
        run { e -> e.keepEnd() }
        ui.cap.clear()
        photos.keepOnly(emptySet())
        if (ids.size == 1) go(Place("work", ids[0])) else {
            ui.lists.tab = "all"
            ui.nav.open("works")
            look()
        }
    }

    fun endRecord() {
        val v = ui.shown("record")
        val some = v.arr("written").length() > 0
        val (said, offline) = v.optString("said") to v.optBoolean("offline")
        ui.drop()
        run { e -> e.keepEnd() }
        ui.cap.clear()
        photos.keepOnly(emptySet())
        if (some) said(said, offline)
    }

    fun saveOriginals(all: List<Pair<String, String>>, done: () -> Unit) {
        val a = activity ?: return
        fun told(n: Int, got: Stored) {
            when (got) {
                is Stored.Failed -> trouble(Trouble("", w("OriginalNotSaved"), w("FaultNextNonceUsed"), got.raw, ""))
                is Stored.Cancelled -> ui.say(w("OriginalNotSaved"))
                is Stored.Done -> {
                    ui.say(if (n > 1) Words.fill("OriginalsSaved", "$n") else w("OriginalSaved"))
                    done()
                }
            }
        }
        if (all.size == 1) a.place(fileName(all[0].second), "save-original") { uri -> if (uri == null) told(0, Stored.Cancelled) else files.storeOriginal(uri, all[0].first) { told(1, it) } }
        else a.pickTree { tree -> if (tree == null) told(0, Stored.Cancelled) else files.storeOriginals(tree, all.map { it.first }) { n, got -> told(n, got) } }
    }

    fun openUrl(url: String) = run { e -> e.openUrl(url) }

    fun asidePlan() = run { e ->
        val plan = JSONObject(e.asidePlan())
        main.post {
            ui.gate.aside = plan
            if (plan.optBoolean("ok")) ui.lift("aside")
        }
    }

    fun checkPin(pin: String, done: (JSONObject) -> Unit) {
        waiting["check-pin"] = Waiting("", done = done)
        run { e -> e.checkPin(pin) }
    }

    fun backupStored(stored: Boolean) = run { e -> e.backupStored(stored) }

    fun keyWaiting(then: (File?) -> Unit) = run { e ->
        val at = e.keyWaiting()
        main.post { then(at?.let(::File)) }
    }

    fun keyStored(stored: Boolean) = run { e -> e.keyStored(stored) }

    fun copy(text: String) = activity?.copy(text) ?: Unit

    fun refreshAll() {
        if (ui.shell?.optBoolean("noNodes") == true) {
            ui.say(w("NoEndpointYet"))
            return
        }
        act("ReadChain")
        act(if (ui.role == "grantee") "ReviewVault" else "Audit")
    }

    fun scan(text: String, want: String, then: (JSONObject) -> Unit) = run { e ->
        val got = JSONObject(e.scan(text, want))
        main.post { then(got) }
    }

    fun storeFile(file: File, name: String = file.name, over: () -> Unit = {}, done: () -> Unit) {
        val a = activity ?: return over()
        a.place(name, "save-file") { uri ->
            if (uri == null) return@place over()
            files.storeInto(uri, file) { got ->
                over()
                if (got is Stored.Failed) trouble(Trouble("", w("FileUnsaved"), w("SaveAgain"), got.raw, "")) else done()
            }
        }
    }

    fun avatarFile(id: String): File = File(File(app.noBackupFilesDir, "avatars").apply { mkdirs() }, id.replace(Regex("[^A-Za-z0-9_-]"), "_"))

    fun album(on: Boolean) {
        kept.edit().putBoolean("album", on).apply()
        ui.album = on
    }

    fun keepWatchAll(on: Boolean) {
        kept.edit().putBoolean("watchAll", on).apply()
        ui.watchAll = on
    }

    fun awake(): Boolean = engine != null && ui.open

    fun notices() = run { e -> if (Watch.on(app) && !Watch.allowed(app)) Watch.turnOff(app, e) }

    fun takeHand(p: Picked, done: () -> Unit) {
        ui.troubles.remove(HAND)
        ui.working[HAND] = true
        waiting["hand"] = Waiting(HAND) { got -> if (got.optBoolean("ok")) done() }
        run { e -> e.handTake(p.file.path) }
    }

    override fun installPackage(path: String): String? = Install.hand(app, path)

    override fun wake() {
        exec.execute { engine?.let { turnHere(it) } }
    }

    override fun turned(events: String) {
        val ev = JSONObject(events)
        stale = true
        main.post {
            if (ev.optBoolean("locked")) {
                waiting.clear()
                shut()
            }
            ev.arr("lines").objects().forEach(::line)
            for (a in ev.arr("applied").objects() + ev.arr("landed").objects()) {
                val w = (a.text("of") ?: a.text("kind")?.takeIf { it == "hand" })?.let { waiting.remove(it) }
                settle(a, w)
                if (w == null && a.optBoolean("late")) a.obj("fault")?.let { trouble(troubleOf(it)) }
            }
            ev.optJSONObject("pin")?.let { p ->
                val f = p.obj("fault")
                if (f != null && f.optString("code") == "PIN_WRONG") f.put("tail", p.optString("left"))
                waiting.remove("check-pin")?.done?.invoke(p)
            }
            if (ev.optBoolean("watchOff")) run { e -> Watch.turnOff(app, e) }
            if (!shown && Watch.on(app)) for (n in ev.arr("notify").objects()) Watch.post(app, n.optString("id"), n.optString("title"), n.optString("body"), n.optString("go"))
            if (ev.has("send") && ui.card == "none" && !ui.wiz.open && ui.sheet.isEmpty()) {
                ui.lift("send")
                look()
            }
        }
    }

    private fun line(l: JSONObject) {
        val at = resultOf(l.optString("of"))
        if (at != null) {
            if (ui.nav.here.page in at) return
            return ui.say(l.optString("text"), l.optString("next"), key = w("NavLook"), bad = l.optString("voice") == "bad") { go(Place(at.first())) }
        }
        val raw = l.optString("raw")
        val key = l.arr("keys").objects().firstOrNull { it.optString("does") in listOf("copy", "oldData") }
        val f = Trouble("", l.optString("text"), l.optString("next"), raw, "")
        when {
            raw.isNotEmpty() -> ui.say(f.human, f.next, raw, key = w("U3RawError"), bad = true) { ui.raw = f }
            f.next == w("QueueWaitNext") && ui.nav.here.page == "rotate" -> {}
            f.next == w("QueueWaitNext") && !ui.wiz.open -> said(f.human, false)
            key == null -> ui.say(f.human, f.next, bad = l.optString("voice") == "bad")
            key.optString("does") == "copy" -> ui.say(f.human, f.next, key = key.optString("word"), bad = true) { copy(key.optString("with")) }
            else -> ui.say(f.human, f.next, key = key.optString("word")) { ui.nav.push(Place("restore")); look() }
        }
    }

    override fun openExternal(url: String): String? {
        return try {
            app.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
            null
        } catch (e: ActivityNotFoundException) {
            "E_APP_OPEN · ${e.message ?: "no app opens it"}"
        } catch (e: SecurityException) {
            "E_APP_OPEN · ${e.message ?: "refused"}"
        }
    }

    fun go(p: Place) {
        ui.nav.push(p)
        look()
    }

    fun tab(to: String) {
        ui.nav.go(to)
        look()
    }

    fun back(): Boolean {
        val leaving = ui.nav.here
        if (!ui.nav.back()) return false
        left(leaving.page)
        look()
        return true
    }

    private fun left(page: String) {
        when (page) {
            "olddata" -> act("LeaveOldData")
            "note" -> ui.note.clear()
            "pinchange" -> ui.pc.clear()
            "restore" -> {
                ui.restoreFile = null
                ui.restorePassword = ""
                ui.troubles.remove("restore")
            }
            "newgrant", "relicense" -> leaveGrant()
            "addheld" -> leaveAdd()
            "kitnew" -> leaveKit()
            "kitread" -> leaveCheck("kit")
            "grantread" -> leaveCheck("grant")
            "bookread" -> {
                run { e -> e.letGo("book") }
                ui.other.view = "sum"
                ui.troubles.remove(BOOK)
            }
            "reccode" -> run { e -> e.letGo("code") }
            "faceaccount", "facekey" -> {
                ui.face.blank()
                ui.troubles.remove(FACENEW)
            }
            "keyout", "signin" -> ui.own.blank()
            "backup" -> leaveBackup()
            "fullrestore" -> leavePeek()
            "netadd" -> ui.wiz.chain.clear()
        }
    }
}

fun resultOf(kind: String): List<String>? = when (kind) {
    "verify" -> listOf("kitread", "reccode")
    "check" -> listOf("grantread")
    "book", "diligence" -> listOf("bookread")
    else -> null
}

fun placeFor(go: String, role: String): Pair<String, List<Place>>? {
    val (kind, id) = go.substringBefore(':') to go.substringAfter(':', "")
    return when (kind) {
        "grant" -> if (role == "grantee") "held" to listOf(Place("relicensed"), Place("grant", id)) else "grants" to listOf(Place("grant", id))
        "held" -> if (role == "grantee") "held" to listOf(Place("heldone", id)) else null
        "entry" -> "home" to listOf(Place("ledger"), Place("entry", id))
        "rotate" -> "settings" to listOf(Place("keys"), Place("rotate"))
        "net" -> "settings" to listOf(Place("net"))
        "about" -> "settings" to listOf(Place("about"))
        "ledger" -> "home" to listOf(Place("ledger"))
        else -> null
    }
}
