package com.kaptonia.zikaron.app

import java.io.File
import javax.xml.parsers.DocumentBuilderFactory
import org.junit.Assert.assertEquals
import org.junit.Test
import org.w3c.dom.Element

class InstallReplyTest {
    private val app = File("src/main")

    @Test
    fun only_the_system_hands_in_what_the_installer_answered() {
        val doc = DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(File(app, "AndroidManifest.xml"))
        val parts = listOf("activity", "activity-alias", "service", "receiver", "provider").flatMap { tag ->
            val all = doc.getElementsByTagName(tag)
            (0 until all.length).map { all.item(it) as Element }
        }
        fun name(e: Element) = e.getAttribute("android:name")
        val reply = parts.single { name(it) == ".InstallReply" }
        assertEquals("victim: one with a hostile app beside this one, which has this app open whatever it hands over", "false", reply.getAttribute("android:exported"))
        assertEquals(0, reply.getElementsByTagName("intent-filter").length)
        assertEquals("the one door open to other apps", listOf(".MainActivity"), parts.filter { it.getAttribute("android:exported") == "true" }.map(::name))
        val source = File(app, "kotlin/com/kaptonia/zikaron/app").walk().filter { it.extension == "kt" }.toList()
        assertEquals("the installer's answer is read in one file", listOf("Install.kt"), source.filter { "EXTRA_STATUS" in it.readText() || "EXTRA_INTENT" in it.readText() }.map { it.name })
        assertEquals("and that file's reader is called from the closed door alone", 1, source.sumOf { Regex("""\bInstall\.landed\(""").findAll(it.readText()).count() })
    }
}
