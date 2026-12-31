package com.kaptonia.zikaron.app

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertNull
import org.junit.Test

class SealedPinTest {
    private val iv = ByteArray(12) { (it + 1).toByte() }
    private val body = ByteArray(24) { (it + 40).toByte() }

    @Test
    fun a_sealed_file_cut_short_is_no_sealed_file() {
        val whole = SealedPin(iv, body).bytes()
        val file = java.io.File.createTempFile("passcode", ".sealed")
        for (n in 0..1 + 12 + 16) {
            file.writeBytes(whole.copyOf(n))
            assertNull("$n bytes; victim: one whose phone lost power while the file was written, and whose app closes at every start", SealedPin.at(file))
        }
        file.writeBytes(ByteArray(whole.size))
        assertNull("the length is there and the bytes never were", SealedPin.at(file))
        file.writeBytes(byteArrayOf(127) + whole.drop(1))
        assertNull("a length of its own that runs past the end", SealedPin.at(file))
        file.delete()
        assertNull(SealedPin.at(file))
    }

    @Test
    fun a_whole_one_reads_back_as_it_was_written() {
        val got = SealedPin.of(SealedPin(iv, body).bytes()) ?: error("whole")
        assertArrayEquals(iv, got.iv)
        assertArrayEquals(body, got.body)
    }
}
