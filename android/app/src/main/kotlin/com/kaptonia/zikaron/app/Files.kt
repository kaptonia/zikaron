package com.kaptonia.zikaron.app

import android.app.Activity
import android.content.ClipData
import android.content.ContentValues
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import android.provider.MediaStore
import android.provider.OpenableColumns
import android.webkit.MimeTypeMap
import androidx.activity.result.contract.ActivityResultContract
import androidx.core.content.FileProvider
import java.io.File
import java.io.IOException
import java.io.InputStream
import java.util.concurrent.Executors

const val OCTETS = "application/octet-stream"

internal const val MANIFEST = "mirror.json"

internal fun anothers(theirs: String?, root: String): Boolean = theirs != null && !theirs.equals(root, ignoreCase = true)

private const val ALBUM = "Pictures/Zikaron"

fun mimeOf(name: String): String = MimeTypeMap.getSingleton().getMimeTypeFromExtension(name.substringAfterLast('.', "").lowercase()) ?: OCTETS

class SaveAs : ActivityResultContract<String, Uri?>() {
    override fun createIntent(context: Context, input: String): Intent = Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType(mimeOf(input)).putExtra(Intent.EXTRA_TITLE, input)

    override fun parseResult(resultCode: Int, intent: Intent?): Uri? = intent.takeIf { resultCode == Activity.RESULT_OK }?.data
}

class Asked(val what: String, val done: (List<Uri>) -> Unit)

class Files(private val app: Context, private val host: Host) {
    private val exec = Executors.newSingleThreadExecutor { r -> Thread(r, "zikaron-files").apply { isDaemon = true } }
    private val resolver get() = app.contentResolver
    var asked: Asked? = null
        private set

    init {
        exec.execute { shared().deleteRecursively() }
    }

    private fun shared(): File = File(app.cacheDir, "share")

    fun later(work: () -> Unit) = exec.execute { runCatching(work).onFailure { x -> host.main.post { host.trouble(Trouble("", w("FileUnread"), w("FaultNextNonceUsed"), host.raw(x), "")) } } }

    fun fresh(): File = File(shared(), System.nanoTime().toString(16)).apply { mkdirs() }

    fun clearShared() = exec.execute { shared().deleteRecursively() }

    fun waiting(what: String, done: (List<Uri>) -> Unit) {
        asked = Asked(what, done)
        if (what.startsWith("save")) host.kept.edit().putString("saving", what).apply()
    }

    fun answered(uris: List<Uri>) {
        val a = asked
        asked = null
        val was = host.kept.getString("saving", null)
        if (was != null) host.kept.edit().remove("saving").apply()
        if (a != null) return a.done(uris)
        if (uris.isEmpty()) return
        if (was == null) {
            host.whenUp { host.ui.say(w("FileUnread"), w("FileUnreadNext"), bad = true) }
            return
        }
        exec.execute { uris.forEach { runCatching { DocumentsContract.deleteDocument(resolver, it) } } }
        host.whenUp { host.ui.say(if (was == "save-file") w("FileUnsaved") else if (was == "save-hand") w("HandUnsure") else if (was == "save-original") w("OriginalNotSaved") else if (was == "save-key") w("KeyFileUnsaved") else w("BackupNotKept"), bad = true, ms = 8000) }
    }

    private fun named(uri: Uri): Pair<String, Long> {
        val got = runCatching {
            resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE), null, null, null)?.use { c ->
                if (c.moveToFirst()) c.getString(0) to (if (c.isNull(1)) -1L else c.getLong(1)) else null
            }
        }.getOrNull()
        return fileName(got?.first ?: uri.lastPathSegment) to (got?.second ?: -1L)
    }

    private fun room(kind: String): File = File((host.engine ?: throw IOException("the engine is not up")).room(kind))

    private fun drop(room: File) {
        runCatching { host.engine?.done(room.path) }
    }

    private fun into(uri: Uri, to: File, tick: (Long) -> Unit = {}): Long {
        val input = resolver.openInputStream(uri) ?: throw IOException("the file did not open")
        return to.outputStream().use { out -> input.use { pour(it, out, tick) } }
    }

    fun one(uri: Uri, kind: String = "pick", done: (Picked?) -> Unit) = exec.execute {
        val got = runCatching {
            val dir = room(kind)
            try {
                val name = named(uri).first
                val at = File(dir, name)
                Picked(name, at, into(uri, at))
            } catch (e: Exception) {
                drop(dir)
                throw e
            }
        }.getOrNull()
        host.main.post {
            if (got == null) host.ui.say(w("FileUnread"), w("FileUnreadNext"), bad = true)
            done(got)
        }
    }

    fun peek(uri: Uri, done: (String, Picked?) -> Unit) = one(uri) { p ->
        if (p == null) done("other", null) else later {
            val kind = runCatching { host.engine?.whatIs(p.file.path) }.getOrNull() ?: "other"
            if (kind == "other") drop(p.file)
            host.main.post { done(kind, p) }
        }
    }

    private inner class Doc(val tree: Uri, val id: String, override val name: String, override val dir: Boolean, override val away: Boolean, override val size: Long) : Leaf {
        override fun kids(): List<Leaf>? {
            val cols = arrayOf(DocumentsContract.Document.COLUMN_DOCUMENT_ID, DocumentsContract.Document.COLUMN_DISPLAY_NAME, DocumentsContract.Document.COLUMN_MIME_TYPE, DocumentsContract.Document.COLUMN_FLAGS, DocumentsContract.Document.COLUMN_SIZE)
            return resolver.query(DocumentsContract.buildChildDocumentsUriUsingTree(tree, id), cols, null, null, null)?.use { c ->
                buildList {
                    while (c.moveToNext()) add(Doc(tree, c.getString(0), c.getString(1).orEmpty(), c.getString(2) == DocumentsContract.Document.MIME_TYPE_DIR, c.getInt(3) and DocumentsContract.Document.FLAG_VIRTUAL_DOCUMENT != 0, if (c.isNull(4)) -1L else c.getLong(4)))
                }
            }
        }

        override fun open(): InputStream? = resolver.openInputStream(DocumentsContract.buildDocumentUriUsingTree(tree, id))
    }

    private fun rootOf(tree: Uri): Doc {
        val id = DocumentsContract.getTreeDocumentId(tree)
        val name = resolver.query(DocumentsContract.buildDocumentUriUsingTree(tree, id), arrayOf(DocumentsContract.Document.COLUMN_DISPLAY_NAME), null, null, null)?.use { c -> if (c.moveToFirst()) c.getString(0) else null }
        return Doc(tree, id, fileName(name), dir = true, away = false, size = -1)
    }

    fun folder(tree: Uri, kind: String = "pick", done: (Picked?) -> Unit) = exec.execute {
        var why: Untaken? = null
        val got = try {
            val dir = room(kind)
            try {
                val root = rootOf(tree)
                val at = File(dir, root.name)
                Picked(root.name, at, takeTree(root, at))
            } catch (e: Exception) {
                drop(dir)
                throw e
            }
        } catch (e: Exception) {
            why = untaken(e)
            null
        }
        host.main.post {
            why?.let { u -> host.trouble(Trouble("", if (u.kind == "odd") w("FolderOdd") else w("FolderUnread"), w("PickOtherFolder"), u.raw, "")) }
            done(got)
        }
    }

    private fun keepOne(id: ULong, uri: Uri, kind: String, name: String, size: Long) {
        val e = host.engine ?: return
        val dir = File(e.room(kind))
        try {
            val at = File(dir, name)
            var told = 0L
            into(uri, at) { n ->
                val part = if (size > 0) n * 1000 / size else 0
                if (part - told >= 20) {
                    told = part
                    e.keepPart(id, part.toULong())
                    host.look()
                }
            }
            if (mimeOf(name).startsWith("image/")) host.photos.seed(id.toLong(), at)
            e.keep(id, at.path)
        } catch (x: Exception) {
            runCatching { e.done(dir.path) }
            val u = untaken(x)
            runCatching { e.keepFail(id, u.kind, u.raw) }
        }
        host.look()
    }

    fun keepAll(uris: List<Uri>, from: String) = exec.execute {
        val e = host.engine ?: return@execute
        val opened = uris.map { uri ->
            val (name, size) = named(uri)
            val id = e.keepOpen(name, from, false, size.coerceAtLeast(0).toULong())
            Triple(id, uri, name to size)
        }
        host.main.post { opened.forEach { (id, uri, _) -> host.ui.cap.uris[id.toLong()] = uri to from } }
        host.look()
        for ((id, uri, n) in opened) keepOne(id, uri, if (from == "share") "share" else "pick", n.first, n.second)
    }

    fun keepFolder(tree: Uri, again: ULong? = null) = exec.execute {
        val e = host.engine ?: return@execute
        val root = runCatching { rootOf(tree) }.getOrNull()
        val id = again ?: e.keepOpen(root?.name ?: "folder", "file", true, 0uL)
        host.main.post { host.ui.cap.uris[id.toLong()] = tree to "folder" }
        host.look()
        val dir = File(e.room("pick"))
        try {
            if (root == null) throw Untaken("gone", tree.lastPathSegment.orEmpty())
            val at = File(dir, root.name)
            takeTree(root, at)
            e.keep(id, at.path)
        } catch (x: Exception) {
            runCatching { e.done(dir.path) }
            val u = untaken(x)
            runCatching { e.keepFail(id, u.kind, u.raw) }
        }
        host.look()
    }

    fun again(id: Long) = exec.execute {
        val e = host.engine ?: return@execute
        val here = e.keepAgain(id.toULong())
        host.look()
        if (here) return@execute
        val (uri, from) = host.ui.cap.uris[id] ?: run {
            e.keepFail(id.toULong(), "gone", "")
            return@execute host.look()
        }
        if (from == "folder") {
            host.main.post { keepFolder(uri, id.toULong()) }
        } else {
            val (name, size) = named(uri)
            keepOne(id.toULong(), uri, if (from == "share") "share" else "pick", name, size)
        }
    }

    fun keepShot(file: File) = exec.execute {
        val e = host.engine ?: return@execute
        val id = e.keepOpen(file.name, "shot", false, file.length().toULong())
        host.look()
        host.photos.seed(id.toLong(), file)
        if (host.kept.getBoolean("album", true)) runCatching { album(file) }.onFailure { x ->
            host.main.post { host.trouble(Trouble("", w("AlbumFailed"), w("AlbumFailedNext"), x.message ?: x.toString(), "")) }
        }
        e.keep(id, file.path)
        host.look()
    }

    private fun album(file: File) {
        val cells = ContentValues().apply {
            put(MediaStore.Images.Media.DISPLAY_NAME, file.name)
            put(MediaStore.Images.Media.MIME_TYPE, "image/jpeg")
            put(MediaStore.Images.Media.RELATIVE_PATH, ALBUM)
            put(MediaStore.Images.Media.IS_PENDING, 1)
        }
        val at = resolver.insert(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, cells) ?: throw IOException("the photo library gave no place")
        val got = store({ resolver.openOutputStream(at) }, { file.inputStream() }, { resolver.delete(at, null, null) })
        if (got is Stored.Failed) throw IOException(got.raw)
        resolver.update(at, ContentValues().apply { put(MediaStore.Images.Media.IS_PENDING, 0) }, null, null)
    }

    fun storeInto(uri: Uri, file: File, done: (Stored) -> Unit) = exec.execute {
        val got = store({ resolver.openOutputStream(uri, "wt") }, { file.inputStream() }, { DocumentsContract.deleteDocument(resolver, uri) })
        host.main.post { done(got) }
    }

    fun treeName(tree: Uri): String = rootOf(tree).name

    private inner class Tree(val tree: Uri, val id: String) : Shelf {
        private val kids by lazy { Doc(tree, id, "", dir = true, away = false, size = -1).kids().orEmpty().filterIsInstance<Doc>() }
        private val at get() = DocumentsContract.buildDocumentUriUsingTree(tree, id)

        override fun names(): Set<String> = kids.map { it.name }.toSet()

        fun kid(name: String): Doc? = kids.firstOrNull { it.name == name }

        fun uri(d: Doc): Uri = DocumentsContract.buildDocumentUriUsingTree(tree, d.id)

        override fun file(name: String): Slot {
            var made: Uri? = null
            return Slot({
                made = DocumentsContract.createDocument(resolver, at, mimeOf(name), name)
                made?.let { resolver.openOutputStream(it, "wt") }
            }, { made?.let { DocumentsContract.deleteDocument(resolver, it) } })
        }

        override fun room(name: String): Pair<Shelf, () -> Unit> {
            val got = DocumentsContract.createDocument(resolver, at, DocumentsContract.Document.MIME_TYPE_DIR, name) ?: throw IOException("the folder was not made")
            return Tree(tree, DocumentsContract.getDocumentId(got)) to { DocumentsContract.deleteDocument(resolver, got) }
        }
    }

    private fun shelfOf(tree: Uri) = Tree(tree, DocumentsContract.getTreeDocumentId(tree))

    fun shelveInto(tree: Uri, from: File, whole: Boolean = false, done: (Int, String?) -> Unit) = exec.execute {
        val (n, raw) = try {
            shelve(if (whole) listOf(from) else from.listFiles().orEmpty().sortedBy { it.name }, shelfOf(tree))
        } catch (e: Exception) {
            0 to (e.message ?: e.toString())
        }
        host.main.post { done(n, raw) }
    }

    fun mirrorTaken(tree: Uri, root: String, done: (Boolean, String?) -> Unit) = exec.execute {
        val got = try {
            val at = shelfOf(tree)
            val theirs = at.kid(MANIFEST)?.let { d -> resolver.openInputStream(at.uri(d))?.use { it.readBytes() } }?.let { uniffi.zikaron_mobile.mirrorRoot(it) ?: "?" }
            anothers(theirs, root) to null
        } catch (e: Exception) {
            false to (e.message ?: e.toString()).ifEmpty { e.toString() }
        }
        host.main.post { done(got.first, got.second) }
    }

    fun mirrorInto(tree: Uri, from: File, done: (Int, String?) -> Unit) = exec.execute {
        val got = try {
            val at = shelfOf(tree)
            val manifest = at.kid(MANIFEST)
            var n = 0
            fun fill(dir: File, shelf: Tree) {
                for (f in dir.listFiles().orEmpty().sortedBy { it.name }) {
                    if (f.isDirectory) {
                        fill(f, shelf.kid(f.name)?.let { Tree(tree, it.id) } ?: shelf.room(f.name).first as Tree)
                        continue
                    }
                    if (f.name == MANIFEST || shelf.kid(f.name)?.size == f.length()) continue
                    val was = shelf.kid(f.name)
                    val spot = if (was == null) shelf.file(f.name) else Slot({ resolver.openOutputStream(shelf.uri(was), "wt") }, {})
                    (store(spot.open, { f.inputStream() }, spot.drop) as? Stored.Failed)?.let { throw IOException(it.raw) }
                    n++
                }
            }
            fill(from, at)
            val last = File(from, MANIFEST)
            if (last.isFile) {
                val spot = if (manifest == null) at.file(MANIFEST) else Slot({ resolver.openOutputStream(at.uri(manifest), "wt") }, {})
                (store(spot.open, { last.inputStream() }, spot.drop) as? Stored.Failed)?.let { throw IOException(it.raw) }
            }
            n to null
        } catch (e: Exception) {
            from.deleteRecursively()
            0 to (e.message ?: e.toString()).ifEmpty { e.toString() }
        }
        host.main.post { done(got.first, got.second) }
    }

    fun originalFile(content: String): File = original(content)

    private fun original(content: String): File {
        val out = room("out")
        try {
            return File((host.engine ?: throw IOException("the engine is not up")).originalOut(content, out.path))
        } catch (e: Exception) {
            drop(out)
            throw e
        }
    }

    fun storeOriginal(uri: Uri, content: String, done: (Stored) -> Unit) = exec.execute {
        val got = try {
            val file = original(content)
            store({ resolver.openOutputStream(uri, "wt") }, { file.inputStream() }, { DocumentsContract.deleteDocument(resolver, uri) }).also { drop(file) }
        } catch (e: Exception) {
            runCatching { DocumentsContract.deleteDocument(resolver, uri) }
            Stored.Failed(host.raw(e))
        }
        host.main.post { done(got) }
    }

    fun storeOriginals(tree: Uri, contents: List<String>, stop: () -> Boolean = { false }, tick: (Int) -> Unit = {}, done: (Int, Stored) -> Unit) = exec.execute {
        val parent = DocumentsContract.buildDocumentUriUsingTree(tree, DocumentsContract.getTreeDocumentId(tree))
        var n = 0
        var got: Stored = Stored.Done
        for (c in contents) {
            if (stop()) break
            got = try {
                val file = original(c)
                var made: Uri? = null
                store({
                    made = DocumentsContract.createDocument(resolver, parent, mimeOf(file.name), file.name)
                    made?.let { resolver.openOutputStream(it, "wt") }
                }, { file.inputStream() }, { made?.let { DocumentsContract.deleteDocument(resolver, it) } }).also { drop(file) }
            } catch (e: Exception) {
                Stored.Failed(host.raw(e))
            }
            if (got != Stored.Done) break
            n++
            tick(n)
        }
        host.main.post { done(n, got) }
    }

    private fun handed(file: File): Uri {
        val dir = File(shared(), System.nanoTime().toString(16)).apply { mkdirs() }
        val to = File(dir, file.name)
        file.inputStream().use { i -> to.outputStream().use { o -> pour(i, o) } }
        return FileProvider.getUriForFile(app, "${app.packageName}.files", to)
    }

    private fun begin(at: Uri, send: Boolean, mime: String) = host.main.post {
        val i = if (send) Intent(Intent.ACTION_SEND).setType(mime).putExtra(Intent.EXTRA_STREAM, at) else Intent(Intent.ACTION_VIEW).setDataAndType(at, mime)
        i.clipData = ClipData.newRawUri(null, at)
        i.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        runCatching { host.activity?.startActivity(Intent.createChooser(i, null)) }.onFailure { host.ui.say(w("FileNoApp"), w("FileNoAppNext"), bad = true) }
    }

    fun share(file: File, mime: String = OCTETS, over: () -> Unit = {}) = exec.execute {
        runCatching { begin(handed(file), true, mime) }.also { host.main.post(over) }.onFailure { x -> host.main.post { host.trouble(Trouble("", w("FileUnread"), w("FaultNextNonceUsed"), host.raw(x), "")) } }
    }

    fun openOriginal(content: String) = exec.execute {
        runCatching {
            val file = original(content)
            try {
                begin(handed(file), false, mimeOf(file.name))
            } finally {
                drop(file)
            }
        }.onFailure { x -> host.main.post { host.trouble(Trouble("", w("OriginalShut"), w("FaultNextNonceUsed"), host.raw(x), "")) } }
    }
}
