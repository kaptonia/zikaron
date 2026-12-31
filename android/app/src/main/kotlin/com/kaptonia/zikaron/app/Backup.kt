package com.kaptonia.zikaron.app

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

const val BACKUP = "backup"

@Composable
fun BackupPage(host: Host, act: MainActivity, leave: () -> Unit) {
    val ui = host.ui
    val b = ui.backup
    val back = ui.snap("wizard")?.obj("backing")
    val busy = ui.busy(BACKUP)
    val file = b.ready
    val f = ui.troubles[BACKUP]
    val wrongPin = f?.code == "PIN_WRONG"
    val said = ui.shown("wizard").optString("carries")
    val need = listOfNotNull(
        w("BackupPasswordPlain").takeIf { b.password.isEmpty() },
        w("BackupPasswordAgain").takeIf { b.again.length < b.password.length || b.again.isEmpty() },
        w("IdPinGate").takeIf { b.pin.length < PIN_LEN },
    )
    LaunchedEffect(file) { if (file != null && !b.offered) { b.offered = true; host.storeBackup(leave) } }
    Page(w("BackupExportTitle"), leave, held = busy || b.storing, foot = {
        if (file != null) FootBar {
            Second(w("PhoneShare"), icon = Sym.share, enabled = !b.storing) { host.files.share(file) }
            Main(w("ReadNetSave"), busy = b.storing) { host.storeBackup(leave) }
        } else FootBar(if (busy || need.isEmpty()) "" else Words.fill("GrantStillNeed", need.joinToString(w("ListJoin")))) {
            Main(if (busy) w("PhoneExporting") else w("IdExportGroup"), enabled = need.isEmpty() && pwFit(b.password, b.again), busy = busy) {
                host.room("out") { dir -> host.act("ExportBackup", "pin" to b.pin, "password" to b.password, "again" to b.again, "dir" to dir, face = BACKUP) { got ->
                    b.pin = ""
                    if (got.optBoolean("ok")) {
                        b.password = ""
                        b.again = ""
                    }
                } }
            }
        }
    }) {
        when {
            file != null -> {
                ResHead(Sym.backup, w("PhoneBackupReady"))
                KvRow(w("BackupFileName"), file.name, stack = true)
                KvRow(w("DataContent"), said, stack = true)
            }
            busy && back != null -> Column(Modifier.padding(horizontal = 16.dp, vertical = 8.dp)) {
                val at = back.optInt("at")
                Steps(back.arr("steps").texts().mapIndexed { i, t -> StepRow(t, if (i < at) "done" else if (i == at) "now" else "todo") })
            }
            else -> {
                KvRow(w("DataContent"), said, stack = true)
                KvRow(w("BackupWithout"), w("OriginalsKept"), stack = true)
                FormCol {
                    Field(w("BackupPasswordPlain"), b.password, { b.password = it }, enabled = !busy, secret = true, help = w("IdPasswordHint"), err = pwShort(b.password, b.again))
                    Field(w("BackupPasswordAgain"), b.again, { b.again = it }, enabled = !busy, secret = true, err = pwOther(b.password, b.again), tail = pwTail(b.password, b.again))
                    PinField(w("IdPinGate"), b.pin, { b.pin = it; ui.troubles.remove(BACKUP) }, enabled = !busy, err = if (wrongPin) Words.fill("PinWrongLeft", f?.tail.orEmpty()) else "")
                }
                if (!wrongPin) {
                    Gap(12)
                    ErrBox(f)
                }
                Gap(8)
                FoldRow(w("SetEvidence")) {
                    KvRow(w("BackupHeader"), w("BackupHeaderSay"), stack = true)
                    KvRow(w("BackupCipher"), w("DataBackupHowSay"), stack = true)
                    KvRow(w("BackupWithout"), w("BackupWithoutSay"), stack = true)
                }
            }
        }
    }
}
