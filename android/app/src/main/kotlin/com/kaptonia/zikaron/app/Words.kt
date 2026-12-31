package com.kaptonia.zikaron.app

object Words {
    @Volatile
    var lang: String = "en"

    fun system(): String = android.content.res.Resources.getSystem().configuration.locales[0].toLanguageTag()

    fun locale(lang: String): java.util.Locale = java.util.Locale.forLanguageTag(lang)

    private val cache = HashMap<String, String>()

    fun t(key: String): String {
        val l = lang
        return synchronized(cache) { cache.getOrPut("$l:$key") { uniffi.zikaron_mobile.word(l, key) } }
    }

    fun fill(key: String, vararg args: String): String {
        var s = t(key)
        args.forEachIndexed { i, a -> s = s.replace("{$i}", a) }
        return s
    }
}

fun w(key: String): String = Words.t(key)
