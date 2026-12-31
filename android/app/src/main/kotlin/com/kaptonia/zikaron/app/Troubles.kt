package com.kaptonia.zikaron.app

import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos

private const val FRAMES = 2

class Troubles {
    private val all = mutableStateMapOf<String, Trouble>()
    private val drawn = HashMap<String, Int>()
    private val fresh = LinkedHashSet<String>()
    private val landed = LinkedHashSet<String>()
    var due by mutableIntStateOf(0)
        private set

    @Composable
    operator fun get(face: String): Trouble? {
        DisposableEffect(face) {
            draws(face, true)
            onDispose { draws(face, false) }
        }
        return all[face]
    }

    fun draws(face: String, on: Boolean) {
        drawn[face] = (drawn[face] ?: 0) + if (on) 1 else -1
    }

    fun peek(face: String): Trouble? = all[face]

    fun put(face: String, f: Trouble) {
        all[face] = f
        fresh += face
    }

    fun take(face: String): Trouble? {
        fresh -= face
        landed -= face
        return all.remove(face)
    }

    fun remove(face: String) {
        take(face)
    }

    fun clear() {
        all.clear()
        fresh.clear()
        landed.clear()
    }

    fun land() {
        if (fresh.isEmpty()) return
        landed += fresh
        fresh.clear()
        due++
    }

    fun unseen(): List<Trouble> {
        val out = landed.filter { (drawn[it] ?: 0) == 0 }.mapNotNull { all[it] }
        landed.clear()
        return out
    }
}

@Composable
fun SaidNowhereElse(host: Host) {
    val troubles = host.ui.troubles
    val due = troubles.due
    LaunchedEffect(due) {
        repeat(FRAMES) { withFrameNanos {} }
        troubles.unseen().forEach(host::trouble)
    }
}
