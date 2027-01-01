# Zikaron User Manual

Zikaron is an application that runs on your own device. It records your works or files in an append-only ledger, anchors that ledger to Ethereum (or the layer-2 network you choose), and lets you issue grants from it. Whoever receives a grant can verify it independently, on any machine.

This manual describes the preview release 0.2.6.1; package file names are those of the stable release 0.2.6. Its chapters describe the desktop app, and chapter 13 covers what differs in the Android app. Words that appear in the interface are quoted exactly as the window shows them.

---

## 1 · Concepts

**Identity.** An identity is a set of signing keys. There are two kinds:

- **Recovery-phrase identity**: derived from 12 recovery words. It has two keys, one for the Recorder role and one for the User role.
- **Local-key identity**: an imported private key or key file. It fills only the one role chosen when it was imported.

**Two roles.** Every identity has a "Recorder" role and a "User" role. You switch between them at the top of the sidebar. Each role has its own key, address and ledger (data folder).

- **Recorder**: records your own works and issues grants.
- **User**: receives other people's grants, verifies them, and can sublicense them.

A recovery-phrase identity derives its two keys at `m/44'/60'/0'/0/0` (Recorder) and `m/44'/60'/0'/0/1` (User). The two addresses differ, and each needs a little gas. Each identity records the network it chose, shared by both its roles; identities on one machine may use different chains.

**Root and key in office.** Each role's address is its root: the identity page, the address book, "Copy address", and the layout of backups and mirrors all use it, and others grant to it and encrypt to it. Entries are signed and transactions sent with the key in office. A new identity's key in office is its root; after a key change (see "Identity and keys") the key in office is the next key and the root stays. Generation g of a recovery-phrase identity's keys is derived at `m/44'/60'/0'/g/0` (Recorder) and `m/44'/60'/0'/g/1` (User); generation 0 is the two paths above.

**Ledger.** Each role has its own ledger: a chain of signed entries that can only be appended to. Old entries are never changed or removed. The first entry is "Create the ledger", the ledger's one and only root. Entry types:

| Type | What it is |
|---|---|
| Create the ledger | The root of the ledger |
| Record | The content fingerprint of one record |
| Grant | Lets an address use a record for a period of time |
| Revocation | Revokes a grant |
| Note on entry | Adds a note to an earlier entry |
| Key handover | Hands the ledger to the next key (a key change) or to someone else (a handover) |
| Moved to the new law | The old-law ledger's last entry; the new law's "Create the ledger" follows it |
| Adoption (old law) | An adoption entry of a 0.1.x ledger, read only |
| Deletion | Marks a record as deleted (see Appendix C) |

**New law and old law.** From 0.2.0 ledgers are written under `zikaron/2`; a ledger 0.1.x wrote is old law (`zikaron/1`). Once upgraded (see "Upgrading to the new law" in section 3) an old-law ledger is one ledger in two segments: the old one ends at "Moved to the new law", the new one starts at the new law's "Create the ledger"; the Ledger page lists both in one table with a line between them. The old segment's anchors stay valid.

**Putting on chain (anchoring).** New entries wait in the "Pending" queue until a transaction on the identity's network (Ethereum mainnet, or Arbitrum One, OP Mainnet and so on) carries them; after that they are on chain. The whole queue can go out at once for the cost of a single transaction. Once an entry is on chain, anyone can check against the chain that the ledger held it at that moment. A data folder that moved chain has several: new entries go on the current chain, key changes and the move to the new law on every one, and the ledger check reads the anchors on all of them.

**Grant.** A grant entry names the grantee, the record, the validity period and the terms file fingerprint. There are two ways to hand one over:

- **Grant code**: a line of text starting with `zikaron-grant:`. It lets the receiver verify only the signature and the validity period.
- **Grant package**: a `.zkgrant` file that carries the grant chain's hops and what the full check needs of the issuer's ledger (for a grant with a revocation member, that hop, the record it names and the ledger's genesis, key changes and moves; for an older grant without the member, the whole ledger), so the receiver can run the full check; it can carry the original, which the receiver takes out by the granted work, and can be encrypted for the grantee. Grant files 0.1.x exported are still read.

A User can also write a **sublicense** in their own ledger, passing an upstream grant on to someone else.

**Record kit.** One file (`.zkit`) or a folder exported from a ledger. It holds the chosen entries, the original files and where each entry is anchored (chain and transaction), so someone else can verify them.

**Local encryption.** All local data is encrypted under one master key, and the master key is opened by an 8-character passcode. While the app is locked, none of the local data can be read.

**An identity's faces.** The Recorder writes platform accounts, addresses on chain and a display name into the ledger, each sent on the home chain in a transaction carrying its bytes; anyone holding only the chain reads from the root the faces that stand now (the Persona page, "Other ledgers" on the check page, `face-table`). A home chain is opened first; each chain's succession book is entered to hold the key in office.

**Primary identity.** The first identity created on a machine is its primary identity by default; another can be made primary later in Settings › Identity key. Only the primary identity's recovery phrase or key file can reset a forgotten passcode (see section 5).

---

## 2 · Installation

For the Android package, see chapter 13.

Version 0.2.6 comes as packages for macOS with Apple silicon, for x86_64 Linux and for x86_64 Windows, as a zip for x86_64 Windows, and as command-line packages for x86_64 and aarch64 Linux servers. Every package carries this app's licence (`LICENSE-NOTICE.txt`, `LICENSE.txt`, `LICENSE-CC0.txt`) and the third-party licences (`THIRD-PARTY-LICENSES.txt`): on macOS in `Zikaron.app/Contents/Resources/`, on Linux in `/usr/share/doc/zikaron-desk/`, on Windows in the programs' folder; in the app they are under "About".

**Upgrading from an earlier version.** From 0.2.6: install over it; existing data is used as it is, with no step by hand; this version changes no format of ledgers, record kits or whole-machine backups, and 0.2.6 still reads data it has written, but do not have both open on one data folder at once. From 0.2.5: install over it; existing data is used as it is, with no step by hand, and this version changes no format of ledgers or record kits. When a data folder opens, a preset chain whose nodes are still exactly those some version shipped with takes this version's four as a set (see Appendix A); nodes you added, removed or changed are left alone. 0.2.5 still reads data this version has written, but do not have both open on one data folder at once. Some answers have changed, and scripts reading them need to follow: sending again a transaction that stands behind an empty nonce answers `E_NONCE_GAP` (exit 1); when a batch holds entries already on chain, the others are sent all the same, and `anchor` names those that left the queue in `held` and those still to send in `owed`; `leftOut` of `kit-export` also lists the records without an original, by their work digests; an estimate past 200,000 no longer answers `E_GAS_REFUSED`. From 0.2.4, 0.2.4.1 or 0.2.4.2: install over it; existing data is used as it is, with no step by hand, and this version changes no format of ledgers or record kits. When a data folder opens, each chain the app has a log index node for gets it as long as one of its nodes is public, your own included; one that read "Not in use" is used from then on, and one removed is not given again. The nodes of a preset chain are replaced as described above for 0.2.5. A test-mode data folder gets Base Sepolia once its contracts pass the check. Those versions still read data this version has written, but do not have two versions open on one data folder at once. Besides those above, these answers have changed since 0.2.4: a file or package that cannot be written answers `E_IO`, `E_OCCUPIED`, `E_BAD_PATH` or `E_DUPLICATE_PATH` instead of `E_LEDGER`; an item that is not in the list answers `E_NOT_IN_LIST`; `kit-verify` given a `--work` or `--file` with no matching record answers `E_RECORDS` (exit 1), and so does a package that holds no record of a work (exit 3); `anchor --ledger`, when it has to read the chain for entries outside the queue and cannot, answers `E_SEND_REFUSED` (exit 4); after a whole-machine backup is restored, after `take-writer` takes over another machine's data and after `adopt` takes in new entries, until the ledger has been checked against the chain, writing an entry answers `E_READ_ONLY` and sending answers `E_SEND_REFUSED`, both with `token` `LEDGER_NOT_FETCHED`; the same `anchor` run again answers the earlier transaction's `tx` while that one can still go out; a command through the desktop that is cut off by a lock or a quit and may already have been done answers `E_OUTCOME_LOST` (exit 4); `clean` lists the on-chain proofs folder beside each record package as a `proofs` row. From 0.2.3: install over it; existing data is used as it is, with no step by hand. This machine's data stays where it is, and this version changes no format of ledgers or record kits. When a data folder opens, each chain on the preset registry with a public node, the owner's own included, gets the preset log index node (see Settings › Network), and one removed is not given again; a test-mode data folder gets OP Sepolia and Base Sepolia once their contracts pass the check. After upgrading, do not open the same data with 0.2.3 again: 0.2.3 drops each chain's log index nodes as soon as it saves the settings, and does not know the bridge deposit records. Logs no longer count as single-source, a direct `anchor` every node refuses outright answers `E_SEND_REFUSED` (exit 1), and a machine data folder that cannot be found answers `E_NO_MACHINE` (exit 1); scripts reading these answers need to follow. Where a data folder lies inside a machine folder while the environment names another, a send 0.2.3 left unfinished in the folder the environment names is not seen by this version; finish it in 0.2.3 before upgrading. From 0.2.2: install over it; existing data is used as it is, with no step by hand. This machine's data stays where it is, this version changes no format of ledgers, settings or record kits, and the two update switches are written to the machine settings only once changed, so 0.2.2 still reads the data this version writes. On Windows, moving from the zip to the installer: if you turned on "Enable the zikaron command" in the old version, turn it off first, then quit, delete the unpacked folder and run the installer; the machine data is in `%LOCALAPPDATA%\ZIKARON\` either way, so nothing needs moving. From 0.2.1: install over it; existing data is used as it is, with no step by hand. With `ZIKARON_DATA` unset, this machine's data stays in the platform's default place (see Appendix B), and this version changes no format of ledgers, settings or record kits. If you set `ZIKARON_DATA`, only this version and later honour it: 0.2.1 looks in the default place and does not see the data in that folder. From 0.2.0: install over it; existing data is used as it is, with no step by hand. The first time a data folder is opened as the writer, the writing chain, earlier writing chains and nodes in its settings are rewritten as this version's set of chains, and the chains of this machine's former table of read-only networks are copied in as chains it watches (see 11.4); the table itself is left in place. After upgrading, don't open the same data with 0.2.0 again, and don't restore a machine backup made by this version with 0.2.0: 0.2.0 cannot read the chain settings this version writes. From 0.1.3 to 0.1.5: install over it; the machine folder and data folders are used as they are, with no step by hand; with "With a credential" on, the old credential file is no longer read, the desktop removing it on unlock and turning the switch off; to use it, turn it on again and add a program key. An identity with an old-law ledger opens "Upgrade to the new law" the first time, and one confirmation takes it through; a ledger not upgraded is still read, and new entries are written once it is upgraded. Record kits and grant files 0.1.x exported are still read. After upgrading, don't open the same machine folder with 0.1.x again: this version rewrites the identity registry in a new form when it opens it, which 0.1.x cannot read. A file 0.1.2 or an earlier version left in an older form is not read: it is named as not encrypted in this version's form and left as it is. That holds for the machine folder those versions wrote (key store, identity registry, settings), so coming from them this version starts from an empty machine folder; ledgers kept by 0.1.0 and 0.1.1 also hold their entries in an older form. To bring a Recorder's ledger across:

1. In 0.1.2, "Export ledger mirror" (see "Ledger mirror") to a folder outside the machine folder, then quit.
2. Move the earlier version's machine folder aside, together with its pointer file (Appendix B says where both are), so that this version finds neither. Data folders kept inside the machine folder move with it; the mirror is what comes across.
3. Start this version: it begins with an empty machine folder. Set a passcode, then import the identity with the same recovery phrase.
4. When the wizard reaches "Create the ledger", do not create a new ledger: click "Adopt existing ledger folder", choose the mirror's `author` folder and press "Adopt in place" (see "Step 4 · Create the ledger" in section 3). Every entry is checked again, and the ledger is then checked against this key's records on chain; once adopted, the step is done and the wizard goes on. A home that already has its own ledger does not take another.
5. Run the ledger check on the Ledger page and see it come back "OK".

Encrypted local files written by this version cannot be read by 0.1.2 or earlier versions.

**macOS**

- `ZIKARON-0.2.6-macos-arm64.dmg`: open it and drag `Zikaron.app` to Applications. The `zikaron` command line is inside the app bundle at `Zikaron.app/Contents/MacOS/zikaron`; to type `zikaron` in a terminal, turn on "Enable the zikaron command" in Settings › Command line and AI control (see "Command line"): it places a link in `/usr/local/bin` pointing at the command line inside the app bundle, and when needed macOS shows its own administrator password dialog. An app run straight from the dmg cannot do this and says "Move the app to the Applications folder first".
- `ZIKARON-0.2.6-macos-arm64.pkg`: an installer that puts the app in `/Applications` and the command line at `/usr/local/bin/zikaron`, so `zikaron` works in a terminal right after installing and "Enable the zikaron command" is not needed (with the pkg's command line already in that place, the switch shows "Taken by another install").
- macOS 11 or later is required.
- The app is signed with a self-signed certificate (Kaptonia) and is not notarized by Apple. Files downloaded in a browser carry macOS's quarantine flag, and macOS refuses to open them; on recent macOS, "Open Anyway" in System Settings › Privacy & Security does not always work either. Check the SHA-256 with `shasum -a 256 <file>` first, then remove the quarantine flag in Terminal:

  - With the dmg: before opening the dmg, run the command below, then open the dmg and drag `Zikaron.app` to Applications:

    ```
    xattr -d com.apple.quarantine ~/Downloads/ZIKARON-0.2.6-macos-arm64.dmg
    ```

    If you have already dragged the app in, run this instead:

    ```
    xattr -dr com.apple.quarantine /Applications/Zikaron.app
    ```

  - With the pkg: run the command below, then double-click the pkg to install:

    ```
    xattr -d com.apple.quarantine ~/Downloads/ZIKARON-0.2.6-macos-arm64.pkg
    ```

  Change the paths to wherever you downloaded the files.

**Linux**

- `zikaron-desk_0.2.6_amd64.deb`: for Debian, Ubuntu and their derivatives. Install it with `sudo apt install ./zikaron-desk_0.2.6_amd64.deb`; the window program is `zikaron-desk` (also in the applications menu) and the command line is `zikaron`, both in `/usr/bin`, so `zikaron` works in a terminal right after installing ("Enable the zikaron command" in Settings › Command line and AI control shows "Provided by the installed package").
- `ZIKARON-0.2.6-x86_64.AppImage`: no installation; make it executable with `chmod +x` and run it. Running it opens the window program; the `zikaron` command line inside is not exposed, and "Enable the zikaron command" is not available in an AppImage ("Not supported for this install"), so install the `.deb` for the command line. It uses FUSE; on a system without FUSE, run it with `--appimage-extract-and-run`.
- Both need glibc 2.31 or later (Ubuntu 20.04, Debian 11 and later). The packages are not signed; check the SHA-256 with `sha256sum <file>` first.
- `zikaron-0.2.6-linux-x86_64-musl.tar.gz`, `zikaron-0.2.6-linux-aarch64-musl.tar.gz`: for servers, the command line `zikaron` alone, statically linked, needing no system library and with no window; check them with `sha256sum -c SHA256SUMS-server-linux.txt`, then unpack and run. How to build the vault and give the passcode on a machine with no window is under "A machine with no window".
- For other architectures or distributions, build from source as described under "Build from source" in the repository's README. In an app built from source, "Enable the zikaron command" places a link named `zikaron` in `~/.local/bin`, which must be on your `PATH`. On x86_64 Linux, `packaging/linux/build.sh` makes a `.deb` and an AppImage; on aarch64 it makes only the `.deb`, and the AppImage step stops with an error because no AppImage runtime is pinned for that architecture.
- File dialogs go through the desktop portal, so install `xdg-desktop-portal` and a backend such as `xdg-desktop-portal-gtk`. Without a portal, clicking to choose a file says "The system file dialog can't open on this machine."; drag the file into the window instead.
- In a Wayland session (KDE, sway, Hyprland, niri and others, niri with xwayland-satellite included) the window runs on Wayland and takes the files and folders dragged onto it itself; on GNOME with XWayland the window runs on X11 and paste and drag and drop work as usual; an X11 session works as usual. Only on GNOME with XWayland turned off does paste work while drops do not reach the window; use the file dialog there.
- The file dialog picks one kind at a time, so a drop zone that takes either a file or a folder (such as New record) first asks which to choose.

**Windows**

- `ZIKARON-0.2.6-windows-x86_64.zip`: for Windows 10 and 11 on x86_64. Nothing to install: unpack it into any folder and double-click `zikaron-desk.exe`; the command line is `zikaron.exe` in the same folder. The programs carry their own runtime; nothing else is needed.
- `ZIKARON-0.2.6-windows-x86_64.msi`: an installer for the same two programs. Double-click it and install for all users of this machine (into `Program Files\Zikaron`, with administrator rights) or for yourself only (into your own programs folder); the Start menu then has "Zikaron". The installer wizard follows the Windows display language: Simplified Chinese where it is Chinese, English elsewhere. After accepting the licence, click "Next", or "Advanced" to choose who it is for and where it goes first; both lead to the "Additional Tasks" page, where "Install" starts. Its two checkboxes are checked by default and either can be cleared: "Add to PATH, so the command line runs by name in a new terminal" lets terminals opened afterwards run `zikaron` by name, and "Create a desktop shortcut" puts a "Zikaron" shortcut on the desktop (the shared desktop when installed for all users). A silent install (`msiexec /i <installer> /qn`) installs both; add `ADD_TO_PATH=0` or `DESKTOP_SHORTCUT=0` to leave one out. The installer is not signed: double-clicked, it first brings "Windows protected your PC"; click "More info", then "Run anyway". Installing for all users, the system asks once more and shows the publisher as unknown. On Windows 11 with Smart App Control on it cannot be installed; use the zip or turn that off first. To upgrade, install the new version; it replaces the old one and keeps both choices as they were. With the window open, the installer asks you to close it first. It does not install a lower version over a higher one. Uninstall it in Settings › Apps; that removes the programs, the Start menu entry, the desktop shortcut and the `PATH` entry, and leaves the machine data in `%LOCALAPPDATA%\ZIKARON\`.
- `zikaron.exe` is a command line and runs in a terminal: in its folder, hold Shift, right-click an empty spot and choose "Open in Terminal" ("Open PowerShell window here" on Windows 10), then type `.\zikaron.exe` with a verb and its flags. Double-clicked in Explorer, it opens a window, prints its usage and closes at once, which looks like a crash but is not one.
- Check the SHA-256 first in PowerShell with `Get-FileHash <file> -Algorithm SHA256`.
- The programs are not signed. On first start Windows says "Windows protected your PC"; click "More info", then "Run anyway". On Windows 11 with Smart App Control on, unsigned programs are blocked outright: there is no "Run anyway" and no way to allow this one program; to use it, first turn Smart App Control off in Windows Security › App & browser control › Smart App Control settings.
- To upgrade, replace the folder with the new version's. Machine data is not in the unpacked folder but in `%LOCALAPPDATA%\ZIKARON\` (see Appendix B); deleting the unpacked folder does not delete it.
- The zip adds no Start menu entry or desktop shortcut. To type `zikaron` in any terminal, turn on "Enable the zikaron command" in Settings › Command line and AI control, which adds the command line's folder to this user's `PATH` (no administrator rights needed); terminals opened after that find `zikaron`. If you move the unpacked folder elsewhere, the switch shows off; turn it on again to add the new place. Replacing the folder in place, as when upgrading, needs nothing.
- On Windows, the file dialog picks one kind at a time, so a drop zone that takes either a file or a folder (such as New record) first asks which to choose.

The window program takes no arguments: started with any, it opens no window and only says why. To work with a file, open the window and drop the file on it; for the command line, use `zikaron`. If the window cannot open (usually the graphics driver does not support the graphics interface it needs, Metal on macOS and OpenGL on Windows and Linux, or it runs in a virtual machine or remote desktop without 3D acceleration), it says why as well; on Windows, started by double-clicking in Explorer, it says so in a system dialog.

Building from source on macOS and Windows is also described in the repository's README.

---

## 3 · Getting set up

### Getting started

The wizard opens by itself when the app starts and something is missing: no passcode yet, no signing key, or you are a Recorder whose ledger has not been created. It opens at the first unfinished step.

The six steps are listed down the left; the current step fills the right. A finished step has a check mark, a step you may leave for later has a dashed mark, and you can click back to finished steps and to steps before the current one. Whether a step is done depends on the actual state, not on having pressed "Next".

| # | Step | Required? |
|---|---|---|
| 1 | Set a passcode | Required |
| 2 | Create an identity | Required |
| 3 | Network | Required |
| 4 | Create the ledger | Can be done "Later" |
| 5 | Add gas | May choose "Later" |
| 6 | Whole-machine backup | May choose "Do it later" |

Without a passcode, the wizard stays on step 1. With a passcode but no identity, it stays on step 2.

**Bottom buttons**

- On the left: "Back", and "Later" on steps that may be skipped. On the last step this key reads "Do it later" and closes the wizard with the same message as "Finish".
- "Back" goes to the page before: from the check of the copied words to the same twelve words (the check boxes emptied), and from a step's first page to the step before.
- At the bottom left of the sidebar, just above "Exit setup", "中文" | "English" switches the interface language from the first step on. The choice is kept on this machine and used on the passcode gate too (the gate does not switch it).
- On the right: the step's own action key until the step is done (step 1 has none; filling the boxes submits), then a blue "Next". The last step has "Finish", which shows "First run complete; remaining items are in Settings › About".

**Leaving the wizard.** "Exit setup" at the bottom left of the sidebar (the language switch just above it), or Esc, returns you to where you were before the wizard opened. It is there once this machine has a passcode and an identity: on the first start it appears as soon as both are set, and the same after a restart; before that there is nowhere to go back to. Leaving at "Create the ledger" keeps the identity and creates no ledger. Finished steps stay finished. At the next start the wizard opens again only if the passcode or identity is still missing, or a Recorder's ledger has not been created; for the other unfinished steps, use "Run wizard again" in Settings › About.

- If fresh recovery words have not been checked yet, it asks "Exit setup?" first: "Exit" discards the words and leaves; "Keep checking" or Esc stays in the wizard.
- While the passcode or the identity is still missing (on a true first run, both are), there is no way out and Esc does not leave.

**Other ways to open it**

| From | Opens at |
|---|---|
| "Run wizard again" in Settings › About | The first unfinished step; step 1 if all are done. Disabled while the current role has no identity |
| "Set passcode" in Settings › Identity key | Step 1 |
| "Create key" on the "Sublicense" page (when there is no signing key yet) | Step 2 |
| "Create the ledger" on the "Sublicense" page (when there is no ledger yet) | Step 4 |

Whenever there is no passcode yet, it opens at step 1.

#### Step 1 · Set a passcode

1. Type 8 letters or digits into the eight boxes. Case matters, and the characters show as dots.
2. When the row is full it asks you to "Enter it again". If both entries match, the passcode is set; if not, the row shakes and you start over.

- A passcode that is too simple is refused on the spot: eight identical characters, or digits that run in sequence or read as a date. The message is "Too simple. Choose another."
- Under the boxes: "8 letters or digits, case-sensitive." A forgotten passcode is recovered with the recovery phrase or a key file exported from the primary identity (see 5.3).

The passcode comes before the identity because keys are stored in a key store that the passcode opens. The app never reads or writes the system keychain; keys live only in its own key store.

#### Step 2 · Create an identity

You may first type a name in "Label" (optional, just for you to recognise it). Then click one of the card's three rows: "Generate recovery words", "Import an existing key" or "Restore from backup".

**Generate recovery words (a new identity)**

1. Press "Generate recovery words".
2. Make sure no one can see your screen, then click the cover ("Make sure no one can see your screen, then click to show"). The 12 words appear in three rows of four. While they show, "Hide recovery phrase" below covers them again.
3. Write them down in order on paper and press "I have written them down". It only works after the words have been shown, and it covers them again.
4. Fill in the three words it asks for ("Word N") and press "Confirm and create". If they match, the identity is created.

**Import an existing key**: press "Import an existing key". See "Import key" under "Identity and keys". Imported here, it is the machine's first identity and becomes primary; a private key then exports its key file on the same form (the key file password twice and where to save it), and a forgotten passcode is recovered with that file.

An imported key may have written a ledger elsewhere, so it cannot write at first: once a network is chosen in step 3, the app checks this key's records on chain against the ledger here. If the chain holds no record of this key (a new key, say) or every record is in the ledger, writing opens; if the chain holds records the ledger lacks, see "Fetching the ledger" under "Storage".

**Restore from a backup**: press "Restore from backup", choose a whole-machine backup file, enter the "Backup password" and press "Recover". Identities, keys, ledgers and settings all come back, re-encrypted under the passcode you just set, and the wizard closes.

The first identity created on a machine is its primary identity.

#### Step 3 · Network

The list has two rows:

- "Ethereum mainnet/OP Mainnet/Base", on public nodes; selected by default until the current identity or this machine has chosen a network.
- "Custom": "Next" opens the custom page, where the chain's cells are filled in.

Under the list, a row of its own, the "Test mode" switch: on, it chooses the three testnets Sepolia, OP Sepolia and Base Sepolia and greys the list; off, it goes back to Ethereum mainnet. Each turn of the switch is saved at once. A home that watches other chains cannot turn it on until they are removed in Settings › Network.

With "Ethereum mainnet/OP Mainnet/Base", pressing "Next" makes the choice. What you choose here is the network of the identity made in step 2, and both its roles (recorder and user) use it: the current role's data folder gets three chains at once, Ethereum mainnet as its writing chain with OP Mainnet and Base watched, each with its chain id, registry contract, start block and public nodes; the other role's data folder gets the same the first time it opens. The machine also remembers this choice: the wizard and "New identity" select it first next time.

**The custom page** is the same set of cells as "Add network" (see 11.4): at the top, "OP Mainnet" and "Base" (every cell filled in) or "Fill in". "Next" checks the three required contracts one by one on that chain: with all three passing, the chain becomes this data folder's writing chain, the network is recorded as "Custom", the identity keeps the chain, and the wizard moves on; with one not passing, its row turns red, one sentence at the top says which one and how, and the wizard stays. A data folder whose ledger is already created does not change its chain here; see moving the chain in 11.4.

When the current data folder has no writing chain yet and the identity or this machine once chose OP Mainnet or Arbitrum One (for example, restored from such a backup), this step shows "Ethereum mainnet/OP Mainnet/Base", and "Next" chooses it.

Anchoring on mainnet costs real ETH in gas.

#### Step 4 · Create the ledger

An identity imported in step 2 creates its ledger once it has been checked against the chain after step 3 (see step 2).

1. Describe what the ledger is for in "Ledger description (optional)".
2. Press "Create the ledger". A confirmation card shows "Ledger description" and "Cost" ("Free (local only)"). The ledger's location is under "Details".
3. Press "Create the ledger" on the card to write it.

**Adopting an existing ledger folder.** With a ledger already at hand (a ledger folder, or a mirror "Export ledger mirror" wrote), there is no need to create one: "Adopt existing ledger folder", beside "Create the ledger" (there while this data folder has no ledger), opens a card of the same name. The card says to choose a ledger folder, or the folder an earlier version's "Export ledger mirror" wrote: its entries are checked one by one and sealed into this data folder, and the folder itself is not changed.

1. Choose that folder under "Ledger folder".
2. Press "Adopt in place" (it can be pressed once a folder is chosen). "Cancel" or Esc closes the card and adopts nothing.

This is the same adoption as "Adopt existing ledger folder", then "Adopt in place" under "Advanced options" in Settings › Local data, with the same rules and the same words when it is refused (see "Data folder" under "Storage"). Once adopted, this data folder has its root entry and the step is done just as after creating the ledger: the right-hand key becomes "Next", and adding gas comes next. The adopted ledger is then checked against this key's records on chain, and writing opens once it matches (see "Fetching the ledger").

#### Step 5 · Add gas

The page shows the "Key address", the "Gas balance" and a payment QR code ("Scan with a wallet to pay").

1. Send a little ETH to this address from your wallet. You can select and copy the address.
2. Press "I have sent it". The wizard sends no transaction; it reads the balance on chain once. Above zero, the step is done and the wizard moves on. Still zero, it says "The chain does not show the transfer yet; press “I have sent it” again in a moment."

Reading the balance needs nodes.

#### Step 6 · Whole-machine backup

The card's "Contents" row lists what the backup holds (identities, ledger entries, records, settings). One backup file restores everything; with only the recovery words, only data readable on chain comes back. "Do it later" skips the step.

Press "Export backup" and fill it in as described under "Whole-machine backup" in "Storage". Once the export succeeds, the step is done.

#### Upgrading to the new law

When a ledger is old law (written by 0.1.x), the "Upgrade to the new law" card opens when the app starts (once each start); it also opens from "This ledger is waiting to move to the new law" on the Ledger page, with "Continue". It has four steps, "Old entries on chain", "Old ledger closed on chain", "New-law first entry on chain" and "Writing under the new law", each with where it stands.

1. The card lists every transaction this upgrade sends and their estimated cost ("N transactions, about … ETH"; a bare number when the writing chain or an earlier one is a chain you added). Press "Upgrade" once; from then on it goes through by itself: old entries not on chain go on chain, "Moved to the new law" is written and put on chain, and once the chain's time has passed its block, the new law's "Create the ledger" is written and put on chain.
2. While it waits for a block the step reads "Waiting for a block" or "Waiting for the chain"; one written and not sent yet reads "Not sent yet", and "Upgrade" sends it on. Closing the app or losing the network midway, it goes on from there the next time, signing and sending nothing twice.
3. A step refused (too little balance, a node not answering and so on) stops it, with the reason under "Stopped here"; once that is fixed, press "Upgrade" again.

- A key that handed the ledger off under the old law cannot upgrade it; the card says the way out.
- The upgrade does not change the data folder's form. Entries of the old segment can still be the subject of a record, a revocation, a deletion and a note.

---

## 4 · The window and common controls

#### 4.1 Window layout

The sidebar is on the left and the page is on the right. Across the top of the page is the toolbar: back and forward arrows and the page title on the left, the page's own buttons and filters on the right. When an imported identity's chain holds records its ledger lacks, the toolbar of Home, of each sidebar page's own page and of the Settings home also shows an amber "read-only".

**The sidebar, top to bottom**

1. **Identity chip**: shows the current identity's name (its address written short if it has none) and its kind ("No identity yet" when there is none). Click it to open the identity menu:
   - The title "Switch identity" sits on top; under it each identity takes two lines: its name, then its kind, with "Primary" after the primary one and "In use" after the current one, which sits in a blue frame. Click another identity to switch to it and land on Home.
   - After the identities: "New identity", "Import key" and "Identity key" (the Identity key page in Settings).
2. **Role switch**: the segmented control "Recorder" | "User". Switching replaces the whole sidebar with that role's pages, lands on Home and shows "Switched to …".
3. **Pages**:

   | Recorder | User |
   |---|---|
   | Home | Home |
   | **Entry**: Records, Grant | **Grant**: My grants |
   | **Look up**: Verify, Ledger, Alerts | **Look up**: Verify, Alerts |

   - The number next to "Alerts" counts the amber and red rows on the Alerts page.
   - Clicking the page you are already on takes it back to its list. Each page remembers where you left it.
4. **Bottom**:
   - "Settings".
   - "Lock", present only when a passcode is set.
   - The status line. The small icon at its right end is "Sync".

**The status line** shows the most pressing of these:

| Shows | Meaning |
|---|---|
| "In progress: …" | Background work you started is running, named by the action you pressed; with several at once it reads "In progress: … and others (N)". Click it to return to the page where it started |
| "Syncing…" | A sync is running |
| "Sync failed" | The last sync could not read the chain; any other read that fails says so in its own place and leaves this line as it is; the full message is under "Details" on the Alerts page |
| "Last synced HH:MM" | When the chain was last read successfully, in the time zone of the settings |
| "Not synced yet" | The chain has not been read |

**Sync.** Click the sync icon at the right end of the status line to read the chain in the background for the current role:

- Both roles read the signing key's balance once.
- A Recorder whose ledger exists also runs a ledger check.
- A User also re-verifies the grants in My grants.

When everything has come back, one summary toast appears. With no nodes set it says "No nodes configured · add them in Settings › Network"; when one of these reads is already running, it says "… is already running; request skipped", naming the action that is running.

**How the chain is read.**
- Only anchors sent by this ledger's own addresses (the keys that wrote in it) are asked for, not anyone else's; every one that comes back is still checked on this machine item by item. A range with no such address is not asked about.
- Each node is asked for the whole range in one question. When a node declines (a public node that takes 30,000 blocks a question says so), the same question is asked once more after a short pause; still declined, that node does not read those logs: it takes the logs a node that answered read and is asked for the facts they point to, and the declining node is named with its own words. When no node answered the whole range, each node that declined reads it in pieces on its own: refused, the question is halved and asked again; answered, the reading goes on at the width that answered; a later piece refused is halved again and the new width goes on. No number in a refusal's words is read. The first node to read the whole range stops the others reading logs, and each is asked for the facts on the logs it read. Each node asks at most "Most requests per node" in Settings › Network per reading (256 by default): when the width it would need takes more questions than that, when it has asked that many, or when it cannot read on, that node gives way, never undoing what another node read; only when every node gives way does the reading fail, and the trouble panel and the command line say that no node read the range within the limit on questions and that the limit can be raised or a node added that reads the whole range. This machine keeps the width each node last answered, and the next reading starts from it. A node limiting its rate is waited for by the patience table; still limited, it is left alone for a few seconds (longer while it stays limited, at most half a minute), it gives way in that reading, and its share of what other nodes can give goes to them at once; a rate limit, a broken connection and a time-out never cut a range. A node that times out goes on the same rest table as one limiting its rate, is left alone a few seconds and is not asked again in that action. When a node says it lacks a method, the other nodes answer that reading, and the method goes on the same table: it is asked of that node again after a few seconds; its other methods are asked as before. Asking several at once, once one has answered the rest are waited on twice its time, three seconds at least; one not in by then is counted as not answered and the reading is single-source. A read one answer stands for, such as the anchors' proofs for an export, takes the first that builds. Single-source says only that a fact asked of the nodes (a head, contract code, a receipt, a transaction, a block, a balance, a call) had one place answering: logs one place read stand and are not counted. A rate limit never counts as a node lacking a method, nor does a node answering a wide log range with the code `-32601` alone, words not saying the method is missing, or in words naming the range (for example that ranges over 10,000 blocks are not supported).
- For an anchor several nodes confirmed alike, this machine keeps its block time and verdict and does not ask about it one by one again. The registry's logs read before over the same nodes are kept too, up to about 12.8 minutes of blocks below the head that read reached (turned into blocks by the chain's block time: 64 on mainnet and Sepolia, 384 on OP Mainnet and OP Sepolia, 3,072 on Arbitrum One, a chain outside the table taken at 12 seconds a block): the next sync, or the command line's next run on its credential road, asks the nodes only for the blocks after that, so whether the chain has new anchors is still asked every time, and a different node list reads the whole range again. If the block changed (a different block hash), or the log a node returns differs from what was kept, it is asked about again. A reading from one node is kept marked as one node's: only a later reading from one node (a verify, a network with one node) takes it whole, never one several nodes must agree on; where its block time, the sender's code and the transaction proved themselves, a reading of several nodes asks each node only its receipt. An unproven verdict is not kept. When a node of the list didn't answer (it declined, gave way, broke, timed out or was still rate limited after waiting), what the nodes that answered read alike is kept; with one left, the facts it gave are kept marked single-source, and a later reading of one node that takes them is single-source too; kept logs are not counted as single-source. To ask about everything again, use "Check everything again" under "Advanced options" in Settings › Local data.
- The notice input a grant carrying the revocation member is read by (the revocation notices and the succession book's accessions) is asked only for the grants this read judges: the revocation contract by grant id, the succession book first by each grant's signing key, giving its root, then by that root, giving the key's lineage; how much is asked follows the grants judged, never how many records the contracts hold. It is kept the same way: what several nodes read byte for byte alike, up to the same 12.8 minutes or so of blocks below the head, with what each log was judged to be; the next read asks only for the blocks after it and judges only the logs there, and between a revocation's read before sending and its read back only the new blocks are read. Who is in office and whether a grant is withdrawn are judged from the records every time. Each node's receipts, the notices' transactions and the code around each notice are asked in batches (at most 20 questions each); a node that takes no batch is asked one question at a time. The check page keeps the notice input too (the chain's public record); it still keeps no issuer's anchor logs. The command line's reads with no credential and no key (`scan --basis --endpoint`, `check-grant`, `chain-check`, `grant-package --package`, `kit-export --to` on a plain ledger folder, and an AI app's tools that run them) keep this in `cli-read/` in this machine's folder: in the clear, readable and writable by you alone, holding only what the chain says to anyone, each node named by a digest of its address; `anchor` and `revoke` with `--key` keep theirs in `cli-sent/`, encrypted under a key derived from that key. "Check everything again" clears these too.
- When these records cannot be written (the disk full, the folder read-only) the reading still finishes; the desktop says `READS_UNKEPT` once in the trouble panel, and a command line answer carries `unkept`, the parts not written and why; the next read starts over.

**Keyboard shortcuts** (⌘ in the table is the Command key on macOS and the Ctrl key on Linux and other systems; ⌘L, for example, is Ctrl+L on Linux):

| Keys | Action |
|---|---|
| ⌘1 onward | Open the sidebar pages in order (⌘1 to ⌘6 for a Recorder, ⌘1 to ⌘4 for a User) |
| ⌘[ / ⌘] | Back / forward |
| ⌘, | Settings |
| ⌘L | Lock |

Shortcuts do nothing while the passcode gate, the wizard or a card is open.

On macOS the menu bar follows the app's language: the app's menu holds About (a small window with the icon, the name, the version and the date of this version), Settings… (⌘,, grey while the gate, the wizard or a card is open), Services, Hide, Hide Others, Show All and Quit; Edit holds Cut, Copy, Paste and Select All, which also work in the system's file panels (paste a long path into "Go to"); Window holds Minimize (⌘M), Zoom and Close (⌘W), which closes the window as its close button does.

#### 4.2 Lists and detail pages

List pages (Records, Pending, Ledger, Grant, My grants; Pending is the second half of the "All" | "Pending" switch in the Records toolbar) have a search field at the top. On Records, Ledger, Grant and My grants, two more fields sit beside it, "Start date" and "End date": each opens a month calendar; pick a day to fill it in, with "Today" and "Clear" at the foot. With dates set (either one may be left empty), the list keeps only the rows whose anchor block time falls between the two days (both included), and rows not yet on chain are left out; days are counted in the time zone of Settings › Language and time. On a narrow window the two date fields move to a row under the search field.

Wherever you choose one item from a list ("Recent addresses" in a new grant, the address books, an annotation's target entry), a floating card opens with a search field; lists whose rows carry a time (the target entry) have the two date fields too. "Choose a record" in a new grant and "Choose entries" for a record kit open a sheet instead, with the search field and the two date fields as well. Click a row to open its detail page; use the toolbar's back arrow or ⌘[ (Ctrl+[ on Linux and other systems) to return. As you scroll down a detail page, its title moves up into the toolbar.

On a narrow window, pages with a side column (Export record kit) move the side column below the form.

#### 4.3 Bars at the top of the page

In these cases a bar appears at the top of the page, one at a time:

| Bar | When |
|---|---|
| "Ledger chain broken; read-only" | The ledger check found a broken chain. "Go to Restore" opens Settings › Local data, where you can restore from a whole-machine backup or reconcile under "Advanced options" |
| "Ledger handed over to a new key; read-only" | This ledger has been handed over |
| "The ledger has not been checked against the chain", or "N records on chain are not on this machine" | An imported identity whose ledger is not fetched yet (see "Fetching the ledger" under Storage); "Look up" goes to Settings › Local data, where the red frame fetches it |
| "Handed over to another place; read-only until taken back" | This ledger was handed to another place with `hand-over` (see "Handing a ledger over"); nothing is written here until it comes back and `take-over` takes it in |
| "Read-only: …" or "Read-only: No lock" | Another Zikaron window holds this data folder, so this window can only read; once that one is closed, come back to this window, click in it or write something, and it can write |
| "Another machine is writing to this data; read-only here" | The data folder is on a synced or removable drive and another machine is writing it. "Write from this machine" on the bar moves writing to this machine, and the other machine becomes read-only; this machine first checks the ledger against the chain, and writes once it matches |
| "Writer mark unreadable by this version; read-only here" | This data's writer mark was written by a newer version or is damaged; nothing is changed. Once nothing else writes this data, "Write from this machine" takes it over; the ledger is first checked against the chain, and writing opens once it matches |
| "Old data · date · view only" | You are viewing data that was set aside; "Return" goes back to the current data |

#### 4.4 Buttons and confirmation cards

**Button colours show their role**

- **Blue**: the main action on the screen. At most one per screen.
- **White**: every other action.
- **White with red text**: opens a confirmation card or the next step. It does not write anything itself.
- **Solid red**: writes to the ledger or sends to the chain the moment it is pressed. It appears only on the card that does the writing.
- **Frameless** (such as "Later" and "Exit setup"): a minor way out; it writes nothing.

**How writing works.** Every action that writes to the ledger or the chain writes only when you press the solid red key on its card; "Cancel" or Esc writes nothing. The card says what will be written and at what cost, with machine values under "Details". Cards such as "Add note to entry" are filled in and written on the same card; two-step cards such as "New record" and "Key handover" take a white key with red words first, and the solid red key comes on the second step after you check it; putting on chain, deleting a record and the like first show a confirmation card to check.

**Cards in general**

- Only one card is open at a time, and clicking outside it does nothing.
- Machine values (entry IDs, transaction hashes, raw verdicts and so on) sit in the "Details" fold. Options you rarely need sit in "Advanced options".

**Long actions** show progress inside the button and a check mark when done. On failure the button turns red and shakes.

**When a field is not right**, its box turns red. If something was filled in, the reason is one line of small text at the right end of the line the field's name stands on (on a row with its name at the left, between the name and the box); a reason too long for the room ends in "…", and the whole sentence shows when the pointer rests on it or on the box. A field left empty that must be filled is only outlined red, with no text. What is found wrong only when you press "Add" or "Save" is shown the same way, with no toast; changing the text takes the red outline and the reason away. What concerns the whole card (the chain's time could not be read, overlapping grants, nodes not answering and so on) is said in a bar above or below the card. Neither takes room: the fields stay where they are with them or without.

#### 4.5 Toasts

Results appear as a small card at the top centre of the page. Only one shows at a time; a new one replaces the old.

- **Ordinary toasts** stay for about 3 seconds.
- **Error toasts** say what happened on the first line and what to do next on the second, and stay for 6 seconds. They have "Close", and "Show details" when there is raw text; once details are open the toast stays until you press "Close" or "Hide details" (after hiding them it stays another 6 seconds).
- **Alert toasts** start with "Alert:", have "Close", and stay for 6 seconds.
- If a task finishes after you have left its page, its toast has "Look up", which takes you back there.

**What raises a toast**

- An action you pressed raises one toast when it finishes, whether it succeeded or failed.
- Reads the app does by itself toast only on failure. Network failures raise no toast at all; when a sync could not read, the status line shows "Sync failed".
- Errors on a card are written on the card, with the raw message under "Error details", and are not toasted as well.

#### 4.6 Dropping and choosing files

**Drop zones.** You can drop a file in, or click the zone to open the system file dialog. Cancelling the dialog changes nothing.

- A drop zone takes one item at a time. Dropping several files shows "Drop one item at a time. Put multiple files in a folder first." and takes none.
- Exceptions: the attachments zone of a record kit takes several files; the "Add grant" card takes only the first of several dropped files. The "New record" card has no drop zone: while it is open, files dropped onto it are taken, several at once making a batch.
- Where a page has several drop zones, what you drop goes to the one you let go over; let go outside them all, it goes to the topmost.

**Dropping onto the window.** On pages without their own drop zone, drop a single file anywhere on the window:

- As a Recorder, it opens "New record".
- As a User, it goes to "Verify record" and checks it straight away.

**Choosing a path.** Where a folder or file is needed, one line shows the chosen path or file name ("None selected" if nothing is chosen yet), with "Choose a file", "Choose folder" or "Choose a file or folder" (by what that place takes) beside that line or at the foot of the dialog (as on "New record" and "Restore from backup"). On macOS "Choose a file or folder" opens one dialog that takes either; on Windows and Linux it first shows an "A file or a folder" card, and "Choose a file" or "Choose folder" there opens the dialog. Output locations are chosen with "Choose folder" too: record kits, grant files, credentials and snapshots default to the `kits` folder in the data folder; backups and mirrors default to the location used last time, else the Documents folder; key files have no default and need a folder chosen first.

---

## 5 · Passcode, lock and recovery

#### 5.1 The passcode gate

On a machine with a passcode, Zikaron opens with the passcode gate: "Enter passcode" and eight boxes.

- The eighth character submits the passcode, and the card shows "Verifying…".
- A wrong passcode shakes the row and shows "Wrong passcode. N tries left".
- After 5 wrong tries the card becomes "Locked", and only recovery remains.

The count of wrong tries is kept on disk and survives restarting the app. This limit stops someone sitting at the machine from guessing. Against someone who copies the key store file away, the protection is the passcode itself and the encryption work every try has to repeat.

Three other cases:

- If the key store's encryption settings are below this machine's standard (for example, someone lowered them), the gate says "Encryption settings are below this machine's standard." and "Enter your passcode to re-encrypt at this machine's standard." That try is not counted as wrong; the correct passcode re-encrypts the store at this machine's standard.
- If the key store file turns out to be damaged when unlocking or setting a passcode, the app says "The key store file is damaged." and does not touch the file.
- If the key store file cannot be read at start, the passcode side shows "The key store cannot be read" with the reason and the file's path; the first-run wizard does not open and no new key store is made (the keys are still in that file). "Move this machine's data aside and start over" below it sets the whole machine folder aside and opens the first-run wizard, to restore from a whole-machine backup or the recovery words.

#### 5.2 Locking and auto-lock

"Lock" in the sidebar, or ⌘L (Ctrl+L on Linux and other systems), locks at once:

- The master key is wiped from memory, the data folder is closed and everything shown from it is cleared, including recovery words shown on screen.
- No new background work starts: ledger checks, grant re-verification, revocation watch, sending the pending queue and waiting for receipts. A send, receipt wait or write already under way finishes first, then the master key is wiped.
- While locked, actions that need a key are refused: "The key store is locked." and "Unlock with your passcode, then try again."

After you unlock, the data folder reopens and the app catches up once: any ledger check or grant re-verification that is due runs, and the pending queue goes back to waiting for its receipts.

**Auto-lock** is in Settings › Identity key and is on out of the box. After the "Idle time" passes (1, 5, 15, 30 or 60 minutes; 15 by default) with no activity, the app locks itself. Any key press or mouse movement restarts the clock. With auto-lock off, the app locks only when you press "Lock" or quit. Transactions already sent are not affected by locking.

#### 5.3 Forgotten passcode

On the passcode gate, press "Forgot passcode" to reach "Recover". Only the **primary identity's** credentials can reset the passcode:

- **The primary is a recovery-phrase identity**: the card reads "Enter the primary identity's recovery words to reset the passcode." Fill in the 12 words.
  - You can paste the whole phrase into any box; it spreads out from that box onward.
  - Every box shows dots, and a word not on the word list is marked red.
  - Below the boxes, the fold "Recover with a key file" takes a key file exported from either role of the primary identity ("Export key file" in Settings › Identity key), with its "Password", instead of the words.
- **The primary is an imported local-key identity**: the card reads "Use the primary identity's key file to reset the passcode." Press "Choose a file" to pick the key file exported from the primary identity, and enter the "File password". A wrong password gives "Incorrect password."; a file that is not a key file, or whose encryption parameters are out of bounds, is refused before any decryption work starts ("The keystore file format is not recognised.", "The keystore file has invalid encryption parameters.").

Then set a new passcode, entering it twice ("Set a passcode", then "Enter it again"). On success the wrong-try count is cleared, the old passcode no longer works, and the toast reads "Recovered, passcode reset".

- A secondary identity's words or key file are refused: "This belongs to a secondary identity." and "Only the primary identity recovers the passcode; use the primary's, or restore from a backup."
- Without a primary identity (no identity on this machine yet) there is nothing to recover with; a machine locked out like this offers to reset the empty key store instead.
- "Cancel" returns to the passcode card. Once the gate is "Locked" there is no "Cancel": only recovery remains.

#### 5.4 Restoring from a backup at the gate

On an Android phone, originals kept in the app earlier can no longer be opened after such a restore; see chapter 13.

At the bottom of the recovery card is "Restore from backup":

1. Choose a whole-machine backup file, enter the "Backup password" and press "Recover".
2. "Replace this machine with the backup?" shows the backup's name and contents. Press "Replace".
3. "Set a new passcode", entering it twice.

The machine's identities, keys and data are replaced by the backup's, re-encrypted under the new passcode, and the wrong-try count is cleared. The toast reads "Restored from backup" followed by what the backup held. Common refusals:

| Message | When |
|---|---|
| "Wrong backup password." | The backup password is wrong (not counted as a wrong passcode try) |
| "Not a Zikaron backup." | The file is not a backup |
| "The backup comes from a newer version." | Update the app first |
| "The backup contents are malformed." | The backup file is damaged |

#### 5.5 Resetting an empty key store

If a passcode was set but no identity was ever created, and then 5 wrong tries lock the gate, there is nothing in the store to recover. The card says so and offers only "Reset key store":

- It deletes the empty key store and returns to wizard step 1, with the toast "Key store reset; you can set it up again".
- Setting a new passcode then creates a new master key. Any local data sealed under the old key, which can no longer be opened, is moved unchanged into a `set-aside` folder in the machine folder (numbered if that name is taken). Nothing is deleted.
- While the store still holds any identity, this button does not appear.

---

## 6 · Recorder: a full walkthrough

**Recorder seat** (choose "Recorder" at the top of the sidebar):

1. **First run.** Go through the wizard in section 3: set a passcode, create an identity, choose "Ethereum mainnet/OP Mainnet/Base", create the ledger, send a little ETH to the Recorder address and export a whole-machine backup.
2. **Record a work.** Drop the file onto the drop zone on Home, fill in "Record name" and press "Add to ledger".
3. **Put it on chain.** Click the "Pending" card on Home (or press "Put all on chain" under the "Pending" segment of Records), then press "Confirm and send" on the "Put on chain" card.
4. **Grant it.** Open "Grant" and press "New grant":
   1. Fill in the grantee's address.
   2. Press "Choose a record" and pick a record that is on chain.
   3. Drop in the terms file and choose a validity period.
   4. Press "Add to ledger", then again on the confirmation card.
   5. Put it on chain as in step 3.
5. **Hand it over.** On the grant's detail page, press "Copy grant code" or "Export grant package" and send it to the grantee. The grant package carries your ledger, so they can run the full check.
6. **Day to day.** Watch the Alerts page. To take a grant back, press "Revoke grant" on its detail page.

---

## 7 · Recorder pages

#### Home (Recorder)

When the chain holds records of this ledger that this machine lacks, a red card "Ledger needs fetching" comes first: "N records on chain are not on this machine. Until fetched, nothing can be written, anchored or exported." Its "Fetch ledger" opens Settings › Local data.

**Top left: the drop zone** "Drop files to record them". Drop one item or click to choose one, and "New record" opens.

**Top right: the "Pending" card** shows how many entries are queued. It has three states:

- "Click the card to put them on chain": click it to open the "Put on chain" card straight away.
- "Waiting to go on chain": the transaction has been sent and is waiting for confirmation.
- "All on chain".

**Three tiles in the middle.** The whole tile is clickable:

| Tile | Shows | Click to open |
|---|---|---|
| "Ledger status" | The last ledger check's result, "OK" or "Problems", or "Not fully read" when a node did not answer, with the total entry count below | Ledger |
| "Records" | How many records are not deleted, with the newest record's name below | Records |
| "Expiring within 30 days" | How many unrevoked grants end within 30 days, by chain time, with the soonest below ("#N · date") | Grant |

- A tile without a reading shows "--" with the reason below: "Not read yet" before anything has been read (for "Ledger status", also before the first ledger check).
- "Expiring within 30 days" shows "No chain time" when no chain time is known yet.
- Clicking "Ledger status" goes to the Ledger page and opens the "Ledger check" fold in its ledger status card.

**"Recent"**: the last five ledger entries, with number, type, summary and on-chain state. Click a row to open it. With no entries it shows "No entries yet".

### Persona

Under "Home" on the Recorder's rail, three tabs: "Overview", "Identity links", "Home chain". Every cell comes from the face table (`zikaron.face/1`) and each chain's succession book as last read; "Read again" at the right of the toolbar reads both. The table reads to a second before the earliest chain head, so an entry just put on chain shows once the next block is out and the page is read again. The User's rail has no such page.

#### Overview

Display name (copyable), identity name (this computer's), identity address and marker `zikaron:0x…` (each copyable), key in office and its generation, home chain, how many accounts and addresses are bound and how many are not seated, when it was read to, and the counts "Unread" and "Unproven". With "Unproven" above zero one more line says to read again with a node that answers every state. "Unread" is only a count (ordinary entries go on chain as hashes) and says no face is missing. Each chain left out has a line with why. Not read yet says so; not read says why; no empty table is shown.

#### Display name

On "Identity links". Without a home chain there is only "Open a home chain first" and "Open home"; during a key change the write keys are greyed with "Finish the key change first". "Set name" or "Change name": 1 to 32 characters; spaces and invisible characters are refused, naming the first; the name is written in its composed form (NFC); a refusal names the form, an invisible character as "space" or its code point. The one in use is marked "In use" and can be released; past spans and released names are listed only with "Show released items" on at the foot of the tab (off by default, kept in this data folder's settings). A display name is no one's alone; places kept as evidence (grant cards, check results) name the root and the address only.

#### Faces

- Accounts: "Bind account" takes the platform and the account name only (the platform's ASCII name; a non-ASCII character is named). An account row is only this side's word; the other half is the marker on the platform's page (copyable on the sheet). A released row is listed while "Show released items" is on, and "Bind again" adds a span to it; off, with no account in use, the block reads "No account in use", and addresses likewise.
- Addresses: "Bind address" takes the address, role ("Use lowercase letters, digits or hyphens" beside it), an optional note and the consent signature. Paste the consent text someone signed into the address cell and address, role and signature fill in; one signed for another identity is refused at once. An address whose key is on this computer needs no paste: it signs here past the passcode. A consent can't be withdrawn; a contract address can't give one. The signing side is in the other app's Settings › Identity key: "Sign this address into a Zikaron identity". Each sheet's key stays grey until its cells are filled, and hovering over it says "Still needed: …".
- Writing: "Write and anchor" writes the ledger, then the "Put on chain" card shows the chain and the estimated gas; press its key to send. The row shows once a block is out and the page is read again. Entries still queued show "Pending", with "Put on chain" beside them to open the card again; sent and not read in yet, "Not seated". The same item (the same display name, account, address and role, or a release of the same row) pressed again while written and on its way is refused, "This is already written; wait for it to go on chain.", and nothing is written; a row's "Release" or "Bind again" key gives way to that entry's state while it is on its way.
- Not seated: entries readers don't count, each with why (say, signed by the key a change replaced); "Sign again and anchor" signs it again under the key in office.
- A face entry, note included, is public for good; a release ends a span and erases nothing.

#### Home chain

The current home chain and when it was opened; "Open home" or "Move home" lists the chains as rows, the chosen one lit whole; only chains whose book holds the key in office under the root can be chosen, the others greyed with "Enter the book first". While the ledger's first entries are not on chain yet, the first card sends them and says what the next one sends; once it is sent the next card comes up by itself, with no need to press "Put on chain" again; cards in a row say which they are beside the title ("1/2", "2/2"). While a home entry is on its way (queued, or sent and not read in), "Open home" and "Move home" on both tabs give way to its state ("Pending" or "Not seated"), and opening the same chain again is refused: "The home entry for this chain is already written; wait for it to go on chain." The home chain and the anchoring chain are separate: "Move chain" in Settings › Network doesn't move the home chain; where they differ the anchoring chain is shown here, marked "Not the home chain". "Home history" lists each opening.

#### Enter

"Succession books": each chain's key held under this identity, and whether it is the key in office. On a chain "Not entered", press "Enter": the root key declares the key in office and that key takes it up (the root key must be on this computer, else "The root key isn't on this computer"). A book that can't be entered says why: the root stands under another root there; the key in office entered elsewhere (change the key, then enter with the new one); the book holds an earlier key (the change not taken up on that chain yet); a book holding another's key says "Taken up by another key". Once the root key is gone, a chain not entered can't be entered.

#### Move to a new root

For an identity whose root key is lost or leaked and can't enter a new book: move its faces to a brand-new root. On the Home chain tab press Move to a new root; the sheet takes the new identity's name and the new root's home chain id (the presets under it fill it in; a chain with no registry and succession book in the deployments table is refused at once), then Start. Two parts, each in its own identity:

- In the old root: make the new identity (write down the recovery phrase and check three words; no passcode) → the old root writes its move and anchors it (the confirm card says "Reroot · can't be undone") → read the old root's faces back → send fees to the new root's key (the amount estimated from the transactions the new root is about to send; if the old root's key holds too little on that chain, the new root's address is shown and the flow goes on once it holds enough).
- Switch to the new identity: the sheet stays open, and behind it is the new root's Persona page.
- In the new root: open its home (one press writes the genesis and the home and stands at the confirm card; where the genesis goes first, its card says what the next one sends, and the next comes up once it is sent; with an earlier batch still going on chain, the steps say "Written, waiting to go on chain after the earlier batch" and the key reads "Put on chain"; a write refused after the book is read is said on the sheet) → write where it came from and anchor it → read both roots' faces; once each names the other, Checked. A face entry sent is read in by the page itself every little while until it is seated; no need to press Read again.

Closed midway, Continue picks it up. A move can't be undone, and goes only to an identity made on this machine (the command line's `face-reroot --to` asks only, as the law does, that it isn't the root itself). On the new root's overview, To carry over from the old root lists the display name, accounts and addresses standing when the old root was sealed; Bind writes each again, one send card each: put the new root's marker on each platform's page, and ask each address to consent again for the new root (an address of this machine's Zikaron signs at once past the passcode). The block goes once all of them stand.

After the move the old root's Persona page shows only "Moved to root <address>"; faces are read on the new root. Only faces move: the old root's ledger, grants, revocations and key changes carry on, and a key change no longer waits on face entries or books; keep the old root's key, and hand it on to a key you keep when you're done with it. The new root's "Came from <address>" is the last line of its Home chain tab. Someone else's faces show "Moved to root" with Open the new root only when both tables name each other; a one-sided move says "Says it moved to root".

### Record on chain

"Records" in the sidebar. On the right of the toolbar is the segmented control "All" | "Pending N".

The "All" segment, top to bottom:

- The drop zone "Drop files to record them"; dropping or choosing opens "New record".
- The search field "Find by record name or content fingerprint", with "Start date" and "End date" beside it filtering by first anchor block time. To see whether a file is in this ledger, type its SHA-256 into the search field.
- The record table, with the columns "Entry", "On-chain state" and "First anchor block time", newest first. Deleted records are struck through. With no records yet it reads "No records yet. Drop a file to start."

#### New record

"New record" takes two steps: fill it in, press "Add to ledger" ("Send to chain now" when "Auto put on chain" is on) for the confirmation card, check it, and the red key of the same name there writes. The filling step, top to bottom:

- **The content**: the "File" row gives the name of the chosen file, folder or Git repository (a file also its size; a name too long is cut short, and hovering shows the whole path), "None selected" if nothing is chosen yet, with "Content fingerprint" below it (copyable). To choose or change the content, press "Choose a file or folder" at the foot of the dialog, or drop a file, folder or Git repository onto the card. The fingerprint is computed in the background: until it is ready "Add to ledger" (or "Send to chain now") says "Computing the fingerprint" beside a moving bar and cannot be pressed; with several files, the key says "Recording" after the press until they are written, and the card closes after. The content fingerprint is computed this way:

  | Kind | How |
  |---|---|
  | File | SHA-256 of the file's bytes |
  | Folder | Over every file name and its content; paths inside the folder are joined by `/` on every system, so the same folder gives the same fingerprint on macOS, Linux and Windows |
  | Git repository | Over the current commit |

  If "Record name" is empty, it is filled in with the full name of the file, folder or repository, extension and all.
- "Cost": "Charged when put on chain", or "Gas estimated in the next step" with "Auto put on chain" on. "Ledger location" is under "Details".
- "Record name".
- The "Recorded for" fold, marked "Optional" (once filled, it shows what you filled in). It has four fields: "App", "Their identity (0x…)", "Their reference" and "Their role". "App", "Their reference" and "Their role" take English letters, digits and common symbols only, no spaces and no Chinese; anything else is refused, naming the field and the character.
  - If you fill in any of them, the first three are required, and "Their identity (0x…)" must be `0x` followed by 40 hexadecimal digits; "Their role" may stay empty.
  - These words are written into the record entry as they are; the app itself does not read them.
- The "Advanced options" fold, marked with the linked repository's name, or "No repository linked". Inside, two rows:
  - "Linked Git repository": "Add repository" chooses a repository and saves it in settings.
  - The reading: "Linked, not checked yet"; after "Check commits" beside it, "N commits since the last record".
- At the foot: "Cancel" on the left; "Choose a file or folder" and "Add to ledger" in red words on white ("Send to chain now" when "Auto put on chain" is on) on the right.

"Add to ledger" opens the confirmation card: what is to be written (a file's name, or "N files" for a batch), the record name, the content fingerprint (not for a batch) and the cost, with one sentence that it cannot be fully removed once added (deleting only adds a deletion entry; the entry stays in the ledger). The red "Add to ledger" (or "Send to chain now") there writes the entry and queues it. The card closes, with the toast "Added to pending, N in total" and a second line "Waiting in the ledger to be put on chain by hand" ("Offline: check against the chain before anchoring" when offline). If the "Recorded for" fields are not right, the write is refused by name and nothing is written. "Back" or Esc on the confirmation card returns to the filling step with everything kept; "Cancel" or Esc on the filling step closes the card and writes nothing. With "Auto put on chain" on, the app estimates gas right after writing and opens the "Put on chain" card. The card covers every entry in the queue that can be sent. Drops on Home, on the records page and on the whole window open "New record" first and go through the confirmation card too; the command line and MCP write without the card.

**Batches.** With the card open, drop two or more items (files, folders or Git repositories) onto it at once to make a batch (the drop zones on Home and Records take one item at a time):

- The "File" row reads "N files chosen · signed one by one", with "Clear" beside it to empty it and the file names listed below.
- Once confirmed, each item becomes one record. The one "Record name" is written into every entry. The toast reads "Signed N, N waiting to go on chain".
- The batch stops at the first failure. Entries already signed stay signed, and the toast reads "Signed N, stopped at file K: file name · reason". The remaining files stay in the list; fix the problem and press again.
- A batch can hold folders and Git repositories; each is fingerprinted by the table above.

For each file signed (a single file, or each file of a batch), this machine remembers the file name and where the file was. Record kit export uses this to find originals. Folders and Git repositories are not remembered.

#### Record detail

Click a row in the record table. The title is the record's name, with "#N · Record" and the on-chain state below it.

**"Basic information"**

- "On-chain state": once confirmed, this row gives the first anchor block time with a check mark; otherwise it gives the state, with a separate "First anchor block time" row when the chain has been read for it.
- "Entry number".
- "File": the file name signed on this machine.

"Details" holds "Content fingerprint", "Entry ID", "Previous entry", "Size (bytes)" and "On-chain transaction".

**"Actions"** (a deleted record has none), one row per action; the whole row is the button:

- "Put on chain now": only while it is in the pending queue and not yet sent.
- "Grant to someone": only once the state is "Confirmed"; until then the row is dimmed and, on hover, says "Put it on chain before granting it", or "Waiting for this check" when only the previous session's check confirmed it.
- "Export record kit".

At the bottom is "Delete record" in red (a deleted record has none).

#### Deleting a record

"Delete record" opens the card "Delete this record?". Press "Delete".

- A "Deletion" entry pointing at the record is added to the ledger. The original entry is not changed by a single byte.
- From then on the record is struck through, its page says "Deleted by entry #N. It can no longer be granted.", its page no longer offers the grant and export buttons, and New grant no longer offers it.

Whether the deletion itself goes on chain depends on whether the record was ever made public:

| The deleted record | Result |
|---|---|
| Still queued and not sent, or never on chain | The record leaves the queue and the deletion stays local. The two rows show "Deleted" and "Deleted locally", and the toast reads "Record deleted. Not put on chain" |
| Already sent, in a block or on chain | The deletion entry is queued and goes on chain like any other entry; the toast reads "Record deleted. N pending" |

In the first case both rows stay on this machine only. With "Hide entries deleted on this machine" turned on in Settings › Local data, the Records and Ledger lists leave these two rows out; a record deleted after it went on chain is still listed. This changes only what the lists show: entry numbers, counts, the ledger check and detail pages stay as they are, and turning it off brings the rows back.

With a network set up, no ledger check yet, and the record not in the pending queue, deleting is refused: "The ledger has not been checked." and "Click Sync at the bottom of the sidebar."

For the entry's format and how it is read, see Appendix C.

### Pending queue

**The pending segment** ("Pending N" in the Records toolbar):

- On top is the search field "Find by entry number or summary".
- The table lists number, type, summary, the date each entry was queued and a state light. When empty it reads "Nothing pending".
- Entries the command line hands to the desktop with "Queue only" (Settings › Command line and AI control, "Putting on chain from the command line") join this queue, with the toast "N records from the command line are queued".
- The queue follows the ledger and the chain: an entry the ledger check finds on chain already while it waits unsent in the queue (one the command line put on chain itself, say) leaves the queue, recorded as on chain, and is not sent again; an entry of the ledger that is neither on chain nor queued (one adopted in place, say) joins the queue after the next ledger check every node answered.
- Below the table, while anything is queued or a batch has been sent, is the "This batch" card: "N entries · gas not estimated" before an estimate and "N entries · gas estimate …" (a gas amount) after, with "Put all on chain" and "Sync". After a batch has been sent, a "Last batch" line appears ("N put on chain · N removed"). If a submitted batch's chain has no node in the current settings, the page says "A batch was submitted and is waiting for its receipt. There is no node for chain N right now, so it cannot continue."
- Click a row for its detail: the title is the entry's summary, with "#N · type" and the on-chain state below. "Basic information" holds "On-chain state", "Entry number", "Queued at" and "Sent together" ("First N", with "Put on chain now" beside it; once sent it reads "Submitted, waiting for its receipt" and has no button), plus "First anchor block time" when the chain has been read for it. "Details" holds "Content fingerprint" (records only), "Entry ID", "Previous entry" and "Size (bytes)".

**Putting entries on chain**

1. Press "Put all on chain" or "Put on chain now". The "Put on chain" card opens, showing "Entry count" ("First N"), "Gas units" and "Gas cap"; until the estimate is in, both say "Estimating".
2. Each time the card opens the gas is estimated again (an earlier estimate is not reused). The estimate runs in the background; meanwhile "Confirm and send" says "Estimating" beside a moving bar and cannot be pressed, while "Cancel" can (not while sending). Once the estimate is in, press "Confirm and send". The app signs, sends the transaction and waits for the receipt; meanwhile the key says "Sending" beside a moving bar.

All entries in a batch travel in one transaction.

**The gas cap** is worked out from the chain's actual fees: (base fee × 2 + tip) × the gas limit this transaction carries. The limit is one and a half times the gas the nodes estimate (rounded up), with no other ceiling; anchoring, transfers, key changes and revocation notices all go by this one rule. The base fee is read at the highest block two nodes have reached (a node behind it not waited for), and nodes are compared on the base fee alone. The tip is the median, over the 20 blocks up to that block, of each block's median paid tip (blocks whose median is zero are left out unless all are zero), at most 1 gwei; when the nodes give no answer, refuse, disagree or answer in another shape, it is 1 gwei. If the base fee cannot be read, the whole pair falls back (a 3 gwei cap and a 1 gwei tip; the limit still follows the estimate): the cap on the confirmation card is then the fallback's, the card says "No base fee from the nodes; cap at the fallback", and the chain is asked again the next time the card opens. Nodes serving another chain are not read for fees, and the card names them. The gas estimate takes its block by the same rule (the highest block two nodes have reached); when the nodes estimate different amounts, the largest any node gives is taken. Only this chain's nodes are asked. On the layer-two networks Arbitrum One and OP Mainnet the tip is likewise what the chain actually paid, usually far below 1 gwei, so what is set aside and what is paid are a small fraction of mainnet's.

**L1 data fee.** On layer-two networks such as OP Mainnet a transaction pays an L1 data fee besides its gas. Where the chain has the fee contract at `0x420000000000000000000000000000000000000F`, the app asks it the fee of the very transaction about to be sent and adds it to "Gas cap" and the balance check; on a chain without that contract the fee is zero. Anchoring, a revocation notice, a key change, a chain-move fee, an enrolment, a ledger upgrade and a resend's quote are all reckoned this way. If the fee cannot be read, nothing is sent and the reason is given. Estimate and cap are worked out at the moment before sending, so with a balance cut that fine the node may still refuse the transaction for want of funds; when a whole balance is moved, twice this fee is set aside.

**Checks before sending**

- If the balance cannot cover the cap, nothing is sent. The message is "Insufficient balance." and "Needs N ETH, have N ETH." (bare numbers when the writing chain or an earlier one is a chain you added), with "Copy address" so you can top it up.
- The balance is asked of every node at once, at the lower of the first two heads; two nodes giving the same balance make it, the others still on their way are not waited for, and a node that gives none or answers "none yet" is not counted; if no two balances agree, or the nodes' heights are too far apart, nothing is sent and the message is "Nodes returned different results.". A node that gives no balance is never read as zero.
- If the estimate fails, the card becomes "Cannot estimate gas" and gives the reason; "Retry" tries again.
- Nothing can be sent while the ledger is locked. Nothing is sent either while this data folder is read-only (an imported identity whose ledger is not fetched yet, or a chain holding anchors the ledger lacks), while the ledger's own entries break its chain, or once the ledger has been handed off to another place. Before sending, the chain is read again; if it holds records this machine lacks, sending is refused: "The ledger lacks entries on chain" and "N records on chain are not on this machine: newer entries elsewhere, or another entry signed at the same position".
- Before signing, the chain is asked whether it already holds an anchor of any hash in the batch from this key. Those every node knows leave the queue and the rest are sent. With no rest, or when only some nodes know them, nothing is sent: "Some records in this batch are already on chain; nothing was sent this time." and "Wait for the ledger's self-audit to read the ones already on chain and take them off the queue, then send the rest."; when no node can say, nothing is sent either, never on a guess.

**After sending**

- In a block within 30 seconds: the toast reads "Put N on chain". A receipt counts once two nodes give the same one, the others not waited for and one that gives another not counted; where the table holds more than one node, one node giving it while another says not yet does not count; while the others give nothing, it does. Between two sends in a row, the next read goes on once two nodes' heads have reached the last receipt's block.
- Not yet in a block after that: the toast reads "Submitted N, waiting for confirmation", and the app asks for the receipt again every 15 seconds.
- A batch is recorded in the queue as submitted (with its transaction hash and nonce; its detail reads "Submitted, waiting for its receipt") once it is signed and before it is broadcast. So if you quit and reopen the app, or a send stops half way, the app goes on asking for that transaction's receipt by its hash; it never signs it again or sends it twice.
- If the receipt shows the transaction failed: "The transaction was sent but failed on chain." The entries stay in the queue and can be sent again.
- When a batch is still not included at the end of a wait and the price now (the base fee at the chain head) has risen above the cap it went out with, **"Resend with higher fees"** appears in the "Last batch" row of the ledger status card at the top of the Ledger page. Its card "Resend this batch with higher fees" lists "Entry count", "Cap it went out with", "Price now" and "Cap of the resend"; confirming signs the batch again at the same nonce with the fees worked out now, each fee at least 10% above what it went out with (nodes take a replacement only then). The old and the new transaction are both watched and the first included counts. A press while a receipt check is running waits for it ("Sending after this receipt check…"). If the fees have risen above the cap shown on the card in the meantime, the resend is refused; open the card again to see the new figure. A batch is resent at most 3 times; after that the row reads "Resent 3 times; no further raises" and the app keeps waiting for it.
- When no node holds the batch any more (most likely dropped from the pools) and its nonce is still unused (it counts as held by none once every node that answered says so and at least two answered, so one silent node does not stand in the way; with a single node set, its answer decides), the "Last batch" row reads "No node holds this batch; its nonce is unused. Resend at the price now", and **"Send again at the price now"** opens a card of the same name ("Entry count", "Price now", "Cap of the resend") that sends it once more at the same nonce, at the price now and a fresh gas estimate, each fee at least a tenth above the last. The 3-resend limit applies here too.
- When no node holds the batch and its nonce has been used by another transaction, the batch lapses: "This batch lapsed: its nonce was used by another transaction; none was included". Its entries go back to the queue and can be sent again.
- Before a resend the app looks for an empty nonce of this account on this chain below the batch's own. With one empty the batch could not be included even if sent, so the app does not send it and says "Transaction nonce 5 is still empty, so this one, nonce 6, cannot go on chain yet; nothing was sent." The queue stays as it is. Any transaction from this account on this chain fills the gap; then send the batch again. A node that did not answer is never taken for a gap.

**When a node refuses**

- The transaction itself was refused: "Transaction nonce already used.", "Transaction already submitted, waiting for confirmation.", "Gas price too low.", "Gas limit too low.", "The registry contract rejected the transaction."
- The node's limits or setup: "The node is rate-limiting requests.", "This node does not accept transactions.", "This node requires credentials.", "The node is on a different network.", "This REST service does not serve this request.", "This machine has no key for this REST service."
- Connection problems: "Cannot reach any node.", "The node did not respond in time.", "The node's response was too long.", "The node's response could not be parsed.", "Could not open a secure connection to the node."
- Anything else: "The node rejected the transaction.", with the node's own words under details.

**The command line sends this queue too.** The command line through the desktop (`anchor --home`) and with its credential (`anchor --ledger`) sends this data folder's pending queue as well, through the same sender as "Put all on chain" and past the same checks (see "One sender" in section 12). While "With a credential" is on, the desktop and the command line take this data folder's writer lock in turn: a batch waiting for its receipt holds no lock, so the other side may write, and may send the rest of the queue, meanwhile; it finds that batch in flight and leaves it alone, never sending it again.

**On-chain states** (the same on every page):

| State | Meaning |
|---|---|
| "Pending" | Queued, not sent yet |
| "Waiting to go on chain" | Sent, waiting to get into a block |
| "Confirming" | In a block, waiting for a ledger check to confirm it |
| "Confirmed" | A ledger check has confirmed it is anchored |
| "Confirmed · last checked MM-DD HH:MM" (shortened in lists to "Confirmed · HH:MM") | This session's check has not come back yet, so this is the last result; it turns grey after a day |
| "Reverted" | The transaction failed on chain; the entry stays queued and can be sent again |
| "Not sent" | Refused before sending (for example, not enough balance); the entry stays queued |
| "Not on chain" | Not queued and not on chain |
| "Deleted", "Deleted locally" | See "Deleting a record" under "Record on chain"; on detail pages the "On-chain state" row reads "Deleted, not put on chain" for the deleted record |

Anything that requires "Confirmed" (for example, choosing a record for a grant) accepts only this session's check.

**Auto put on chain.** The "Auto put on chain" switch in Settings › Network is off by default:

- Off: the write button reads "Add to ledger", and new entries wait in the queue until you send them.
- On: the button reads "Send to chain now", and after writing the app estimates gas and opens the "Put on chain" card.

The switch applies to every kind of write: records, grants, revocations and so on.

### Ledger contents

"Ledger" in the sidebar. On the right of the toolbar:

- The "More" menu: "Add note".
- The segmented control "All", "Unconfirmed" and "Grant". "Unconfirmed" lists every entry the chain has not yet confirmed: those in the queue (queued, sent and awaiting the receipt, reverted, refused), those included but not yet counted by a ledger check, and those recorded without being queued. It is a wider set than "Pending" on Records, which counts the queue.

When a Recorder has no ledger here yet, a blue "Create the ledger" is under the table; it opens the wizard at that step. It is not there once there is a ledger.

**The ledger status card** at the top of the page: "Ledger status · OK/Problems" with "N total" below. Before the first check it reads "Never checked", or "Never checked: no network set yet" when nodes, chain ID or registry contract are missing.

- If some entries can be sent, "Put all on chain" appears on the right; entries not yet queued are queued first.
- If the root entry is not yet confirmed on chain, a "Ledger root" row reads "Root not confirmed on chain" with a red cross.
- A stuck batch adds a "Last batch" row with its notice and its resend button (see "After sending" under "Pending queue").
- The last row is the "Ledger check" fold, with the check's result on its right; open it to unfold the ledger check inside the card.

Below it is the search field "Find by number, type or summary", with "Start date" and "End date" filtering by first anchor block time.

**The entry table**, newest first:

- The columns are number, type, summary, first anchor block time and on-chain state.
- A deletion's summary reads "Deleted record · record name". One that does not follow the convention reads "Invalid deletion: …" (see Appendix C).

**Entry detail.** Click a row. The title is the entry's summary (a record's name), with "#N · type" and the on-chain state below it ("Deleted" for a deleted record).

- "Basic information": "On-chain state" and "Entry number", read as on "Record detail"; a record also has "File".
- A grant: see "Grant detail" under "Grant list".
- An "Actions" group, one row per action, the whole row being the button; a row that cannot be taken yet is dimmed and says why on hover:
  - Still queued: "Put on chain now".
  - Neither on chain nor queued: "Add to pending". An entry that has been on chain before cannot be queued again: "This entry is already on chain." and "No need to queue it again. The on-chain state comes from the last sync; sync again if unsure."
  - A record: "Use for grant" (only when confirmed) and "Export record kit"; a deleted record has neither.
  - Confirmed entries other than records: "Add note".
- "Details": "Content fingerprint" (records only), "Entry ID", "Type", "Sequence", "Author", "Previous entry", "Size (bytes)" and "On-chain transaction".
- A record not deleted has "Delete record" in red at the bottom.

### Ledger check

The ledger check compares every local entry with the anchors on chain. It runs:

- On the interval set in Settings › Notifications (300 seconds by default). With the interval at 0 it does not run on a timer, only when you press Sync or in the case below.
- Straight away when this ledger has no check result yet, or when the ledger has changed (a new entry written, a batch put on chain).
- Only when nodes, chain ID and registry contract are all set. Otherwise it shows "Never checked: no network set yet".

The ledger check sits in the "Ledger check" fold of the ledger status card, with the result "Passed", "Has gaps" or "Failed" on the fold's right; where it would pass but a node did not answer and the chain was not read in full, it says "Not responding" and which nodes. Unfolded, it lists the nodes that did not answer, then gives a mark and a count for each item, two to a row, in this order:

- "On chain", "Not on chain yet", "Mismatched on chain", "Deleted locally"
- "Findings", "Excluded", "Retired", "Unrecognized types"
- "Malformed entries", "Unproven", "Void", "Discarded"
- "Deleted locally" shows only once the ledger table has been read, in grey, never as a warning.

Below them are this check's "Check result", "Ledger head", "Root entry", "Checked against", "Entry count" and "Last check". Before the first check the fold reads "Never checked", and unfolded says only "Not checked yet. Click Sync to start".

- **When the ledger is "OK"**: there is a check result, the chain is not broken, and "Mismatched on chain", "Findings", "Malformed entries", "Unproven", "Void" and "Unrecognized types" (beyond the deletion entries) are all zero. Entries not yet on chain, "Excluded", "Retired" and "Discarded" do not make it "Problems". A ledger handed over whose only mismatches are the successor's later entries reads "Handed over", with "N more by the successor" below.
- A check counts deletion entries as unrecognized types. When that count equals exactly the number of deletion entries, the item shows as a green "N convention entries".
- "Not on chain yet" is judged as the pending queue and Alerts judge it: an entry deleted before it was made public and its deletion entry (the pair deleted locally; see "Deleting a record" under "Record on chain") stay on this machine and are never put on chain, so they are not counted there; they get a line of their own right under it, "Deleted locally", in grey and never a warning. Until the ledger's entries have been read there is no such line, and "Not on chain yet" gives the check result's own count.
- If the result is "Failed" (a broken chain), the whole ledger becomes read-only and the broken-chain bar appears at the top.

#### Notes

"Add note" in the "More" menu, or "Add note" on an entry's detail page, opens "Add note to entry":

1. Write the "Note text" (required).
2. Press "Select" beside "Target entry", search the floating card (by number, type or summary, or by a range of first anchor dates) and pick the entry to annotate; or under "Advanced options" use "Or paste an entry id". With none picked the note is on the whole ledger, and the field reads "No entry"; the card's first item, "No entry", takes a pick back. Opened from an entry's detail page, the target is that entry.
3. Press "Add note" to write it.

A note is saved as a new entry; the original entry is not changed.

### Grant list

"Grant" in the sidebar. On the right of the toolbar is the blue "New grant".

**The grant list**

- Search: "Find by grantee, record or state", with "Start date" and "End date" beside it filtering by the block time the grant entry was anchored at.
- The table columns are "Entry", "Validity", "Grant no." and "State", plus a light for the on-chain state.
- The state is judged by chain time: "Active", "Expired", "Not yet active", "Revoked" or "Unknown". A grant carrying the revocation member whose revocation is written but whose notice is not read back from the chain reads "Not revoked (no notice on chain)".
- While grants in force carry no revocation member, the card "Grant migration" is above the table: "Migrate N" signs each of them again as it was, as a new grant carrying the member and naming the one it stands in for; the toast reads "N new grants signed. M pending". The old grant is not revoked; revoking either one revokes both. After a migration each of the two names the other under its "Entry" cell in the list ("Replaces #3", "Replaced by #4"); the details' "Basic information" has a "Replaces" or "Replaced by" row that opens the other grant; the revoke sheet and the revocation history both say the other one is revoked with it.
- With no grants it reads "No grants yet".

### Draft a grant

Ways in:

- "New grant" on the grant list starts an empty form.
- "Grant to someone" on a record's detail page, or "Use for grant" on an entry's detail page, fills in that record.

The form's fields:

- **"Grantee"**: paste a `0x…` address. "Recent addresses" on the right opens a floating card with a search field, listing the address book and earlier grantees.
- **"Which record"**: press "Choose a record" to open the "Choose a record" sheet: a search field and "Start date" and "End date" (each opens a calendar) at the top, to search by record name or content fingerprint or filter by first anchor date; below, one row per record: entry number, record name, first anchor block time ("Not on chain" when not yet anchored), the chosen one with a check. Click a row to choose it and close the sheet; "Cancel" or Esc closes it unchanged. Only records on chain can be chosen; the rest are greyed out, and those going on chain, waiting for this check or deleted say so:
  - "Going on chain, please wait"
  - "Waiting for this check"
  - "Deleted"
- **"Terms file"** (required): drop the terms file in, or click to choose it.
  - Once chosen, the file's name and size are shown; "Change" picks another.
  - The file's SHA-256 is filled into "Terms file fingerprint" under "Advanced options", marked "Filled from the terms file".
  - When the grant is signed, a copy of the terms file is kept in the data folder. It later goes to the grantee with the grant file and record kits, so they can recompute the fingerprint themselves.
- **"Validity"**: "7 days", "30 days" (the default), "90 days" or "Custom".
  - The presets count from chain time: opening the page reads the latest block's time once from the current network and starts there. If the latest cannot be read but a chain time was heard before, that one is used, and a bar under the card notes "Going by chain time YYYY-MM-DD; the latest could not be read". With no chain time at all, it says "No chain time for presets: sync first or choose Custom"; sync first, or use Custom.
  - "Custom": the start's date block opens the calendar to pick the day; below it, "Start time" takes the hour and minute (empty is 0:00; the start day defaults to the chain time's day), and "Length" takes days, hours and minutes (at most 23 hours and 59 minutes, and an end within the same bound as the command line's; past that the field turns red and says why on its name's line). The end is the start plus the length, shown on the date block at the right; that block also opens a calendar to pick the end day (days up to the start's cannot be picked), and the window then ends on that day at the start's hour and minute, the length filled in from it. With no length there is no validity window. Switching from a preset to custom fills the fields with that preset's window.
- **The overlap check**: a bar under the card reads "Overlapping live grants: N". It counts grants on the same record that are marked exclusive on this machine, overlap in time and are not revoked. Until a record is chosen (or while a custom period cannot be read) it reads "Choose a record to check for overlaps".
- **The "Exclusivity, sublicense and scope" fold**:
  - The "Exclusive grant" switch: "Recorded on this machine only. Cannot be changed after signing." The exclusive mark is kept only on this machine and is not written into the grant; put the exclusivity terms in the terms file.
  - "Upstream grant (sublicense only)".
  - "Scope".

Addresses and hashes in the grantee, terms file fingerprint and upstream fields must be all lowercase. With a capital letter, the form says "The address has capital letters. Change it to lowercase before signing." and "Confirm" is disabled.

**Signing**

1. Press "Confirm" at the foot of the page ("Cancel" goes back). It works once the grantee, the record and the terms file fingerprint are all filled in (until then, hovering over it says "Still needed: …"; a grantee that is no address is said in its field at once, "An address is 0x and 40 hex digits"), and, with a preset validity, once there is chain time.
2. The confirmation card "Sign grant" shows "Grantee", "Entry", "Validity", "Attached terms file" (the file's name, or "Terms fingerprint typed by hand"), "Exclusivity, sublicense and scope" and "Cost" ("Charged when put on chain"; "Gas estimated in the next step" when "Auto put on chain" is on). The grantee's full address, the content fingerprint and the terms file fingerprint are under "Details".
3. Press "Add to ledger" on the card ("Send to chain now" when "Auto put on chain" is on) to sign. The toast reads "Grant issued. N pending". Then put it on chain as described under "Pending queue".

Before signing, the chain is read: the revocation contract and the succession book on this chain must hold the right code, the book must name this ledger's key in office for this seat, and a key change must be taken up. The grant then carries the revocation member (chain and revocation contract address). Otherwise signing is refused, naming why: "This chain has no revocation contract.", "The revocation contract doesn't read, or holds other code.", "The succession book address holds other code; nothing was read or sent.", "This seat's root key is not in the succession book.", "The key change hasn't been taken up in the succession book.", "The succession book names another key in office than this ledger." or "The key in office is a contract address and can't send notices.". When the root key is not in the book, use "Enter" on that chain in Persona › Home chain: the root key declares the key in office in the book and that key takes it up (the root key must be on this computer). Then sign again.

If the same record already has an exclusive grant with an overlapping period, signing is refused and the card "Exclusive grant conflict" lists the grants that clash; "Cancel" closes it. A clashing grant you revoked whose revocation this machine has not read back from the chain yet (after moving to another machine or restoring a backup) is read from the chain first; each chain's notices are read through that chain's own nodes, and what is read back is kept in this machine's record first: if the record cannot keep it, the grant is refused by the record's own error and nothing is signed; if the chain cannot be read now, nothing is signed and the refusal says it is not yet known whether those grants are revoked. Try again once the network is back. The command line answers the same, with token `E_GRANT_WITHDRAWAL_UNREAD`.

### Pre-signing checklist

"Pre-signing checklist" opens the New grant form (see "Draft a grant" above). The form takes the page's full width, with no side column and no checklist.

#### Grant detail

Click a row in the grant list. The title is the record's name, with "#N · Grant" under it.

**"Basic information"**

- "Grantee", "Validity".
- "On-chain state": once anchored, the first anchor block time; while the grant is still queued, its on-chain state, with "Put on chain now" on the right.
- "Entry".
- "Exclusive": "Yes · recorded on this machine only" or "No".
- "Attached terms file": the file name, or "No terms file".

**Buttons** (below "Basic information")

- **"Copy grant code"** puts the `zikaron-grant:…` code on the clipboard ("Grant code copied"). A relicensed grant's code carries every hop up to the root, the same text as in this grant's badge and grant file.
- **"Export grant package"** opens the "Export grant package" card, which shows "Grant" (#N · record), the switches "With the original" and "Encrypt for the grantee", and "Saved to" (by default `kits` in the data folder; "Choose folder" picks another). Press "Export grant package" on the card to write a `grant-<first ten hex characters of the grant's entry ID>.zkgrant` file, numbered if the name is taken.
  - It holds every hop's entry, the terms files and the grant code; its manifest names the root of the issuer's ledger. Of the issuer's ledger it carries, for a grant with a revocation member, the record it names (when it names one) and the ledger's genesis, key changes and moves (its old-law part among them), and no other entry; for a grant without the member, every entry of that ledger.
  - "With the original": the original of the granted record goes in; it can be turned on when this machine recorded that original.
  - "Encrypt for the grantee": only the grantee's key in office opens it. The app finds that key from the grantee's root (from their ledger when this machine holds it, else from the succession book); when it is not found nothing is written.
  - It reads the chain once before exporting (the writing chain and the earlier writing chains at once) and refuses if the writing chain cannot be read; when an earlier writing chain cannot be read and an entry's anchor lies on it, or on no chain the app can name, it refuses as well rather than count those entries as not on chain; it also refuses if the chain holds records this machine lacks: "The ledger lacks entries on chain" and "N records on chain are not on this machine: newer entries elsewhere, or another entry signed at the same position".
  - The toast gives the location, how many hops, and how many terms files.

"Details" holds the grantee, the terms file fingerprint and the entry's machine values.

Below that is "Show revocations", which lists "Revocation #N" with its on-chain time for each revocation, or says "No revocations". While the grant is not revoked, "Revoke grant" is under it.

### Revoke grant

"Revoke grant" opens the card "Revoke this grant":

- The card shows "Entry", "Original validity" and "Grantee", and below them a field "Ruling file fingerprint", marked "Optional".

Press "Revoke":

- For a grant carrying the revocation member (or either one of a migrated pair), the chain is read as for signing, the revocation entry is written, and the key in office sends a notice to the revocation contract; only when the notice reads back as counted does the toast read "Grant revoked.". When the notice was not sent or not read back, it reads "Not revoked (no notice on chain). Revoke again to resend." and the state is "Not revoked (no notice on chain)"; pressing "Revoke grant" again resends the notice only, without writing a second revocation entry.
- For a grant without the member: the revocation entry is written and queued; the toast reads "Revocation written. N pending; others can read it once it's on chain."

### Record kit

Open it with "Export record kit" on a record's or entry's detail page; that entry is already selected.

**Entry range.** The "Entry range" line shows "All N" (choosing nothing means the whole ledger) or "N selected".

- "Select" opens "Choose entries": a search field and "Start date" / "End date" on top, a switch on each entry so you can pick any set. "All" picks the entries the search and the dates keep; "Clear selection" clears them all; "Apply" takes the choice, "Cancel" drops it.
- Revocations of the chosen grants, and the ledger's creation and handover entries, come along automatically; the receiver needs them to tell whose ledger this is.
- If some chosen entries are not on chain yet, a notice says "N selected entries are not on chain yet: the package does not say where they are anchored", with "Put on chain now" under it. Entries anchored on a chain the last ledger check could not read are not counted there; a notice says "N selected entries are anchored on …, which couldn't be read".

**Originals of the selected records.** This lists the files this machine signed for the chosen records, each with its entry number. You can "Remove" any of them; removed ones drop out of the list and a row "N originals removed" offers "Put them back". When none is indexed here it says "None"; add the file or folder they were registered from as an attachment instead.

- A file no longer where it was signed is marked "No longer at its registered location".
- A file that has been changed is marked "Not an original of a selected record; left out of the package".
- A deleted record's entry goes in the package and its original stays out, marked "Record deleted; its original stays out" in the list of originals before the export and after it.

**Attachments · Optional.** Press "Add" to choose files or folders, or drop them on the page. Each item shows the name it will have in the kit ("Exported as files/…"), or "Checking…" while it is read, and can be removed with "Remove"; with two or more, a row "Clear attachments" removes them all with "Clear".

- File names inside a kit may use only lowercase letters, digits, `.`, `_` and `-`. Other names are rewritten automatically: lowercased, each run of other characters replaced by one `-`, leading and trailing `-` and `.` trimmed, and `-` plus the first eight characters of the original name's digest inserted before the extension (for example `name-1a2b3c4d.pdf`).
- When names were rewritten, the original names go in the manifest (`name_md`) and are restored segment by segment when originals are taken out. Renamed files and folders land under their original names when taken out. A signed folder is one row of the manifest, its content the fingerprint of the folder's listing.
- A row whose name cannot be rewritten is marked red "This file name cannot be converted. Rename the file.", and the kit cannot be exported until it is fixed.
- Attachments must be originals of the chosen records; any other file is left out.
- After the export, the message and the page name the chosen records whose original is not in the package ("Records without their original"); one you removed from the list yourself is not named.
- When two originals share a name with different contents, the later lands as "name (2)" (the extension kept at the end, as in "field notes (2).txt"; a third takes (3)) and is taken out under that name; the originals list and "Exported as" show it. One original given twice lands once.

**Other settings.** "Note" adds a note to the kit. "Export as a folder" is off by default: off, one `.zkit` file is exported; on, a folder (use a folder to publish the kit at an address).

**Anchor proofs.** A record package exported unencrypted gets a folder beside it, `<package name>.proofs`, holding one file per anchored hash, named by that hash (`0x…json`): each anchor of the ledger with its evidence on chain (the block headers, the transaction and receipt with their proofs in the block, the sending key's account proofs). What this machine does not hold yet is fetched there and then from the nodes the settings give for that anchor's chain and kept here, so the next export fetches none of it again; an anchor whose block's receipts a node does not give is left out. When someone reads the package with this file beside it (verifying the package on the verify page, reading someone else's ledger or checking a grant from the package or its publish address, the command line's `check-grant` and `chain-check` with `--ledger` naming the package), only the files of the anchors the reading checks are read, the evidence is checked on their machine and those anchors are not asked of a node; one missing or not checking out is asked as usual, and the reading comes out the same as without the folder. The command line's `scan --basis` and a ledger carried in a grant file hold no package, so they read without it. When publishing at an address, put the folder beside the package. An encrypted package gets none.

**Encrypted record package.** "Encrypt the record package" starts off for every export. On, "Export as a folder" is grey: only a one-file record package is encrypted. An encrypted package opens with one key only; anyone else who gets it cannot even verify it.

- The "Export record kit" card has two more fields, "Recipient address" and "Recipient public key". Fill one; the other turns grey. "Export" can be pressed once the field is in its form: an address is `0x` and 40 hex digits; a public key is a point of the curve (`0x` and 66 or 130 hex digits).
- An address (the recipient's root): the export key shows progress while the app reads the chain. It first finds the root's key in office (from their ledger when this machine holds it, else from the succession book), then reads this data folder's writing chain, its earlier writing chains and every chain it watches, looks for anchor transactions that key signed, and recovers its public key from a transaction's signature. An anchor sent through a relay or a contract was not signed by that key and does not count.
  - Found: the package is encrypted and written, the key shows a check mark, the dialog closes by itself a moment later, and a notice says "Encrypted record package exported". The key is kept on this machine: the next export to that address does not read the chain for it.
  - Every network read through, and no anchor of that address: the dialog closes and a notice says "Encrypted record package not exported: this address has not anchored on chain"; nothing is written.
  - Not found, and a node gave a transaction that does not prove itself: the dialog closes and a notice says "Encrypted record package not exported: a node gave a transaction that does not prove itself; use another node"; nothing is written.
  - Not found, and some network not read (a node not answering, nodes disagreeing): the dialog closes and a notice says "Encrypted record package not exported: the chain could not be read"; nothing is written.
- A public key: the chain is not read; the package is encrypted and written at once. The recipient's public key is the "Public key" row under "Details" in their Settings › Identity key; they copy it and send it to you. This is the way for someone who has never been on chain.
- An encrypted package is named `kit.zkit` by default (not from its contents), numbered on when the name is taken; you can change it.
- Its head holds the format's mark, a version and a one-time public key, and nothing of the recipient's address or key; from outside one can see only that it is a Zikaron encrypted record package, roughly how large, and its file name.
- "Record packages exported on this machine" lists an encrypted package as any other, with the facts of the package before it was encrypted, and never the recipient's address or key; "Delete local copy" deletes it as any other.

**Limits of encryption:**

- Whoever is not the recipient cannot even verify it: the verify page, the command line and an AI app all refuse an encrypted package by name and leave no plaintext. If the sender is not the recipient, the sender cannot open it either.
- Once the recipient opens it, they can still pass the plaintext on; encryption covers the delivery only.
- The outer encryption does not prove who sent it: anyone with the recipient's public key can make a package encrypted to them. Whether the records are genuine is judged, as always, by verifying the package inside (signatures and anchors on chain).
- No forward secrecy: if the recipient's identity key leaks later, every package sent to them earlier can be opened. Addressing a package straight to an address carries this cost.
- The signing key is also the decryption key: one key both signs transactions and decrypts (the encryption between Ethereum nodes uses keys the same way, with no practical attack known). A separate encryption key would not be the one recovered from the chain, and the address way would break, so the key is shared.
- After the recipient changes key, a package encrypted to their root is sealed to their key in office; one sealed to the old key before the change opens while that key is still in their key store.
- With a public key given, whose key it is depends on how the sender got it; the app only checks it is a point of the curve.
- An address that has only anchored bare from the command line (not through the registry) has no anchor logs and cannot be found: use its public key.
- Evidence for a GALEED judge follows GALEED's delivery rules instead (the plain record package's files, encrypted with age to the key the judge publishes), not this encryption.

**Exporting.** Press "Verify and export" under the cards on the left ("Cancel" goes back). The "Export record kit" card opens, showing "Entry count" (N entries) and "Saved to" (by default `kits` in the data folder; "Choose folder" picks another). Press "Export" on the card:

1. The app reads the chain once. If a chain cannot be read, nothing is exported and the notice names it: "Couldn't read chain …". If the chain holds records this machine lacks, export is refused: "The ledger lacks entries on chain" and "N records on chain are not on this machine: newer entries elsewhere, or another entry signed at the same position".
2. It writes a file `kit-<first eight characters of the earliest chosen record's fingerprint>.zkit` at the save location (a folder of that name with "Export as a folder" on; plain `kit` if no record is chosen), numbering it if the name is taken. The file is written item by item and has no size limit.
3. The kit checks itself and is written only if it passes. The card closes, the toast reads "Record kit exported to …", and the page shows "Record kit exported · N entries · N files", naming any file left out and why.

If it cannot be written, the reason is given:

| Message | Reason |
|---|---|
| "Cannot write to this location." | The save location is not writable |
| "Something with the same name is already at the save location." | A name clash at the save location |
| "A file name cannot be used inside the package." | A file name could not be rewritten |
| "The package failed its own check and was not saved." | The self-check failed |

**Where the kit says it is anchored.** The manifest names the chain the ledger is anchored on (`anchoredOn`: chain ID, registry contract and start block, from this data folder's network at that moment; with no network set it is not written), and each anchored entry's earliest anchor (`anchors`: chain and transaction, from the chain as read just before the export; old-segment entries alike). The note stays as you wrote it. Both only point the way: verification never judges by them, they only say which network to add (see "Record verifier").

**A package for 0.1.x.** When the ledger has an old segment, the export page has an "Add a package for 0.1.x" switch (on by default): a `<name>-kit1.zkit` is written beside the package, holding the old segment's entries and their originals, for those still on 0.1.x.

**The side column**

- "Record packages exported on this machine": one row for each kit this machine has exported from this ledger (its file name and the day it was made), or "No record packages exported yet". Click a row to open a card titled with the file name:
  - It lists "Location" and "Record kit ID".
  - "Fetch address" (marked "Optional"): the https address where the kit can be fetched online, saved with "Save address" inside the field. Left empty, a folder kit's is the publish address plus the kit's path; a kit in one file has none.
  - "Delete local copy" turns into "Confirm deleting the local copy (the ledger stays)"; pressing that deletes the local kit (its file or folder) and the proofs folder beside it that holds anchor proofs alone. The ledger is not touched. "Close" closes the card.

---

## 8 · User

#### A full walkthrough

**As a User** (choose "User" at the top of the sidebar):

1. The first time the app opens, the wizard runs as a Recorder: set a passcode, create an identity, choose a network and create the ledger (free, local only). The rest can wait.
2. Switch to "User" at the top of the sidebar. A User ledger is needed only to sublicense; when you get there, press "Create the ledger" on the sublicense page.
3. Paste the grant code you received into the "Verify a grant" card on Home, press "Start check" and read the result.
4. Open "My grants", press "Add grant", paste the grant code or drop in the grant file, and press "Verify and add" to keep it.
5. When you receive the work itself, open Verify > Verify grant, put in the grant, the file and the terms file, and press "Verify" once to check all three together.
6. Watch the Alerts page. Grants about to expire, revoked grants and issuer ledgers that were handed over all show up there.

#### Home (User)

- **Top left, "Verify a grant"**: paste a grant code and press "Start check" to see the result on Verify grant.
- **Top right, the drop zone "Drop a record kit to check its records"**: drop in or choose a record kit to go to Verify record and check it straight away.
- **Three tiles**. The whole tile is clickable:

  | Tile | Shows | Click to open |
  |---|---|---|
  | "Needs attention" | How many re-verified grants did not pass all checks | My grants |
  | "Active grants" | How many grants are within their validity and not revoked, with "N issuers" (issuers of all grants held) below | My grants |
  | "Check a received record" | Whether the file in the last grant check was a "Match" | Verify grant |

  - Until this session's re-verification has run: "Needs attention" shows the last results, marked "last checked MM-DD HH:MM"; "Active grants" shows how many grants you hold, marked "Not verified". Until a verdict has been saved once, "Needs attention" shows "--" with "Not read yet".
  - "Check a received record" reflects only grant checks made in this session: until one has been run with a file, it shows "--".
- **"Recent"**: this session's grant check and record verification results, revocation-watch alerts, and "N pending" when entries wait to be put on chain (the number the Records page shows). Click a row to open its page. With nothing to show it reads "No recent activity".

### Grant vault

"My grants" in the sidebar. The toolbar has the segmented control "All" | "By issuer", "Verify again" and the blue "Add grant". Above the table are a search box, "Find by record, issuer or verdict", and two boxes, "Start date" and "End date", that filter by the time each grant went on chain.

#### Add grant

The "Add grant" dialog:

- Paste a grant code into "Grant code", or choose a grant file with "Choose a file" at the foot (or drop it onto the card); its name shows on the "Grant file" row ("None selected" until one is chosen). If the code carries a sublicense chain, every hop in it is added.
- A chosen grant file is checked on the spot, and "… verified · N hops in the chain · M terms files" shows on the "Grant code" field's name line; one that does not read turns the field red, with the reason in the same place.
- A pasted grant code gets a note: a grant code carries no issuer ledger, so only the signature and validity can be verified. For the full check, ask the issuer to export a grant file.
- "Grant name" and "Issuer name" are optional and kept only on this machine. They are kept for the grant this addition is for (the last hop of a sublicense chain) and its issuer only; the issuers of earlier hops are left as they were. The issuer name belongs to the issuer's address, so it shows on every grant from that issuer.

Press "Verify and add":

- Signatures and format are checked first. If any grant fails, none are added; the dialog stays open and gives the reason.
- Grants already held, byte for byte, are skipped. If all of them are already held, it says "This grant is already in My grants.", the dialog stays open and nothing is kept.
- A newer package of the same grant (the issuer's ledger longer than the copy held, or carrying this grant's revocation) replaces the copy held and says "Took the newer package of this grant"; checks read the newer package from then on.
- A copy of the grant file is kept in the data folder, and the issuer ledger inside it is used for later checks.

#### Each grant

Each grant has a row: "Entry", "Issuer", "Validity", "First anchor block time" (the time the grant went on chain in its issuer's ledger; "On-chain time not read" until it has been read) and "Verdict".

- The verdict is "All passed", "Has gaps", "Failed" or "Revoked by issuer".
- Until this session's re-verification reaches it, a row shows the last verdict marked "last checked …", turning grey after a day.
- A grant never re-verified shows "Not verified"; while a re-verification runs, "Verifying". A pass that read no chain (no node set, the chain unreachable, no chain time) and lacks only that is no verdict: the last verdict stays shown, or "Not verified" without one, and nothing is saved.
- If a file in the store cannot be read, the top of the page says "File rejected: …" for each one, with "Not added. Ask the sender to send it again."

Click a row for its detail page. The title is the record's name, with the issuer under it:

- **Status notes** (under the title)
  - Revoked: "The issuer has revoked this grant." and "Sublicenses based on it are void too."
  - Has gaps: when the issuer ledger was found nowhere, a note says it is missing; any other gap (including a chain that could not be read or no nodes set) reads "This grant is not yet confirmed on chain. Check again in a few minutes."
  - Issuer ledger handed over: "The issuer's ledger was handed over to a new key".
  - Each network the re-verification could not read is named, with "Unreachable" or "Fingerprint mismatch".
- **"Basic information"**
  - "Issuer", "Validity", "First anchor block time".
  - "Remaining": for example "Expires in N days", by chain time.
  - "Upstream": "None (issuer is the author)", or the upstream grant.
- **"Credential"**: a row "Create credential" with the key of the same name (see "Credential"). When this session's re-verification has passed all six checks, "Sublicense to others" appears under it.
- **"Upstream ledger folder"**: the folder saved, or "Not set". "Change folder" on the right opens the "Upstream ledger folder" card: choose the "Folder" with "Choose folder" and press "Save upstream" to remember it; with a folder already there, "Clear" at the right of the "Folder" row takes it off.
- **"Details"**: the issuer's address, "Granted to", the entry ID, terms file fingerprint, content fingerprint, the saved upstream ledger folder, the verdict and the raw result of each of the six checks. A card of an old-law grant or of a continued ledger reads "Undecided", its first anchor time "Unread", with "Old-law grant: audit it under Check grant to decide."; after a restart or an unlock, until the re-check has run, it still reads "Undecided" from the last check.

#### Verify again

"Verify again" re-verifies every grant you hold:

1. It looks for the issuer's ledger, first on this machine and then in the vault. The vault is the ledgers carried by grant files you added, plus folders saved with "Save upstream".
2. It scans the chain (every log read, only the anchors each grant's checks rest on tested), updates each card's verdict and records the result. A card shows no state or entry count of the issuer's ledger and no audit key. It reads every chain of this data folder (the writing chain, the earlier writing chains, the watched chains) at once; a network that could not be read is named on the grant's detail page, and an anchor that could only be on it is not counted as missing. Chain time comes from the main network's nodes only: without them "Within validity" cannot be judged, so the grant stays "Not verified" and does not offer "Sublicense to others".

Re-verification also runs on each sync and on the "Grant verification interval" in Settings › Notifications (600 seconds by default; empty or 0 means by hand only), once the main network's nodes, chain ID and registry contract are set.

### Upstream ledgers

The "By issuer" segment in the My grants toolbar groups the cards by issuer, with groups whose issuer ledger is broken first. Each group's header gives the issuer's name and "Last on chain N days ago" (or "On-chain time not read"). Grants not yet re-verified form a group of their own, "Not verified", with "Verify again to group by issuer".

### Credential

A credential is proof of a grant for a third party, such as your customers: a text file and a QR code. Press "Create credential" in the detail's "Credential" section; the "Create credential" card opens ("Saved to" defaults to `kits` in the data folder; "Choose folder" picks another); press "Create credential" on the card:

- It needs the network set up, and it reads the chain once; if the chain holds records this machine lacks, it is refused: "The ledger lacks entries on chain" and "N records on chain are not on this machine: newer entries elsewhere, or another entry signed at the same position".
- The app follows the grant chain back to its root using the grants you hold, and creates a `badge-<first ten characters of the grant ID>` folder at the save location containing `badge.txt` and `badge.svg` (the QR code).
- The "Create credential" row then shows "Credential created" with "Grant chain" (N hops), "Text file" and "QR code image", and the QR code beside them.

The other party verifies it by pasting the text into Verify > Verify grant.

### Draft sublicense

**Starting.** A grant that this session's re-verification has passed on all six checks has "Sublicense to others" on its detail page:

1. A confirmation card "Sublicense" shows "Entry", "Issuer" and "Upstream validity".
2. "Draft" opens the sublicense page. Nothing is written at this point.

**The sublicense page.** The upper half shows the upstream grant; the lower half is the same form as "Draft a grant":

- The record is fixed to the upstream grant's record.
- The validity is not automatically capped at the upstream validity. Watch it yourself.
- Press "Confirm" at the foot of the page. The confirmation card is titled "Sign sublicense" ("Upstream" is added under "Details"); press "Add to ledger" on it ("Send to chain now" when "Auto put on chain" is on) to sign.

The sublicense is written to your own (User) ledger and goes into your own pending queue. After signing, "Go to pending" and "N pending" appear under the form.

**What it needs.** Sublicensing needs a User signing key and ledger:

- No key: the page says "No key has been created." Press "Create key".
- No ledger: the page says "No ledger yet." and "Open your ledger before sublicensing." Press "Create the ledger".

### Revocation watch

After each re-verification of all your grants, the app checks two things:

- Has a grant you hold been revoked? (A grant with a revocation member is read from the revocation notices on the chain it names, read at each re-verification; one without the member from its issuer's ledger.)
- Has an issuer's ledger been handed over to a new key?

If either has happened:

- The window asks the system for attention once (on macOS the Dock icon bounces), and a toast appears: "Alert: Held grant revoked" or "Alert: The issuer's ledger was handed over to a new key". When a pass finds several alerts, the toast names the first and adds "N more alerts: see Alerts".
- A red "Revocation watch" row is added at the end of the Alerts page, linking to My grants.

Each event alerts only once, also across restarts; a ledger handed over again to yet another key alerts again. While the first-run wizard is open there is no toast and no attention request.

---

## 9 · Verify

"Verify" in the sidebar. Both roles have three tabs: "Verify record", "Verify grant" and "Look up a ledger", and "Verify" in the sidebar opens on "Verify record". Where Home and a file dropped on the window lead still depends on the role: the Recorder's drop opens a new record, the User's goes to "Verify record".

Verifying sends no transactions. Three things are written on this machine: changes to the address book, snapshot files written by "Save snapshot", and the verification result files written by "Verify record" (see "Record verifier").

### Grant check

Put in all three things, then press "Verify" once:

1. **"Grant code"**: paste it into "Paste a grant code you received", or press "Choose a file" inside that field to pick a grant file.
2. **"File"** (marked "Optional"): press "Choose a file" to pick the work you received; while a file is dragged over the window, this row becomes a drop zone, "Drop or choose the file".
3. **"Terms"** (marked "Optional"): the same, for the terms file ("Drop or choose the terms file").

Until chosen, a row reads "None selected"; once chosen it shows the file's name and size, with "Change" and "Remove". Without a grant code, "Verify" cannot be pressed and says "Paste a grant code to verify it".

**"Advanced options"** (on its right, "Issuer ledger hops: N")

- "Hop 1", "Hop 2", …: one row for each hop of the grant chain; point it at the issuer's ledger folder by hand with "Choose folder". "Add next hop" chooses the next hop's folder.
- "Nodes for this check" (marked "Optional", one per line), "Registry for this check" (marked "Optional"; not an address, the cell is red and says the form, "Verify" grey with the same words), "From block": filled in with the main network from Settings and open to change; they set the main network only. A start block left empty, or earlier than the block a preset contract was deployed at, is read from that block.
- "Check as of (seconds)" (marked "Optional"): empty means chain time.

**Which networks are read.** The check reads every chain of this data folder: the writing chain, the earlier writing chains and the watched chains, whether or not any chain is watched; the chains are read at once, and one slow or unreachable chain does not hold back the others. With only watched chains and no writing chain, it still checks and does not report "No nodes configured". A network that could not be read is named, with "Unreachable" or "Fingerprint mismatch"; then a "Confirmed on chain" light with no anchor found is grey with "Chain unreadable right now", and the next step reads "The chain cannot be read right now. Check again later.", not "Not yet confirmed on chain", since the anchor may be on the network not read. The same holds when the kit's stated network is not added: this data folder's chains are read, an entry with no anchor found says "Chain unreadable right now", and the author's stated chain has its "Add" row.

**Where the issuer's ledger comes from.** The app looks in this order:

1. This machine: the issuer's ledger on this same machine.
2. The vault: ledgers carried by grant files you added, and upstream folders you saved.
3. A record kit: the kit or grant file you point to, and the ledger carried by the grant file being checked.
4. A publish address: the issuer's https address. Each file is fetched and the kit must pass its check before it is used.

Below the result, the "Ledger source" group has one row per hop, "Ledger source: …", naming where it was found: "This machine", "Vault", "Record kit" or "Published address"; if nowhere, "Ledger source: None".

- On the row's right is "Change", or "Add" when nothing was found. It opens an "Issuer ledger" box (its hint: "An https address, a record kit, a ledger folder or a grant file") for that hop, where you give an https address, record kit, ledger folder or grant file yourself. What is chosen with "Choose a file or folder" inside it checks again at once; a path typed in checks again on Enter. When the hop's ledger came from this machine and all six checks passed, there is nothing to fill and the key is not shown.
- A ledger from a publish address shows "From https://… · N files · verified" on the line below, with "Fetch again".
- If a source cannot be read, the reason is given for each one: "… could not be read: …".

**The result card** opens with the conclusion, the record's name below it, then three figures, "Grantor", "Validity" and "First anchor block time" (for several hops, all of the last hop):

- "All match" (green): the grant passed all six checks, and the file and terms, where given, match. Anything not given does not affect this.
- "N do not match" (red): the grant failed, or the file or terms do not match; each counts as one.
- "Not everything could be checked" (amber): nothing mismatches, but the grant has gaps or a file could not be read.

- "Cannot decide" (amber): an old-law grant, or a grant of a continued ledger, which the anchors this check tests cannot decide; an audit does; the first anchor time reads "Unread". Once the audit has a result, the heading, the six checks and the first anchor time follow its verdict; while auditing or when it could not read, it stays "Cannot decide".

"Has gaps" never counts as passing.

The verdict reads only the anchors this check tests (every log read, only those the six checks rest on tested), the same as a whole audit's, and shows no state or entry count of the issuer's ledger. The **"Ledger audit"** group has one row, "Whole ledger": "Not audited" with "Audit" on the right until it is pressed; pressed, the whole ledger is read behind, every anchor proved, "Auditing" meanwhile, the chains read at once with a chain read first drawing its part first, giving way to any read in front; then the verdict, "Ledger status" with the entry count, and "Audited to" (time and block), with "Audit again". The result is kept on this machine by root, basis and ledger copy, and shown when the same grant is checked again. When it cannot read the chain it says "Read failed" and why, and can be pressed again.

**"6 checks"** is a group of its own. At its top come the rows that say more than the conclusion:

| Row | When it shows | Shows |
|---|---|---|
| "Grant" | When the grant did not pass every check | "Has gaps" or "Failed", with the tag "Undecided" or "Invalid" |
| "File" | When a file was given | The file name, or why it could not be read, tagged "Match", "Mismatch" or "Unreadable" (against the work hash the grant points to; for several hops, the last hop) |
| "Terms" | When terms were given | The same (against the terms fingerprint in the grant) |

Next, each kind of gap gets one sentence saying what to do next, for example "The issuer ledger is missing. Give a record kit, a ledger folder, a grant file or an https address, then verify again." or "This grant is not yet confirmed on chain. Check again in a few minutes."; with no nodes set it is a row "No nodes configured" with "Go to Settings" on its right. Each watched chain not read this time is named with "Unreachable" or "Fingerprint mismatch", and each file that could not be read is named with the reason.

Then the six checks, one row and one mark each:

- "Grant signature", "Issuer ledger intact", "In the issuer's ledger"
- "Confirmed on chain", "Within validity", "Not revoked"

For a grant with a revocation member, "Not revoked" asks the chain alone: it fails when the issuer's key in office sent a revocation notice of this grant through the revocation contract on the chain the member names, and passes when none was sent; a revocation entry in the ledger does not count. Which key is in office is read from the succession book on that chain. A grant without the member is judged by the issuer's ledger.

A check that could not be completed is grey, with what is missing beside it: "Issuer ledger missing", "Issuer ledger unreadable", "No nodes configured · Go to Settings", "Chain unreadable right now", "Not yet confirmed on chain", "Chain time unavailable"; for a grant with a revocation member whose chain's notices could not be read, "Notices not read", the chain and why (for example no node for that chain in the node table).

**Sublicenses (several hops).** Each hop's six checks come under a row "Hop N · issued by … · verdict", and after the hops each link has a row "Hop N links to hop N+1".

**"Details"** under the result holds the grantor, grantee and work addresses of the last hop, the verdict, "Chain range read" and "Notice range read" (for a grant with a revocation member), the raw result of each check, the reason for each file that could not be read, and "Equivalent verb": the command-line verb that performs the same check (`check-grant` for one hop, `chain-check` for several).

### Check a received record

When you receive the work itself, put it into the "File" box on the Verify grant page and press "Verify" together with the grant. The app computes the SHA-256 of the file's bytes and compares it with the work hash the grant points to (for several hops, the last hop). The result card's "File" line reads "Match" or "Mismatch"; "Details" shows the byte count, the computed digest and the expected digest side by side. The work must be a single file: a folder is refused and the line reads "Unreadable". After changing the file, press "Verify" again. The User home tile "Check a received record" shows the last result.

### Record verifier

The "Verify record" tab under "Verify" in the sidebar (both roles).

Drop a record kit (a `.zkit` file or a folder), a grant file or a single record file onto "Drop a record kit or record file", or click to choose one; a kit in one file is read out item by item and checked, with no size limit. It is checked as soon as it is in. Anything else dropped there (an original itself, say) is answered at once with "This is not a record kit or a record file." and not checked; to check an original, put it in the "File" row below. A publish address cannot be dropped: type it in "Record content" under "Advanced options" and press "Verify now".

**Encrypted record package.** Dropped in, it is tried with each identity on this machine in turn (a key for each role of each identity). If one is the recipient, the package is opened and verified as usual, and its originals can then be taken out; if none opens it, it is refused with "This encrypted package is not for an identity on this machine"; a package changed, cut short or reordered is refused with "The encrypted record package is damaged or incomplete; it was not opened". Opening only computes with the private key: it signs nothing and spends no gas; a failure leaves no plaintext. An encrypted grant package is opened the same way under Verify grant and Add grant, and read as a grant package. An encrypted record package dropped anywhere else (others' ledgers, due diligence, grant checks) is refused with "This is an encrypted record package. Open it under Verify record".

**"File"** (marked "Optional", above "Advanced options"): choose a file, folder or Git repository ("Choose a file or folder", or drop it onto the row); with a kit in the box it is checked as soon as it is chosen; "Change" and "Remove" sit right of the name: a change computes only the file's check again, the kit's conclusion staying; a removal drops the check without verifying the kit again; a fingerprint under way stops at once, without a toast. The fingerprint is computed as "New record" computes it when signing: a file by the SHA-256 of its bytes, a folder by both path spellings, a Git repository by its current commit (a commit made after signing no longer matches). When a record in the kit has that work fingerprint, the line under the conclusion reads "File · Matches · record “…”" and that record under "Record by record" reads "Matches the file given"; otherwise it counts as one mismatch, "No record of this work in the package"; a file that cannot be read shows "Unreadable" and the reason, and is no mismatch. A large folder is fingerprinted in the background: the kit's conclusion comes first, with "Computing the fingerprint" on this row.

**"Advanced options"** (on its right, the record hash given, or "None"):

- "Record content": a local file or folder, or an `https://` publish address; what was dropped shows here too. An `http://` or other address turns the field red, with "Only https addresses are supported." on its name line.
- "Record hash" (marked "Optional").
- "Verify now": checks "Record content" again.

**The result card** opens with the conclusion: "N mismatches." when anything does not match; otherwise, for a kit, "Record kit intact, signatures valid" or "Record kit check failed: …" (with the file at fault); otherwise "All match". From a publish address, the line below reads "From https://… · N files · verified", with "Fetch again" on the right. For a kit, grant file or encrypted record package on this machine, the right holds "Take out originals" (see below); a single file has no such key.

Below the conclusion, only what fell short is listed:

| Row | What it can show |
|---|---|
| "Record kit" | When there are mismatches and the kit check failed: "Record kit check failed: …" |
| "On-chain state" | "Not compared with the chain" when the chain could not be read (including no network) or a network was not read; "Not added" when it could not be read and the kit's network is not added either |

Only each record's own anchors are checked: every log on the nodes is read as before, and only those whose claimed hash is one of the kit's entry ids are tested; the issuer's whole ledger is not read, so there is no ledger check result for it and no count such as "N not on chain"; each record's on-chain state is in "Records" below. This page has no "Audit". When the kit carries a grant, that grant is judged by the grant check's fast check; where it cannot be decided (an old-law grant, a continued ledger) it reads "Undecided" and "Pending", and is decided by "Audit" under "Verify grant".

**Mismatches**

- With any mismatch the card also says "See the error details and confirm with the sender before accepting.", and each one is listed under "Mismatch" in "Details". Each of these counts once: a failed kit check, a kit file that breaks the format, an entry file that could not be read or whose signature fails, a record not on chain, a record hash filled in that the ledger does not hold, and a file given whose work the kit holds no record of.
- A chain not read is no mismatch: when the chain read fails, no network is set up or no node answers, the "On-chain state" row reads "Not compared with the chain", records on a network not read read "Chain not read", and the conclusion follows the kit alone.


**Record by record.** For a kit, a grant file or a publish address, a "Record by record" group follows, one row per record: the record's name on the left ("Unnamed record" when it has none) and its on-chain state on the right: "On chain", "Not on chain" or "Chain not read". When the original's recomputed fingerprint does not match the record, the name has "Original in kit ✗" under it. When the kit holds no original, it has "Original in kit Missing". A match adds nothing. A record the kit's ledger deleted says "Deleted" on the right and "Deleted by entry #N" under its name (deletions read as Appendix C reads them; an invalid one deletes nothing); a note the ledger wrote on a record is shown under its row.

**When the kit's network is not added.** When a kit says which chain it is anchored on (see "Record kit") and that chain with its registry contract is none of this data folder's chains:

- The kit is still checked, and this data folder's chains are read: a record whose anchor is found on a chain read is "On chain" as usual, the others "Chain not read"; "On-chain state" reads "Not added".
- The card shows the chain's name and "Stated by the author".

**Which networks were read.** A chain of this data folder that could not be read this time is named on the card, with "Unreachable" or "Fingerprint mismatch". A record anchored on a chain that was read still reads "On chain"; a record with no anchor on the chains that were read then reads "Chain not read", not "Not on chain", since its anchor may be on the network not read (the chain a kit states is the one the author wrote to when exporting; for an author who moved chains, older records are anchored on an earlier chain). "Details" holds:
- the source, the entry count and the rejected entries
- the kit's result and "Networks read" (the networks read this time)
- the entry IDs, and the record kit ID with its verdict
- "Chain ID", "Registry contract", and "First anchor location": each record's first-anchor time, block number and transaction, the transaction in full
- with a file given: "File given" (its name, and whether it is a file, a folder or a Git repository), "Fingerprint computed" and "Matching record"
- "Result file", with this pass's result file path, or why it could not be written

**Take out originals.** "Take out originals" sits to the right of the result card's conclusion, and only for a kit, grant file or encrypted record package on this machine: a single file has none, and a publish address has "Fetch again" there instead. It can be pressed once the record package passes verification and holds originals matching their records (in a grant package, an original matching the granted work counts too). Otherwise it cannot, and it says why ("The record package did not pass verification", "No original matches its record"). Pressed, it opens a dialog:

- "Take out to" holds a folder: the one used last in this run of the app, else the Documents folder. "Choose folder" at the foot changes it through the system's dialog; "Cancel" is at the bottom left and "Take out" at the bottom right. Only "Take out" writes, in the background, and a notice then says "Took out N originals".
- The dialog lists the originals "Taking out" by name, with how many ("N originals"); those that do not match their records are listed by name with "Does not match its record; not taken", those the package lacks with "Not in the package; not taken".
- Matching: a single file, the SHA-256 of its bytes is the content recorded; a signed folder, its folder digest recomputed by the same method signing used is the content recorded, and the whole folder is taken out as it is; a folder signed on Windows by earlier versions (paths joined by `\`) is recognised too. Taking out reads the package again and judges again; it does not trust the verification's result.
- Names: each original gets back its name from the package's name table. A name that is not one valid file name (a path separator, `.` or `..`, a control character, a name the system reserves) is replaced by its name in the package, and the dialog says "Its name cannot name a file; the package name is used". A package path not in the kit form is refused: "A path in the record package is not of the package path form. Nothing was taken out." Two originals, or two names inside one folder, that would be one name on the disk of the chosen folder (on a disk that ignores case, names differing only in case count) refuse the batch: "Two originals would take the same name. Nothing was taken out."
- A name the chosen folder already holds refuses the whole batch, not a byte written: "The chosen folder already holds items with these names. Nothing was taken out.", naming which. What was chosen not being a folder is refused with "What was chosen is not a folder. Nothing was taken out." A link at that name in the chosen folder is refused with "This name in the chosen folder is a link. Nothing was taken out.", and nothing is ever written outside the chosen folder by following one. An original whose fingerprint does not match its record when checked gets "An original taken out does not match its record; the package may have changed meanwhile. Nothing was taken out."; a failed write gets "Writing to disk failed and was taken back. Nothing was taken out."
- Everything is first written into a staging folder inside the chosen folder and checked file by file against its fingerprint, then moved into place one by one; if any step fails, what was placed is taken back and the staging folder removed, and the chosen folder is as it was before.
- An encrypted record package, once opened, can be taken out the same way.

**The verification result file.** Each kit, grant file or publish address verified writes a result in the machine folder under `kits/verified/`, named `0x<sha256 of the kit's manifest file>.json`; verifying again replaces it whole.

- It holds when it was verified; the kit's verdict; the fingerprint of its manifest; each record's content fingerprint and earliest counted anchor (chain ID, registry contract, block, time, transaction); the chains and windows read this time. For a kit that does not hold, only its verdict is written.
- It is written when the kit does not hold too; when the kit holds and no chain was read this time (its network not added, no network set up, no node answering), it is not written.
- The file is plain, for other apps to read. Zikaron does not read it back, and it changes no verdict.

### Other ledgers

The "Look up a ledger" tab under "Verify" in the sidebar.

Fill in "Author address" ("Address book" inside the field, on its right, offers saved ones) and press "Read". The app looks for its ledger in the same four places as described under "Grant check", reads the entries and the identity in that copy, and reads their face table; no anchor is proved at this step. The ledger's state, its entry count, each entry's on-chain state and first anchor time, whether each grant was revoked and the due diligence's findings come once "Audit" in the page's "Ledger audit" group is pressed: the audit reads the whole ledger in the background (every anchor proved), giving way to whatever is done in front; until it has a result it reads "Auditing", then "Ledger status" (the result and the entry count) and "Audited to" (time and block) with "Audit again" on the right; if it cannot read, "Read failed" and why, with "Audit again". The result is kept on this machine and read back when the same copy is read again. The writing chain must be set up first (with only watched chains it does not read); every chain of this data folder is read at once (the writing chain, the earlier writing chains, the watched chains), a chain read first shows its part first, entries on a chain still being read read "Chain not read" for the moment, and once all are read the page is replaced by the result. Once the author address or the record content is changed and "Read" not pressed again, the conclusion below steps down.

- "Record content" (marked "Optional") under "Advanced options" can point to a record kit, grant file, ledger folder or https publish address, or be chosen with "Choose a file or folder" inside the field.
- Beside "Read" is "Add to address book" when the address is not in the address book, or "Remove from address book" when it is; they change only this machine's address book.

**"Overview"** opens with "Not audited" before the audit and the ledger check result after it, with "<author address>" below it, "· N entries" added after the audit; with no ledger content, it reads "Not obtained" before the audit and "Anchor proofs only, no ledger" after it. Three figures follow ("Last on chain" only after the audit, "Not audited" before):

| Figure | Shows |
|---|---|
| "Record count" | Not counting deleted records |
| "Grant history" | How many grants |
| "Last on chain" | The date and entry number of the last thing put on chain ("<date> · #N") |

- Where the ledger came from is under "Ledger source" in "Details", and after the audit its "Check result". When a place could not be read or none had the ledger, the overview adds a "Ledger source: …" row, and each place that could not be read is given with its reason ("… could not be read: …").
- If none of the four places has the ledger, it says "No ledger content yet: provide a record package or publish address", and the record and grant counts read "Not obtained" rather than 0.
- Further down, the "Grant history" group has one row per grant: the record's name, with its first anchor block time (after the audit) and its validity on the right ("No grants yet" when there are none). After the audit, for a grant carrying the revocation member whose revocation could not be decided (notices not read, a notice not counted, a notice input that does not apply), the row adds "Revoked or not unknown: …" naming the chain and the cause; it is never read as not revoked.

**"Entry list"** lists the entries of the other ledger's copy one by one; click a row for a read-only detail. Each entry's first anchor time and on-chain state come with the audit, and an entry the copy holds whose counted anchor the chain does not show reads "Not on chain". Deletions are read the same way as in your own ledger (Appendix C). When the audit could not read a network, "Overview" names it with "Chain not read"; an entry with no anchor on the chains that were read gets a grey light, and its detail's "On-chain state" reads "Chain not read", not "Not on chain".

### Due diligence

A User does due diligence on the "Look up a ledger" page, which has more under "Advanced options":

- "Record hash" (marked "Optional").
- "Validity needed" (marked "Optional"): "From (seconds)" and "To (seconds)".
- "Save snapshot" (see below).

After the audit, below the overview comes a "Grant conflict check" group, which tells you whether the period you need overlaps active grants the author has already issued. It checks only when both "Record hash" and "Validity needed" are filled in; otherwise it shows "No record entered; not checked" or "No period entered; not checked".

- Overlap, in red: "N active grants overlap this period".
- No certain overlap, but grants whose revocation is unknown overlap the period: neither red nor green, "N grants overlap this period whose revocation is unknown; not decided".
- No overlap, in green: "No active grants overlap this period".

After the audit, "Details" at the foot of the page also gives the "Key lineage" (the keys the author's ledger has used, from its first) and "Key handover": each change of key and each handover of the author's ledger is one line in the latter, with the entry's number, whether it changed the key or handed the ledger over, and the key it went to.

"Save snapshot" opens a dialog of that name: "Snapshot location" is the folder used last in this run of the app, else `kits` in this data folder, else the Documents folder; "Choose folder" at the foot changes it; "Cancel" is at the bottom left and "Save snapshot" at the bottom right. "Save snapshot" writes the last due diligence's audited result (press "Read", then "Audit") there as `snapshot-<first ten characters of the address>.json`. When the audit's result was kept before this start and its full reading is not held, the key is grey and its hover says "Click Audit again to read it in full.". A snapshot is not proof.

---

## 10 · Alerts

### Alert list

"Alerts" in the sidebar. Only what needs action is listed, one matter per row: a light (amber or red), the item and its current state. The "Pending" and "Queue backlog" rows have "Put all on chain" at their right, which sends everything that can be sent. Every other row can be clicked as a whole and goes to the page where it can be dealt with, opening the relevant part (for example the ledger check card, or the grouping by issuer). With nothing to deal with, the card holds a check mark and "Nothing needs your attention".

| Recorder | User |
|---|---|
| "Pending" | "My grants expiring" |
| "Queue backlog" | "Grant revoked" |
| "Grants expiring" | "Ledger handover" |
| "Ledger check result" | "Upstream issue" |

- When "Pending" and "Queue backlog" say the same thing, they are merged into one row.
- **"Grants expiring"** and **"My grants expiring"** count grants whose validity ends within seven days, by chain time only; "My grants expiring" also counts expired ones (then red). Grants without chain time are left out, not guessed.
- The whole-machine backup is not on this page. Its state is under "Last backup" in Settings › Local data, and in the "Whole-machine backup" row of the setup check on the About page.
- **"Grant revoked"** is red and **"Ledger handover"** amber.
- **Revocation watch** alerts come at the end of the table, one row each. Each is named "Revocation watch", is red, and reads "Held grant revoked · <record>" or "The issuer's ledger was handed over to a new key"; clicking it opens My grants. They are listed only in the session that found them (the "Grant revoked" and "Ledger handover" rows count only these); after a restart they are gone, though a revoked grant still shows "Revoked by issuer" in My grants.
- When a restore from a whole-machine backup moved aside old files that cannot be opened, an "Old data" row (amber) says where they went, for this session.
- The number next to "Alerts" in the sidebar counts the rows on this page.
- An entry included on chain that the ledger check has not read as anchored is read again every 15 seconds; after ten minutes this stops by itself, and the page shows a "Ledger check result" row (yellow) naming the entries and whether anything reads again by itself (the periodic self-audit, when on). Any later ledger check that reads them as anchored removes the row.
- When a node did not answer and the chain was not read in full, the "Ledger check result" row is yellow and names the nodes; it opens Settings › Network.
- The full message from the last failed chain read is under "Details".

**How alerts reach you.** Alerts travel as a window attention request plus a toast. When one of these newly appears, the window asks the system for attention once and an alert toast appears:
- for the Recorder: "Grants expiring", and "Ledger check result" when the chain is broken;
- for the User: "My grants expiring" (expired ones included), "Upstream issue", and revocation watch.

The toast reads "Alert: " and the row's name, followed, where it applies, by the grant or issuer it is about; revocation watch reads "Alert: Held grant revoked" or "Alert: The issuer's ledger was handed over to a new key". When several arrive together it names the first and adds "N more alerts: see Alerts". Other amber and red rows (for example "Pending" and "Queue backlog") show only on this page and in the sidebar count, with no alert, and the whole-machine backup never alerts. While the first-run wizard is open, nothing is toasted.

- Each matter alerts only once; the alerts already given are remembered in the data folder's settings. If the situation changes (a new deadline, the ledger broken somewhere else, new entries in an upstream ledger), it counts as a new matter and alerts again.
- Network errors never alert; when a sync could not read, the status line shows "Sync failed".
- There is no setting to turn alerts off.

---

## 11 · Settings

"Settings" in the sidebar opens a list of eight sections; click one to open it. Both roles have the same sections.

| Section | Contains |
|---|---|
| "Language and time" | Interface language and time zone |
| "Display" | Light, dark or follow the system |
| "Identity key" | Identities, passcode and key backup |
| "Network" | Nodes, registry contract and publish address |
| "Notifications" | How often the ledger is checked, or grants re-verified |
| "Local data" | Encryption, backup and data folder |
| "Command line and AI control" | Terminal and AI agent automation |
| "About" | Version and setup check |

**Where settings are kept**

- Appearance and the last language chosen are kept on this machine. They apply to every identity and are used on the passcode gate too. Auto-lock, the record of the last whole-machine backup, "Proxy", "Putting on chain from the command line" and the command line's two switches are kept on this machine as well, shared by every identity, all encrypted and read only once unlocked (see Appendix B). The chains a data folder watches are kept by each data folder. The network last chosen in the wizard is kept here too, but it only decides which choice a new identity starts on; each identity uses its own network.
- Everything else is kept in the current data folder. Without a data folder, or when it is read-only, these cannot be changed: the page stays as it was and a toast gives the reason.

#### 11.1 Language and time

- **"Language"**: "中文" or "English". The choice is kept on this machine (the passcode gate and the first-run wizard use it; the first-run wizard switches it too) and, with a data folder open, in that folder's settings; a data folder that can only be read refuses the change.
- **"Time zone"**: "Follow the system" (the default) or "UTC". Every moment in the window is written in this zone, with no zone mark.
  - Every time in the window is shown in it. The full form is `2026-09-24 23:46:12`; narrow places show only the date or `MM-DD HH:MM`.
  - If the system time zone cannot be read: "The system time zone could not be read; times show in UTC".

#### 11.2 Display

"Appearance": "Light" (the default), "Dark" or "Follow the system". It takes effect at once.

### Identity and keys

Settings › Identity key.

A card at the top shows the current identity's name and its role and kind. "Copy address" copies the current role's signing address. The card's three readings:

| Reading | Meaning |
|---|---|
| "Identity address" | The current role's root (see "Root and key in office" in section 1); when its key cannot be found, the reason: "No signing key yet" or "Key not in this machine's key store"; for the empty role of a local-key identity, "Unoccupied", and a note at the top of the page reads "This key is already used by the other identity. This identity cannot sign and has no data folder." |
| "Writing chain" | The name of this data folder's writing chain (the local test chain's name in a test-mode data folder); with no writing chain yet, an amber "No network set yet". The signing key's gas balance on each chain is under each chain's group in Settings › Network |
| "Backup status" | "Recovery phrase confirmed, key file exported", "Recovery phrase confirmed", "Key file exported" or "Not backed up"; when the exported key file is not on disk right now, "Marked as backed up, but the file is not there now" |

**The "Passcode" group**

- **"Change passcode"**: one field at a time: the current passcode, the new one, the new one again; a field filled moves on to the next by itself, and the last is changed with "Change passcode". A new passcode the rules refuse is said at its field. The toast reads "Passcode updated". A wrong current passcode counts as a wrong try.
- **"Auto-lock"**, and while auto-lock is on, **"Idle time"** below it (see 5.2).
- With no passcode yet, the group has only the "Passcode" row, reading "No passcode yet", with "Set passcode" at its right.

**The "Export" group**

- **"Export key file"**: a standard keystore file for use in other wallets. A key file exported from the primary identity (either role) also recovers the passcode at the gate. Steps:
  1. Enter this machine's passcode.
  2. Enter a file password in "Password" (hint "At least 8 characters") and again in "Confirm password". The strength reading is only a guide and never blocks you.
  3. Choose the folder under "Saved to" and press "Export key file".
  - The file can be read only by you. The app reads it back to check it; only then does it say "Key backed up to …" and update the backup status.
  - The row is unavailable while the current role has no signing key.
- **"Show recovery phrase"**: after you enter the passcode, the 12 words are shown. "Hide and close" clears them. A local-key identity has no recovery phrase: this row is unavailable, noting "No recovery phrase for this identity. Back it up with a key file."

**The "Identity" group**

- **"Primary"**: "This identity" when the current identity is primary, else the primary's name, with "Set as primary" below. The primary identity is the one whose recovery phrase or exported key file recovers the passcode.
  - On the "Set as primary" card, enter this machine's passcode and press "Set as primary".
  - The old primary becomes a secondary identity. Every key and all local data are re-encrypted under a new master key; the passcode stays the same. The change happens completely or not at all.
  - A local-key identity imported from a raw private key must export its key file before it can become primary.
  - It is refused while a data folder is not where it should be (an external drive not connected) or while background writes are running. Try again later.
- **"Switch identity"**: its right side says how many there are ("N in all"); with only one identity it reads "Only one" and cannot be pressed. The card it opens has one row per identity: its name and kind (the primary one followed by "Primary"), "Switch" at the right, the one in use marked "In use"; every identity's two full addresses are under "Details" at the card's foot. Only "Switch" actually switches, into the role that identity was in when last left (its first role if never). The switch runs in the background (the status says "Switching identity") and the window does not stall; the new identity's pages replace the old ones in place once read. Switching to another identity on the way, the last one asked stands; a switch that fails says why and stays on the identity it was.
- **"New identity"**: an optional "Label", then under it "Network" for the network this identity uses, then generate, write down and check 12 words, as in wizard step 2.
  - "Network" lists "Ethereum mainnet/OP Mainnet/Base" and "Custom" alone, with a "Test mode" switch under it (on, it is the three testnets Sepolia, OP Sepolia and Base Sepolia and the menu greys); the one this machine last chose in the wizard is selected first, the first row if it never chose, and an OP Mainnet or Arbitrum One chosen before shows, and is chosen, as the first row.
  - The chosen network fills both roles' data folders of this identity; both roles use it.
  - With "Custom", this identity's data folders have no network, and reading the chain or anchoring says it is not configured; add the chain under "Settings › Network" with "Add network", then press "Make it the writing chain" in its group. Settled in one role, the other role takes the same network when it opens; other identities are not affected.
- **"Import key"**: three tabs, "Recovery phrase", "Private key" and "Key file".
  - Recovery phrase: 12 boxes; the whole phrase can be pasted.
  - Private key: 64 hexadecimal digits, with or without 0x.
  - Key file: drop in the keystore file and enter the "Key file password".
  - For a private key or key file, choose "Import as which identity" ("Recorder" or "User"). The key fills only that role; the other stays empty.
  - On a machine with no identity yet, the imported one becomes primary. A private key then exports its key file as it is imported: the form adds "Password" (hint "At least 8 characters"), "Confirm password" and "Saved to", and the identity is created only after the exported file is read back and checked. Left empty, it is refused with "This identity has not exported its key file.".
  - An optional "Label", and "Network" as for "New identity". Press "Import identity". Opened from the wizard, the form has no "Network": wizard step 3 decides it.
  - Imported where identities already exist, it is secondary and cannot recover this machine's passcode. An identity already on this machine is not imported twice, but if its keys are missing, importing it puts them back.
  - An imported identity cannot write until its ledger has been checked against this key's records on chain (see "Fetching the ledger" under "Storage").
- **"Rename"**: change an identity's label. It only helps you tell identities apart and affects no verdict.
- **"Change key"**: gives the current role a new key in office; the root stays. Pressing it asks two things first, then how.
  - With entries not on chain yet, the card is titled "Put them on chain, then change the key" and says how many are "Pending"; "Go to pending" closes it and goes to "Pending" on the records page. With entries written since the last check, a check runs first and the change goes on once it finishes.
  - With a chain of the basis whose succession book doesn't read, the card is titled "The succession book doesn't read on a chain" and lists the chains; "Check again" reads again. A key doesn't change without the book.
  - With a face entry not seated yet, or a chain whose book doesn't hold the key in office under the root, the change doesn't start and the card says so: sign it again or enter the book on the Persona page. A chain whose book isn't entered can't be entered once the root key is gone.
  - **"Key made on this computer"**: the new key is on this machine. Choose "Where the new key comes from": "Same recovery words" (the next generation of the same words; press "Start") or "New recovery words" (press "Next": a new set shown, written down and checked). An identity without recovery words (imported from a private key or a key file) has no such way; it changes key by "Key at a given address" only. The card then has four steps, "New key", "Write the change", "Old key's balance" and "On every chain", each with where it stands:
    1. "New key": the next key's address is on the card; press "Continue" and the old key declares it in the succession book on every chain.
    2. "Write the change": press "Continue" and the change is written.
    3. "Old key's balance": the new key pays the fees of putting on chain and taking up, and with too little balance the card reads "New key's balance too low". Send some yourself, or press "Send from old key" to move the old key's balance to the new key chain by chain ("… ETH to the new key"; too little to pay for the transfer reads "… ETH left, too little to pay for a transfer"; a bare number on a chain you added). On networks that also charge an L1 data fee, such as OP Mainnet and Base, twice the fee read then is set aside, and what is not used (usually far less than a cent) stays with the old key; when a transfer does not get into a block because that fee rose, pressing again replaces it at a higher price, and slightly less arrives; if the node still says the price is too low, press again once the earlier transfer is on chain or the nodes have dropped it.
    4. "On every chain": press "Continue" and the new key puts the change on every chain of the basis; then press "Take up": the new key takes the seat up in the succession book, the home chain's first, then the others. Until then, signing and revoking are refused ("The key change hasn't been taken up in the succession book.").
  - **"Key at a given address"**: the new key's private key is elsewhere. Fill in "Next key address" (not an address, the cell is red and says the form, "Next" grey with the same words) and press "Next" to check it: this ledger's root and keys it has used, keys held by an identity on this machine, addresses that sent anchors on the basis's chains and addresses the succession book has entered are each refused by name. Holding that key is not asked. Then check "Next key address" and "How" and press the solid red "Confirm key change". The card then has three steps, "New key", "Write the change" and "On every chain": the old key declares the new one in the succession book, writes the succession and sends it to every chain of the basis. Once written, only this address's private key can go on writing and this computer is read-only; the old key pays the fees, and this can't be undone. Until they take it up, revoking stays with the current key.
  - **The other side takes up**: once the new key's holder has the ledger, with the succession on chain and the book naming their key in office, their "Change key" card shows "Take up"; the new key pays. Not taking it up doesn't touch the ledger, but whoever reads the book still gets the old key.
  - A chain not read stops it ("Couldn't read chain N", then "Check again").
  - New recovery words go by identity: the new words take the old ones' place only when both roles have changed; until then the card reads "Keep the old words: one side of this identity is still on them." A role with no ledger yet gets a new address, which the card says beforehand.
  - The key replaced stays in the key store only to open what was sealed to it; it signs nothing more. Removing it does not touch the ledger.
  - A key that goes on chain at the press, with no card to confirm after it, is red: "Continue" declaring the new key, "Take up", "Send from old key" and "Send the old key's balance", "Confirm key change". Beside sending in or on, the next step's key ("Continue" or "Take up") is the secondary one.
  - "Cancel key change" drops what is not written yet; "Later" closes the card, and it goes on from there next time.
  - When the book was already told a next key and the change is given up (or the card was closed), the declaration still stands on chain and whoever holds that key could take it up and be the key in office. The card says so ("the key in office's declaration of a next key still stands") with "Withdraw declaration": it points the declaration at an address no one can take it up from (`0x…dEaD`); the transaction is visible on chain. "Cancel key change" on a change to a given address withdraws at once; the card waits for the withdrawal to land before reading the chain again, and then says "Declaration withdrawn.". Once the other key has taken it up, the card says so and nothing on this machine can undo it.

New and imported identities are secondary. The exception is a machine with no identity yet, where the first one created becomes primary.

**Deleting an identity.** "Delete identity" at the bottom:

- **The primary identity cannot be deleted directly.** First make another identity primary ("Set primary"). If it is the only identity, create or import another one first.
- **Deleting a secondary identity**:
  - The card states the consequence ("The ledger can no longer be continued" for a Recorder, "Grants under this identity will no longer be yours" for a User) and lists which roles' ledgers already have entries.
  - Enter this machine's passcode and press "Delete identity".
  - Only the keys in the key store and the identity's registration are removed. The data folders are kept, and so is a key another identity on this machine still uses (when a ledger's key was changed to it).
- **An identity whose key in office was never backed up cannot be deleted** (after a key change, the old key's file does not count; nor do the recovery words for a role whose key does not come from them, which needs that key's own key file), unless one of its ledgers has already gone from that key to a given address: "This identity is not backed up and cannot be deleted." and "Back up the key or confirm the recovery phrase first. A recorder can also change the key to a given address in Settings."
- A Recorder should first change the key to a given address (see "Change key" below); otherwise a new key cannot continue the ledger.

**"Details"**

- The current role's "Identity address" (root), "Key address" (key in office) and "Key generation", with the key in office's "Public key" on the next row and a copy icon: what someone fills in to encrypt a record package to you (see "Record kit"). Both roles' full addresses ("Unoccupied" for an empty role).
- "Backup file": when the key file was exported, if it has been; another row says whether that file is on disk right now: "The file is there now", "Marked as backed up, but the file is not there now" or "No key file has been exported".
- "Created": the date this identity was created, or "Not recorded".
- "Saved to": "This machine's key store (passcode encrypted)".
- Derivation paths, for recovery-phrase identities only.
- The identity list file.
- "Signing domains", and "Content kinds this identity signs" in its current role: a Recorder signs entries (`entry`) and sends anchor transactions (`anchor`); a User signs entries in its own ledger and sends anchor transactions.

#### 11.4 Network

**Overview**: one card says how many chains this data folder has and how many are online, as "3 chains · 2 online", or "3 chains · all online"; with one chain, "1 chain · online" or "1 chain · not online"; before any chain is read, "N chains · Not read"; with no chain yet it is an amber "No network set yet". On the right, "Read chain" reads every chain at once, checking the three required contracts on each, and reads the signing key's balance on each chain; with no chain it cannot be pressed. A chain is online when its registry contract reads on a node and is the pinned build; a chain not read yet is not counted online.

**One group a chain**: the writing chain first, then the earlier writing chains, then the watched chains in the order they were added. A group's head gives the chain's name, "Chain N", its standing ("Writing chain", "Earlier writing chain"; "Test mode" for a data folder in test mode; a watched chain has none) and its online badge:

- "N nodes agree", or "Only 1 node responded; no cross-check"
- "Unreachable": no node answers, or a node answers for another chain
- "no contract at this address", "not the pinned build": what was read of the registry contract
- no badge before the chain is read

A watched chain's head has "Remove" on its right. In a group:

- The node list: one row per node, the key at a row's end removes that node; in "Add node" below, write `https://…` and press "Add" or Return, and it is kept on this chain alone. An address with spaces in it ("A node address has no spaces"), one already listed ("This node is already listed") or one that does not read is not added; the cell turns red, with the reason on its name line. Changing a watched chain's nodes voids only that chain's online reading; changing the writing chain's or an earlier writing chain's nodes starts the readings and the self-audit over.
- "Log index nodes": a part of its own below the node list, saying "Used only to read logs". A node here is asked for logs, its own head and its chain ID alone; receipts, transactions, blocks, balances and contracts are asked of the nodes above as before. One row per node, the key at a row's end removes it; in "Add log index node" below, write `https://…` and press "Add" or Return. An address that does not read is not added; the cell turns red, with the reason on its name line. When a chain has a log index node, a read of logs first asks it once for the whole range, and what it reads stands, not counted as single-source; the logs it gives are used as given, not checked one by one against the nodes above, and a log it leaves out goes unnoticed; when it does not connect, refuses, answers for another chain or answers out of shape, the nodes above are asked as "How the chain is read" says; when its head is behind, the nodes above answer the blocks past it; a log query naming no contract address is put to it alone: when its head is behind, even short of the read's first block, the read waits for it to catch up, and if it is still behind when the wait runs out the read is not complete, its words saying the index is behind, and the nodes above are not asked instead. A log index node the preset gave is used only while the chain's nodes hold a public node; when they are all on this machine or a private network it is not asked, and its row says "Not in use · this chain's nodes are all on this machine or a private network" ("Not in use · no nodes set up for this chain" when the chain has no nodes yet); a public node added makes it used again. One added by hand is always used.
- "Registry contract", which can be copied; below it a "Gas balance" row: the current role's signing key's balance on this chain (in ETH on a preset chain, a bare number on a chain you added; amber when 0), "Not read" before any read, or "This read failed: …" with the reason. On the writing chain this row and the sync toast show the same reading, read again each time "Last synced" moves on and each time putting on chain, sending, a withdrawal notice or a key-change step lands; other chains are read on "Read chain", and again whenever a transaction lands on that chain.
- In the writing chain's group: when a read found nodes giving no answer, nodes differing, rows the self-audit did not prove, or nodes refusing, each is under a "What each said" fold; when the last read failed, "This read failed: …" with the reason.
- A watched chain's and an earlier writing chain's group also has "Make it the writing chain", which opens the "Move chain" card (below). A data folder in test mode does not have it.

**Depositing ETH across chains.** The writing chain's group has a row "Deposit ETH to …" for each layer-2 chain this chain has an official bridge to: Ethereum mainnet to OP Mainnet, Base and Arbitrum One, Sepolia in test mode to OP Sepolia and Base Sepolia. With the target chain not yet added to this data folder the key reads "Deposit ETH" and cannot be pressed, beside it "Add OP Mainnet or Base or Arbitrum One first"; with a deposit on the route in flight, no contract at the bridge's address, or the chain not read, the key cannot be pressed either and the reason is beside it.

- Pressed, it opens the "Deposit across chains" sheet: "From", "To", "Route" ("… official bridge"), "Arrives" ("Usually within N minutes"; to Arbitrum also "run by Arbitrum"), "Transaction" ("1 to sign on …"), "Fee cap", and below an "Amount" field (ETH, at most 18 decimal places) whose "All" is the balance less the fee cap, "Available …" beside it. An amount entered is priced at once, and why it cannot be is written under the field; "Deposit" signs and sends, "Cancel" closes the sheet.
- The deposit is written to the data folder's record before it is signed and its transaction hash once signed, then it is broadcast; once sent a notice says "Deposit sent · amount to chain".
- Each deposit in flight is a row, "amount into chain" and its state: Signing; Sent · waiting to be on chain; On chain · waiting to arrive; Overdue · check the transaction in a block explorer; Reached … · not credited; Failed · the execution on … reverted; Could not read · the reason. An overdue or uncredited row has "Copy transaction hash". While the window is open the rows are read again every 30 seconds; on arrival a notice says "Deposit arrived · chain" and the row goes.
- A deposit whose record was lost is taken back on the command line with `chain-bridge-list --scan on` or `--tx` (chapter 12).

While REST API mode is on, each group has a "REST API" card below it, listing that chain's rows alone and adding to that chain alone (see below).

**"Add network"** is a row after the groups, opening the card of that name:

- Tabs at the top: the presets "OP Mainnet" and "Base" (every cell filled in, the nodes and the log index nodes can be changed; one this data folder already has is not shown) and "Custom". A data folder in test mode has "Custom" alone: it adds a chain of one's own to watch, never a preset or a testnet of the table.
- The custom cells: name, chain ID, start block, RPC nodes (one per line), log index nodes (filled in when the chain ID and registry contract typed are a chain of the deployment table, left empty when the nodes are all on this machine or a private network; it can be changed or cleared, and one cleared is not filled in again), and the three contracts (registry contract, revocation contract, succession book; filled in with the addresses the deployment table gives for the chain ID typed, or the Ethereum mainnet ones for a chain the table does not hold; a change of chain ID refills the cells not edited; editable). A start block earlier than the block a preset contract was deployed at is read from that block.
- "Next" checks the three contracts one by one on that chain, a bar moving on the key and at each row's end meanwhile: with all three passing, the chain is kept as a watched chain, the card closes and the chain's group appears on the page; with one not passing (no contract at the address, not the pinned build, the node answering another chain id than the one typed, no node answering), its row turns red, one sentence at the top of the card says which one and how, and "Next" cannot be pressed; changing any cell takes that sentence and the red away, and it can be pressed again. A required cell left empty only turns red.
- This card takes no REST API; once the chain is kept, add it in that chain's "REST API" card (Base URL and API Key together).
- When a verification result shows the chain the author names as not added, that row's "Add" opens this card too, with the chain id, registry contract and start block the author gives already filled in.

**The "Move chain" card** has three rows: "Writing to", "Moving to", and "Anchored first" ("N, anchored to …", listed only when there are entries to put on the new chain first). Opening it starts a self-audit when the self-audit is not in step, and "Move here" waits until it is; when it is not because a node did not answer, the card names the nodes, and the move waits until they respond or are changed; a batch in flight greys it. The new chain's queue takes every succession and migration of this law, in ledger order, and before them, for a ledger that continues an old-law ledger, that ledger's closing succession; entries already anchored on the new chain or already queued for it are not counted again. The other entries stay on the old chain, which becomes an earlier writing chain and is read as before. Moving back to an earlier writing chain puts nothing on it that is already anchored there. With no entry in the ledger yet, the old chain becomes a watched chain. Once moved, the card closes and the two groups' standings change places. A reader that scans the new chain alone cannot find the anchors of the entries before the move; this app reads every chain of the data folder and finds them all.

**"Reading and anchoring"** is one card of four rows:

- "Most requests per node": its cell takes a whole number from 1 to 1000 (256 by default); "Set limit" keeps it in this data folder's settings, stored with the node list, and the command line and AI apps read the same number. A number outside that is not kept, and the line over the cell says "A whole number from 1 to 1000". At 1 no range is cut.
- "REST API mode", a switch, off by default. While it is on, each group has its "REST API" card: each REST API is a node just as an RPC node is, in the same agreement, single-source reading and chain scan; switched off, its rows stay and none is asked.
- "Auto put on chain", a switch, off by default, kept separately for each data folder; see "Pending queue".
- "Proxy" (below).

**The "REST API" card:**

- Etherscan (its V2 API), Blockscout, and services that answer as Etherscan does are supported, known by the Base URL's host.
- One row each: the service, the Base URL, and "Key ••••" with the key's last four characters; when this machine keeps no key for it, the row says "No key on this machine"; an Etherscan row is then not asked and is named once in the reading, and any other is asked all the same. The key at a row's end removes the row, and this machine's key for it too once no other chain uses the service.
- At the card's foot, fill in "Base URL" (`https://` only, no query) and "API Key", and press "Add". One service (one host) counts once on a chain: one already listed whose key this machine keeps is refused, "This service is already listed; one service counts once" (on the "Base URL" name line); only Etherscan must have a key: its "API Key" left empty with no keys file to take it from only turns that cell red; for any other service it can be left empty, and the service is asked with no key in the address and says for itself if it wants one; a key with spaces in it gets "An API key cannot have spaces in it"; one already listed whose key this machine does not keep has its key kept and its row left as it is.
- The key is kept in this machine's encrypted machine settings, never in the ledger, and the whole-machine backup carries it; a saved key is never shown again. Another machine opening the same ledger shows "No key on this machine" in the REST rows; add the row's Base URL once more there.
- The key can also be left out: start the window with the environment variable `ZIKARON_REST_KEYS` naming a keys file (the form the command line's `--rest-keys` takes: one `<service> <key>` a line, the service a host or `etherscan`, `blockscout`, `etherscan-like`, blank and `#` lines left out), and a service this machine keeps no key for is asked with the file's; leave "API Key" empty when adding, and the row says "Key from the keys file given at start". A key this machine keeps comes first; the file's keys are written into no settings, backup or reading, and never shown. A window opened straight from Finder or the Start menu carries no environment variable and cannot use it; start it with the variable (on macOS, for instance, `open --env ZIKARON_REST_KEYS=<file> <app>`). When the file cannot be read, is not UTF-8, or has a line that is not "service key", the red strip above the card says which, the file is not used at all, and the rest goes on.
- A question a service cannot answer (such as Etherscan's balance at a given block) gets no witness from it: the reading says single source as it is, with "the service does not serve this request".
- A REST row is asked every question the RPC nodes are, at once; its head is the block its service has indexed, and the head a read takes is the lower of the first two nodes' heads. Every read asked of several nodes is asked of all of them at once and stands once two give the same answer; the others are not waited for and what they bring later is not used. Etherscan is asked at most three questions a second.

**Buttons**

- **"Read chain"**: reads every chain at once, and the signing key's balance once.

**Node connections.** A node address starts with `https://` or `http://`. For https nodes, the certificate and host name are checked on every connection; if the certificate fails, the chain cannot be read. When a node refuses or a connection fails, the message names the cause (rate limit, credentials needed, wrong network, certificate, timeout and so on), with the node's own words under details. When a node's address resolves to several IP addresses, each is tried; every question has one overall deadline that covers connecting, sending and reading; a rate-limited node is asked again after waits from one table. An access key inside a node address (in its path or query) never appears in any message, detail or log.

**"Proxy"**: how connections to nodes go out, one setting for every identity on this machine; checking for and downloading updates reaches the release page this way too. Nodes on this machine (`localhost`, `127.0.0.1` and the like) are never reached through a proxy.

- **"System"** (the default): follows the system's proxy settings: first the automatic configuration script (PAC) at the address the system names, then the proxies and exceptions typed into the system. The system's "automatically detect proxy settings" (automatic discovery) is not read: the app never looks for `wpad` by name, and a system with only that switched on counts as one with nothing set (straight); to use a proxy such a network gives, enter its configuration script's address or the proxy in the system. The app fetches the script itself (never through a proxy; at most 1 MiB within 5 seconds): an `https://` address from anywhere (its certificate checked); an `http://` address only on this machine, a literal loopback address (`127.0.0.0/8`, `::1`) or the name `localhost`, judged as written with no lookup. An `http://` script on another machine is not fetched, nor one a redirect points to on the way; the way goes without it (`PAC_REMOTE_HTTP`), and the remedy is an `https://` address or the proxy entered under "Custom proxy", whose address is on the line `PROXY host:port` of the script opened in a browser, or the network's administrator can give it (so nobody on the network can hand in a script; a remote `http` configuration script used before upgrading is no longer used after). A `file:` script is not read. The app runs the script in an isolated JavaScript engine (QuickJS): only the standard PAC functions, no network, files, modules or timers, at most 2 seconds, 8 MiB of memory and 512 KiB of stack a run; name lookups the script asks for are answered outside it, at most 1 second each. The script sees a node's scheme, host and port, never its path (where an access key often is). The ways the script names are tried in turn until one connects; `SOCKS` tries SOCKS5, then SOCKS4. A script that cannot be used leaves the way without one; when that way does not connect either, the failure's next step says the script's trouble and the way out (nothing is said when it connects, and there is no status line for it): a remote http script, "Proxy script is on remote http; not used. Set a custom proxy."; not fetched, "Can't fetch the proxy script. Start your proxy app, or set a custom proxy."; any other, "Proxy script failed (code). Set a custom proxy.". The command line says the same on its error line, with `--proxy` as the way out. The codes: `PAC_UNFETCHED` (not fetched), `PAC_SCHEME` (not an http/https address), `PAC_REMOTE_HTTP` (an http address on another machine), `PAC_TOO_LARGE`, `PAC_FAILED` (an error, or it does not parse), `PAC_TIMEOUT` (ran too long), `PAC_MEMORY` (memory or stack ran out), `PAC_NO_FUNCTION` (neither `FindProxyForURL` nor `FindProxyForURLEx`), `PAC_ANSWER` (its answer does not read). Where each system is read: macOS, the network configuration; Windows, the current settings as the system answers them (the machine's when it sets one for every user); Linux, the desktop's stored settings first (KDE's `kioslaverc`; GNOME, Cinnamon and MATE's GSettings), then `https_proxy`, `http_proxy`, `all_proxy`, `no_proxy`.
- **"Off"**: always connects directly.
- **"Custom proxy"**: fill in its cells: the type (HTTP; HTTPS, with TLS to the proxy too, its certificate checked; SOCKS5; SOCKS4), host and port, and for a proxy that asks who you are, the user name and password (as they are: no `%40` or `%3A` for `@` or `:`; SOCKS4 has a "User ID" cell only); press "Save". The port takes a whole number from 1 to 65535; a cell that is wrong is framed red with its reason on its name line (a password with no user name: the user name cell only framed red), and "Save" cannot be pressed. A whole address copied from proxy software (`socks5://user:password@host:port`, or `host:port`) pasted into the host cell is split into the cells; an address typed into the host cell is split once the cell is left, never mid-way; a user name or password the address does not carry stays in its cell. The password is kept in the encrypted machine settings; once saved its cell stays empty and its name line says "Password set". Saving with that cell empty and the same type, host, port and user name keeps it; change any of them and the password does not go along (it is never given to a proxy it was not given to), so type it again. Private (`10.x`, `172.16`–`172.31`, `192.168.x`), link-local (`169.254.x`, `fe80::`), this machine's and `.local` nodes never go through a custom proxy.
- **A proxy that asks for credentials**: when a proxy asks for a user name and password and none were given, the message says so ("The proxy asks for a user name and password", `PROXY_CREDENTIALS_MISSING`); when it refuses the ones given, it says that (`PROXY_CREDENTIALS_REFUSED`); either way the next step points at the custom proxy's user name and password cells. Following the system with a system proxy that wants a password is the same: enter that proxy with its user name and password as a custom proxy. The command line answers `E_UNREACHABLE` with the same `token`, and says how `--proxy` carries credentials.

With a VPN: a VPN that tunnels all traffic needs nothing here; one that only sets a system proxy (an automatic configuration script included) works with "System"; if nodes still cannot be reached, enter the proxy address the VPN gives under "Custom proxy".

**"Published address".** The https address where you intend to put record kits online:

- Only `https://` is accepted; anything else gives "Only https addresses are supported."
- The app does not upload anything. Put the record kits on that static host yourself.
- Publishing takes a record kit as a folder (export it with "Export as a folder" on). Comparing a kit in one file says "A record package in one file is not published at an address; to publish, export it as a folder."
- The "Published address" row has "Edit" on its right, which opens a dialog for the address; press "Save published address". The "Check publication" row below is always there, and cannot be pressed until an address is saved. It opens the "Check publication" dialog: "Record kit to compare" is filled in with the newest folder record kit in this data folder, "Choose folder" at the foot picks another, and "Check" at the bottom right fetches the kit from the publish address file by file and compares it with your local copy:
  - "Published": "All N files match."
  - "Publication incomplete": "N files missing, M do not match.", listing the missing and mismatched files.
  - "Cannot reach the published address", with the reason.

**Watched chains.** Each data folder keeps its own; another data folder reads none of them. They are only for checking other people's material: "Verify record", "Look up a ledger", grant verification and due diligence read the writing chain, the earlier writing chains and every chain here; writing the ledger, putting on chain, the balance and the ledger check use the writing chain alone. A chain is kept once in a data folder. Its chain id, registry contract and start block do not change once kept; one filled in wrong is removed and added again. The writing chain and the earlier writing chains cannot be removed. An older version's read-only network table on this machine is taken into a data folder the first time this version opens it writable (a row on a chain the data folder already has is not taken); the table itself stays.

#### 11.5 Notifications

Both roles have both rows, each a field of seconds with the unit "seconds" and a save key beside it:

- "Ledger check": 300 seconds by default, saved with "Save interval".
- "Grant verification interval": 600 seconds by default, saved with "Save review interval".

A field takes a whole number of seconds only. Otherwise the field turns red, "Period must be a whole number of seconds" stands between the row's name and the field, and its save key cannot be pressed; it also cannot be pressed while the value equals the saved one. Enter in the field saves as the key does; once saved, "Saved" stands beside the field until the next edit. Empty or 0 turns the automatic run off, and the field shows "Manual only".

How alerts reach you is covered in section 10.

### Storage

Settings › Local data.

**Overview at the top.** The first line says how the data is kept and whether it can be written: "Passcode-encrypted · Writable"; "Passcode-encrypted · Paused: reconcile after restore"; or, whenever this machine may not write just now (another window is writing, the ledger was handed over or handed to another place, the chain broke), "Passcode-encrypted · Read-only here", by the same judgement as the read-only strip at the top; with "Reconcile now" on the right, which checks the local ledger offline; when the first line says "Paused" and a network is set, it checks the ledger against the chain instead, and writing opens once they agree. Three figures follow:

- "Ledger entries"
- "Last reconciled": when it was, the check result and "N entries"; "Not run yet" before the first reconciliation
- "Last backup": the time, or "Never". When ledger entries or received grants were added since, "N entries" follows the time and the figure turns amber.

"Usage" ("… of … used", with a red line under it when over the limit) is under "Data folder". What this machine holds ("N identities · N ledger entries · N records · settings") is under "Contents" in "Details" at the foot of the page.

**Clear plain exports.** The "Clear plain exports" row opens a card of that name: the plain exports this machine recorded writing and that are as written still (plain record kits, plain grant packages, ledger mirrors), each by name and kind; a record kit given a publish address says "The copy online stays". The anchor proofs folder beside a record kit is listed with it, deleted with it and kept with a kit that changed; when the kit is no longer where it was written, the folder left there is deleted if it holds anchor proofs alone; one holding other files is kept. Those changed or gone are listed as kept, each with why. Only "Delete" removes them, then it says "Deleted N, kept N". Encrypted packages are not among them; exports written before the list are not on it and stay ("Earlier exports aren't listed and stay"). On the command line it is `clean`.

#### Whole-machine backup

A backup from the phone restores on a computer and the other way round; a phone's backup does not hold the originals kept in the app. See chapter 13.

One backup file restores everything: every identity and key on this machine, all local data and all settings. Each data folder's chains (writing, earlier writing and watched) travel with its settings. It does not contain the master key, the passcode or the wrong-try count, nor the record of checked facts (asked again after restoring), the data folders that deleted identities left behind, or exported record kits with their index and verification results.

The "Whole-machine backup" group has three rows, "Export backup", "View backup" and "Restore from backup"; the Recorder also has "Export ledger mirror" (see "Ledger mirror"). Where the backup stands shows in "Last backup" at the top, and in the "Whole-machine backup" row of the setup check on the About page. Never backed up, entries added since, or the last export not written or not read back: that row has "Export backup" on its right. Up to date: it reads "Done". One successful export clears it.

- "Export backup": the dialog's "Contents" row says what this backup holds; "Saved to" starts at the folder chosen last, else where the last backup went, else the Documents folder, and "Choose folder" at the foot changes it.
  1. Choose a password in "Backup password" (at least 8 characters) and repeat it in "Enter the backup password again".
  2. Enter "This machine's passcode" and press "Export".
  - The file is named `zikaron-backup-YYYY-MM-DD.zikaron`. A second export on the same day gets a number; nothing is overwritten. The dialog's "Details" gives the file name, header, encryption and what is "Not included".
  - While it exports, the dialog stays open and shows "Collecting", "Encryption", "Writing" and "Reading back" in turn, taking no back key or Esc. The app reads the file back and opens it to check it; only then does it say "Backup exported: …" and close the dialog.
  - If you forget the backup password, the backup cannot be restored.
- "View backup": choose the backup file with "Choose a file" at the foot, enter the "Backup password" and press "Open". The sheet shows when the backup was made ("Created") and what it holds ("Contents": identities, ledger entries, records). It only opens the file to look: nothing on this machine changes. "Close" puts it away.
- "Restore from backup":
  - Choose the backup file with "Choose a file" at the foot, enter the "Backup password" and "This machine's passcode", and press "Recover".
  - The machine's identities, keys and data are replaced by the backup's. The passcode stays the same. Anything on this machine that is not in the backup is lost. An older backup's machine-wide read-only network table is restored to this machine as it was, and each data folder takes it in the first time it opens.
  - The restore happens completely or not at all.
  - Old files that still cannot be opened afterwards are moved unchanged into the `set-aside` folder in the machine folder. Nothing is deleted. The message that the restore succeeded says where, and the Alerts page keeps an "Old data" row for this session.
  - A restored ledger cannot be written at first: the backup may be older than the chain. Once a network is set it is checked against the chain by itself, and writing opens when they agree (see "Fetching the ledger" below).

With only a recovery phrase and no whole-machine backup, only data readable on chain can come back.

#### Fetching the ledger (imported or restored identities)

When you import an identity from its recovery phrase, private key or key file, its ledger does not come with it, and the key may have written elsewhere. So an imported identity can read but cannot write at first, and a card appears at the top of this page, "The ledger has not been checked against the chain". A ledger restored from a whole-machine backup, and one another machine wrote that you now "Write from this machine", are held the same way.

Whether it can write turns on one thing: this role's ledger has been checked against this key's records on chain, and every record on chain is in the ledger. Where the ledger came from does not matter:

- Once a network is set, the app checks by itself (if one was already set when importing, right after the import). If the chain holds no record of this key (a new key, say) or every record is in the ledger, writing opens.
- While there is no ledger yet, a check counts only for the chain it was made on: moving to another chain or clearing the network checks again. Until checked, only "Fetch ledger" is offered, not "Create the ledger".
- After "Adopt in place" takes over an existing ledger folder, it is checked again, and writing opens if it matches.
- If the chain holds records the ledger lacks, the box changes to "N records on chain are not on this machine" and stays read-only. Two possibilities: newer entries exist elsewhere (fetch the ledger from a whole-machine backup or another machine); or this key signed another entry at the same position and put it on chain (a leaked key, or two machines writing at once), which no fetch can mend.

To fetch it from a whole-machine backup:

1. Choose a whole-machine backup, enter the "Backup password" and press "Fetch ledger".
2. The app takes this identity's ledger from the backup and compares it with this key's anchors on chain:
   - **Everything matches**: "Fetched N entries; all N records on chain are in the ledger: writing is open". Writing is allowed again.
   - **The chain has anchors the ledger lacks**: the box changes to "N records on chain are not on this machine" and stays read-only. If newer entries exist elsewhere, find that ledger and fetch again. Adopting a ledger that holds another entry at a position this ledger already has is refused whole, nothing adopted: the app says the ledger has forked and asks you to fetch it again; use "Fetch ledger" under Settings, Local data.
   - **Entries on this machine conflict with the fetched ones**: a conflict card appears. After "Fetch and replace", the machine's previous data is kept as "Old data" and can be opened read-only with "Look up" in the "Old data" group on this page.

### Ledger mirror

Only on a Recorder's Local data page.

"Export ledger mirror" opens a dialog of that name, subtitled "An export of the ledger; it cannot restore this machine.", with three rows: "Last exported", "Added since" and "Mirror location". The location starts where the last export went, else `ledger-mirror` in the Documents folder; "Choose folder" at the foot changes it; "Cancel" is at the bottom left and "Export mirror" at the bottom right. "Export mirror":

- Exports the ledger to a folder you choose, laid out as `ZIKARON-backup/<address>/author` (the address in lowercase, without `0x`).
- If the folder already holds an older mirror of this identity, only the new entries are added.
- A mirror is an export for other tools to read. It cannot be used to restore this machine; use a whole-machine backup for that.

#### Data folder

Each role of each identity has its own data folder.

- "Change data folder": choose another folder and press "Open data folder". Changing the data folder is changing the home: this identity's data folder for this seat is recorded as the new folder from then on, and the next launch opens it. A folder that does not open changes nothing, and the old data folder stays recorded.
  - Only a folder that is already a data folder (an older one missing a room counts) or an empty folder can be chosen (one holding only files the system leaves, such as `.DS_Store`, `Thumbs.db` or `desktop.ini`, counts as empty); an empty folder gets a data folder laid out in it.
  - Any other folder (a ledger folder made by the command line, a folder of documents) is refused: "This folder is neither a data folder nor empty.". Nothing is written there and the current data folder stays open. To take over a ledger made by the command line, use "Adopt in place" under "Advanced options" below.
  - A data folder that belongs to another identity or role, or was sealed on another machine, is also refused before anything is written there.
- "Measure usage": counts the space used and the number of entries.
- "Hide entries deleted on this machine" (Recorder, a switch): when on, the Records and Ledger lists leave out entries deleted before they went on chain, and their deletion entries (see "Deleting a record" under "Record on chain"); entries deleted after going on chain are still listed. It changes only what the lists show, is off by default, and is kept in this data folder.
- The empty role of a local-key identity has no data folder, so these buttons are unavailable.

**"Advanced options"**

- "Usage limit", a field in "bytes", then "Save limit"; Enter in the field saves as the key does, and "Saved" stands beside it once saved.
- "Move to an empty folder":
  - Choose a folder and press "Move". The data folder moves there and becomes this identity's data folder. The copy runs in the background and the key says "Moving"; meanwhile this data can only be read (writing and another move are refused), and only once copied and checked does the app switch to the new place, the old place unchanged.
  - If the chosen folder is not empty, the data goes into a new `ZIKARON` subfolder inside it.
  - The new place cannot be the current data folder itself or lie inside it (judged by the real path, symbolic links resolved): such a choice is refused with "The new location is inside the current data folder; nothing was copied."
  - The old location is left untouched; delete it yourself afterwards.
  - After changing computers or moving the data folder, do not write with the old copy again: writing on both sides leaves two entries at the same position, and one is stopped when it is sent.
- "Adopt existing ledger folder", then "Adopt in place": takes over an existing ledger folder, re-checking every entry before connecting it. It also takes a bundle "Export ledger mirror" wrote (this version's or 0.1.2's), each entry checked against the mirror's own manifest; one that fails refuses the whole bundle. What is adopted must be one whole ledger, holding exactly one root entry (its "Create the ledger" entry): entries with none (some of a ledger's files without its first entry, say) or with two are refused whole and nothing is written; the refusal says the entries must hold exactly one root, and its next step reads "Choose the ledger's whole folder or a ledger mirror, not some of its entries.". When this home already has its own ledger, another ledger is refused whole and nothing is written ("This data folder already has its own ledger, and the one to adopt is another; nothing was adopted."); the same ledger adopted again is taken, what is already there skipped. For an imported identity, the ledger is then checked against this key's records on chain, and writing opens if it matches (see "Fetching the ledger"). The first-run wizard's "Create the ledger" step offers the same adoption (see section 3).
- "Import grants folder" (User): choose a folder and press "Import folder"; every file in the folder (grant files and grant entry files, whatever they are called) is verified and imported one by one; a file that is not a grant is refused by name and the rest are taken. A grant already held whose newer package the folder brings is counted apart from those added.
  - Side files the system leaves do not count. A folder with no file at all says "This folder has no files in it."
- "Check every record on chain again", then "Check everything again": clears this machine's record of checked facts and of log reads already settled (see "How the chain is read" in 4.1); the next sync reads every range whole and asks about every anchor again.

"Details" gives the data folder's path, the local data encryption, the path of the last whole-machine backup and the backup encryption, where the folder setting is kept, the instance lock, and any missing subfolders.

Only one window can write to a data folder. A window opened later can only read, and shows the read-only bar at the top; once the first is closed, come back to the later one or click in it, and it reads the data anew and can write.

#### 11.7 Command line and AI control

Settings › Command line and AI control: the `zikaron` command in the terminal and connecting AI apps, how the command line may work with the data this machine keeps sealed, and what happens when it puts records on chain. The two "Automation level" switches and "Putting on chain from the command line" are kept on this machine (in the encrypted machine settings), shared by every identity and every data folder; "Enable the zikaron command" changes this user's command path on this machine.

**"Terminal"**

- **"Enable the zikaron command"**: when on ("In the terminal"), typing `zikaron` in any terminal runs the command line installed with the app: on macOS a link in `/usr/local/bin` (the folder is created if missing; the system asks for an administrator password in its own dialog), on Linux a link in `~/.local/bin`, on Windows the command line's folder added to this user's `PATH` (terminals opened afterwards see it). Turning it off removes only what the switch made. When the install already put the command line's folder on the command path (the `.deb` package on Linux; on Windows, the system-wide `Path`), or the Windows installer installed it with "Add to PATH" chosen, it shows "Provided by the installed package"; installed by the installer without it, it shows "The command is not on PATH; run the installer again to add it" and cannot be switched; anything else already in that place is never overwritten and shows "Taken by another install: …" (after a `.pkg` install `/usr/local/bin/zikaron` is the installed command line, so this is what it shows and nothing needs turning on); an app opened straight from its disk image or AppImage cannot be put in the terminal and shows "Not supported for this install", with the reason under "Details".
- **"Connect an AI app"**: "Copy config" copies the configuration that lets an AI app start this machine's command line, and says "Connection config copied". With "With a credential" on, pressing it adds a program key past the passcode, noted "Connect an AI app · <moment>", writes it into the configuration's `env` (`ZIKARON_CLI_PASS`) and copies the two together, saying "A program key was added and copied with the config"; each press adds one row, and one not used can be deleted under "Program keys"; with the passcode cancelled or wrong, or the key not added, nothing is copied. With it off the configuration carries no key. With the window started with the environment variable `ZIKARON_DATA`, the configuration's `env` carries it too (see Appendix B). pasted into the AI app's MCP server settings, it lets the AI app read and write this machine's data through the command line (see "Connecting an AI app (`mcp`)" in section 12). The configuration names the command line program by its full path, so "Enable the zikaron command" need not be on. For an app opened straight from its disk image or AppImage the key is grey and says "Not supported for this install" on hover. What an AI app may do follows "Automation level" and "Putting on chain from the command line" below; there is no switch of its own.

**"Automation level"**: two switches decide how the command line may write the data this machine keeps sealed and send its pending queue. The higher outranks the lower, so there is one way at any time.

- "Through the desktop app" (on by default): while the desktop is unlocked with this data folder open, the command line hands writes and putting on chain to it with `--home` (see "Through the desktop" in section 12); no passcode. Switching it says "The command line may work through the desktop app" or "The command line no longer works through the desktop app".
- "With a credential" (off by default): switching it on opens a card of the same name: enter the passcode and a validity (days, hours and minutes, together a minute to a year; or "Does not expire" switched on) and press "Turn on". The command line then writes the sealed data and sends a data folder's pending queue itself, without `--home`, with a credential, whether the desktop is open or not (see "With a credential" in section 12). Turning it on says "With a credential is on, …" (followed by "Expires: …" or "Does not expire"); turning it off says "With a credential is off". The credential is kept in the machine folder, readable and writable by you only; turning the switch off removes it, its expiry removes it with a line saying so, and a new master key (another primary identity, a whole-machine restore) makes it worthless and turns the switch off, saying "The master key was replaced; “With a credential” is off."; changing the passcode leaves it working. While it is on, the line under the switch says when it expires.
- **"Program keys"**: with "With a credential" on, "Add a program key" takes a note and the passcode; the key shows on that card this once (copyable) and can't be shown after. The list shows each key's note and when it was added; "Delete" first asks on a card, then voids that one: programs using it are cut off at once, and it cannot be restored. The keys added are listed first, with "Add a program key" under them to add another; off, it says "Turn “With a credential” on first".
- While "With a credential" is on, "Through the desktop app" is greyed out and cannot be switched (the line under it reads "Cannot be switched while “With a credential” is on."), and the door is closed.
- While "With a credential" is on, the desktop takes this data folder's writer lock only for each write to the ledger or the anchor queue and lets it go after; if the command line wrote meanwhile, the ledger, the queue and the settings are read again before the desktop writes. The desktop, unlocked meanwhile, looks at the ledger on disk once a second even when nobody touches it (it wakes once a second for this, asked where the self-audit and the other timers are asked), so entries the command line wrote show at once in the ledger, the pending count and the local data page; with "With a credential" off, or the desktop locked, it does not wake to look. A desktop write that meets the command line writing is not done and says "The command line is writing." and "Try again shortly, or turn off “With a credential”.", and its "Go to command line settings" comes to this page.

**"Anchoring"**

- **"Putting on chain from the command line"**: what happens when the command line puts records on chain; both ways, through the desktop app and with a credential, follow it. "Send automatically" (the default) sends everything the queue can send at once, as "Put all on chain" does; "Queue only" sends nothing and leaves the entries in the pending queue for you to send from the desktop, and the command line answers `E_QUEUED` (exit 3) with the count (the ledger is compared first, and entries that still need sending but are not in the queue join it; when the chain cannot be read, the count is the queue's as it stands); on the way through the desktop, the desktop also shows the toast "N records from the command line are queued". Changing it says "Putting on chain from the command line: …".

### About

- The first line reads `Zikaron 0.2.6.1`, with the build type below it.
- **"Setup check"**: one row per item. A done item has a check mark, with "Done" beside "Create the ledger" and "Whole-machine backup", and "Ready" beside "Gas", "Node setup" and "Ready". An item not done has the key that does it on its right, for example "Export backup" or "Edit nodes"; the others open their step of the wizard.
  - Recorder: "Signing key", "Passcode", "Gas", "Create the ledger", "Whole-machine backup".
  - User: "Signing key", "Passcode", "Node setup", "Ready", "Whole-machine backup".
- **"Run wizard again"** on the "Getting started" row: see section 3. It is unavailable when the current identity is a local-key identity and the current role is its empty one (so are the setup check's keys); otherwise it opens at the first step not yet done (the passcode step when every step is done).
- **"Run self-check"** on the "Self-check" row: runs a self-check in the background; the last result is written under the row: "Passed", or which fonts are missing.
- **Check for and download updates** (a card below the version card):
  - Where it connects: only to Zikaron's release page (the list of releases of `kaptonia/zikaron` on GitHub) and the files of that release, and to Ethereum mainnet nodes to verify; requests carry only the fixed `User-Agent: ZIKARON`, with no version, system or identifying detail. They go out through "Proxy" under Settings › Network. The command line, MCP and programs without a window never connect.
  - When: with "Check for updates automatically" on (the default), once after unlocking each time the app opens, then a full day after the last check; with it off, only when you press "Check for updates". With "Receive preview releases" off, only a higher stable release counts, not a draft or a prerelease; on Windows an app the installer installed takes the new installer, and an unpacked one the archive; when the new release has no package of that kind it says "No package for this machine".
  - "Download updates automatically" (off by default; unavailable while automatic checking is off): with it on, a new release is downloaded and verified in the background and announced as "Zikaron <version> downloaded and verified on chain by Zikaron"; with it off you are told "Zikaron <version> is available" and it downloads when you press "Download update". Each notice comes once a run for a version and stays until you press "Close" or its key. "Cancel" stops a download at once and deletes what was received.
  - "Receive preview releases" (off by default on a stable release; on by default on a preview one, and still on after you move to a stable release, until you turn it off): a preview release comes between two stable ones, has four numbers, such as 0.2.4.1, and is marked as a prerelease on the release page. With it on, preview and stable releases both count and the highest is offered; with it off only stable releases count, and a preview package already downloaded is deleted. A preview release has no on-chain record: after download only its line in `SHA256SUMS.txt` is compared, and the card says "Not on chain; only its checksum was checked". It is never downloaded automatically; press "Download update".
  - Two checks: first the package's line in that release's `SHA256SUMS.txt`; if it does not match, the package is deleted and the card says it does not match its checksum. Then the release's record kit: the record in the publisher's ledger naming that package with that digest, whose anchor is read back from several nodes and must have been sent by that ledger's signing key. Another ledger's record, an earlier package, another name or an unanchored record fail; the package is deleted and the card says it did not pass on-chain verification. When the chain cannot be read the package is kept as not yet verified, "Check again" verifies it again, and no "Install" is offered.
  - "Install": hashes the downloaded package again and, if it is the one verified, hands it to the system to open (macOS opens the disk image, Windows opens the new installer when the installer installed the app, and otherwise opens its folder with the archive selected, Linux opens its folder) for you to install; if it differs it is deleted, with "did not match its checksum" and "Deleted, not installed"; if the system cannot open it, "The package is at …" says where it is. A downloaded and verified package can still be installed after a restart; only the latest is kept.
- **"This app's licence"** (folded, above "Third-party licences", the number of licence files on its right): first which part is in the public domain and which is under the MIT license, then the MIT license and CC0 1.0 in full; the same text as the licence files in the packages, scrollable.
- **"Third-party licences"** (folded, at the bottom of the page, the number of components on its right): every third-party component with its version and licence, then each licence text; made at build time from the components this platform actually uses and carried in the app, scrollable.

### Diagnostics

The "Details" fold below the "Self-check" row: "Cores and signing domains", "Build type", "Fonts", "Log output", "Running tasks". The fonts row says where each face comes from: the Latin and monospace fonts are built into the app; Chinese comes from the system's PingFang on macOS, from the system's Microsoft YaHei UI on Windows (its bold for strong text; Noto Sans SC built into the app when it is not there), and from Noto Sans SC built into the app on Linux.

---

## 12 · Command line (`zikaron`)

The command line reads and writes the ledger folder you give it; with `--home`, the running desktop app does the work in its own data folder instead (see "Through the desktop" below).

A ledger in Zikaron's own data folder is encrypted, and the command line has no passcode; while "With a credential" is on, the command line reads and writes the ledgers of the desktop's data folders, and sends their pending queues, with that credential (see "With a credential", "Putting on chain with a credential" and "Reading with a credential" below). Sealed entries taken out of their data folder (a `ledger` folder copied on its own) cannot be read: the first line of standard error is `E_UNREADABLE` followed by where the `--ledger` argument stands and its length (for example `#3 (40 bytes)`), the next line reads "Locked: this is local data Zikaron keeps sealed; the command line reads it only as the ledger of a home the desktop keeps, with the credential" (in Chinese on a Chinese system), and the exit code is 2. The `--ledger` of `audit` (and through it `check-grant` and `chain-check`) and of `show --entry` can also point straight at a mirror folder (the level holding `mirror.json`) or a record kit (a `.zkit` file or a folder). A record kit is checked by the kit law first and refused with `E_KIT` if it fails. The verbs that write entries, and `init`, take ledger folders and the desktop's data folders only.

**With a credential.** While "With a credential" is on in Settings › Command line and AI control, `history`, `grant`, `revoke`, `annotate`, `retract` and the five face writes (see "An identity's faces" below) with `--ledger` pointing at one of the desktop's data folders (as Settings › Local data shows it; a relative path is read from where the command runs, `.` in the data folder included) or its `ledger` folder write the sealed ledger directly with that credential (a program key brought with it, see "Program keys" below): the signing key is the one the desktop's key store keeps for that data folder's identity and role (for a data folder of no role, the current identity and role's), so `--key` and `--key-file` are not taken (giving one is misuse); the write gate applies as ever (`E_WOULD_BREAK`), and the entry is queued for anchoring the way the desktop queues its own; a file written in with `history --file` is recorded in this machine's index of signed files as the desktop records the files it signs, so a record kit exported later carries the original. `anchor` with `--ledger` pointing there sends that data folder's pending queue with the same credential (see "Putting on chain with a credential" below). `init` is not taken there: a data folder whose ledger has entries answers `E_NOT_EMPTY`, one with none yet `E_ON_DESKTOP` (create the ledger on the desktop). For each write the command line takes the data folder's writer lock and lets it go after. A refusal writes nothing and exits 1: no credential (the switch is off) `E_CREDENTIAL_MISSING`; an expired one `E_CREDENTIAL_EXPIRED` (removed at the same time); one not in its shape (an earlier version's among them), or a key brought that opens another master key than this machine's key store's, `E_CREDENTIAL_SHAPE` (removed at the same time); no program key brought `E_CREDENTIAL_PASS_MISSING`; a program key that opens nothing (never added, deleted, or not in a key's form) `E_CREDENTIAL_PASS_UNKNOWN`; the desktop writing the data folder at that moment `E_HOME_HELD` (try again shortly); the data folder's writer mark naming another machine (a data folder on a synced disk) `E_HOME_OTHER_MACHINE`; the data folder read-only or its ledger broken `E_READ_ONLY`, a ledger handed off `E_HANDED_OFF` (see the three write gates under "One sender" below); a ledger forked at its last position (more than one entry at one seq) `E_TIP_FORKED`. See section 12 of `CLI-SCHEMA.md`.

**Program keys.** The credential holds no key, only a list of program keys: each row is the master key sealed under that key, a note and when it was added. Program keys are added on the desktop one at a time, after the passcode: 32 random bytes, written `zkp_` and 64 hex digits, shown once as it is added and never again, on screen, on disk or in a log; a note is one line of 1 to 40 characters, and there are at most 16. Enter a key in the entry of the program that is to use the credential; that program puts it in the environment variable `ZIKARON_CLI_PASS` each time it starts the command line (no flag takes it: other programs can see a command line's arguments). The command line reads it only when it opens a data folder the desktop keeps sealed, and tries it on the list's rows; on a plain ledger folder, with `--home` or on the key road it is not read and nothing is said of it. Deleting a key removes its row: that key opens nothing from then on, and the others are untouched; turning the switch off, expiry and a new master key remove the whole credential and every key with it; a changed passcode keeps them working. One key entered in two programs works in both, and nothing tells them apart: one key per program rests on each key being shown once. Deleting a key stops a program that keeps the rules; a program that has used a key could have kept the master key it opened, so for a program found untrustworthy afterwards, change the master key as well. A program under the same system account that sets out to take another program's stored key is not stopped; keeping the programs you use safe is up to you. An earlier version's credential file (one key for every program) is no longer taken: the desktop removes it when it unlocks, turns the switch off and says so once, and the command line answers `E_CREDENTIAL_SHAPE` and removes it; turn "With a credential" on again and add program keys.

**Local verbs with a credential (`--data`).** The local verbs (the six settings verbs, the nine of the home and the network, the seven of the queue and the checks and the verbs of chains, consents, the published address and copies, see "Home, queue and settings" below, and the key and vault verbs, see "Keys and the vault" below) do not name a home with `--ledger` on this road (`--ledger <home>` may be given to check that the home open is that one, see below); they are given `--data <machine folder>`: the folder of Settings › Local data that holds the vault. The command line opens that vault with the credential, starts the desktop without a window, does the desktop's own action and answers once it has landed; the action falls on that data's current identity and role; one that acts on a home (the four that write the home's settings, `identity-switch`, `role-switch`) names it as `path`, while `proxy-set`, a machine setting, `cli-path`, the whole machine's, and those of the vault and backups carry none (`key-new` and `key-import` name the new identity's home on both roads; the `path` of `key-export`, `vault-backup` and `vault-backup-peek` is that file; the nine of the home and the network and the seven of the queue and the checks answer as each is given below). Exactly one of `--data` and `--home` is given, and the older verbs take no `--data`; a folder that is not there (`E_UNREADABLE`) or is not a machine folder (`E_ARGS`) is misuse and nothing is written; the credential's refusals are as above, and no passcode try is counted.

**A machine with no window (`vault-init` and the passcode file).** On a server or a cloud machine with no window, `zikaron vault-init` builds this machine's vault from the home folder alone (`HOME`, or `ZIKARON_DATA`): `--passcode-file` gives the passcode (8 letters or digits), `--mnemonic-file` the 12 recovery words, or `--mnemonic-out` has 12 new words written to a file only its owner can read (never printed; a file already there is misuse); `--label` names the identity, `--name` the network (a network of the deployments table, its test network for test mode, or `custom`; `mainnet` without it; the data folder gets the same three chains as from the window: `mainnet` writes to Ethereum mainnet and watches OP Mainnet and Base, test mode writes to Sepolia and watches OP Sepolia and Base Sepolia), `--statement` the ledger's creation statement. It takes the desktop's first-run steps: sets the passcode, imports or makes the identity, chooses the network, opens the data folder and writes the ledger's creation entry; it makes no credential and no program key. Imported words may already own a ledger elsewhere: as on the desktop, the data folder takes entries only once the chain's tail is checked; when it cannot be (no chain, nodes not answering) only the vault and the identity are built and `state` is `awaitsTailCheck`. Once a chain reads, run `vault-init --passcode-file` again (only `--statement` beside it; any other flag is misuse) to go on: it checks the tail and writes the creation entry, answering `rooted` with `entryId`; `newerElsewhere` means the chain holds a newer ledger of this identity, to fetch from a machine backup with `ledger-fetch`. On a machine whose first run is finished it answers `E_PIN_SET`. Its answer's `data` is the machine folder (for `--data` afterwards) and `path` the data folder. Each of these is refused before anything is written: a first run already finished `E_PIN_SET`; a passcode the vault refuses `E_PIN_SHAPE`; words that are not 12 valid words `E_PHRASE_WORDS` or `E_PHRASE_INVALID`; a secret file others can read, or past 4096 bytes, `E_KEY` (misuse). Afterwards every verb that opens the vault takes `--passcode-file` in place of the credential: the entry writes and the reads of a home with `--ledger <data folder>/ledger`, the local verbs with `--data <machine folder>`, and `mcp` once when started. Each call derives the master key from the passcode again (about 256 MiB of memory). A wrong passcode answers `E_PIN_WRONG` (`detail` the tries left); five wrong in a row lock the vault (`E_LOCKED_OUT`), and only the recovery words or a key file recover it, on the desktop: a service that retries with a wrong passcode file locks the vault. No vault here: `E_KEYBOX_MISSING`. Settings only the desktop changes have no verb here either; test mode is chosen once, by `vault-init --name`.

**Putting on chain with a credential (`anchor --ledger`).** `anchor --ledger <the ledger folder of one of the desktop's data folders>` sends that data folder's pending queue with the credential, the desktop open or not: the chain, the registry contract and the nodes come from that data folder's settings, the proxy from this machine's, and the signing key is the one the desktop's key store keeps for its identity and role. `--key`, `--key-file`, `--endpoint`, `--form`, `--registry`, `--hash`, `--calldata` and `--proxy` are not taken (giving one is misuse, exit 2); `--wait-secs` is (90 seconds without it); a `--ledger` that is not a desktop data folder's ledger is misuse too. It follows "Putting on chain from the command line" in Settings › Command line and AI control: "Send automatically" sends everything the queue can send (in one transaction), waits for the receipt and settles it (the entries leave the queue with their block); "Queue only" sends nothing and answers `E_QUEUED` (exit 3) with the count. Either way the ledger is compared first, and entries that still need sending but are not in the queue join it. With nothing to send but a batch in flight (a sender stopped half way), it asks about that batch by its transaction hash; when no node's pool holds that batch any more, it is judged by its nonce, by the rule the direct `anchor` reruns by: its nonce used by another transaction, it lapses; still unused, "Send automatically" sends the same bytes again, and signs the batch anew at that same nonce only when its price or gas no longer suffices (past the same checks as a new batch, answered in the same shape), so at most one transaction at that nonce can be included, while "Queue only" sends nothing and answers `E_TX_NOT_YET`. With neither, it answers `E_SEND_REFUSED` with `token` `QUEUE_EMPTY`. The answers have the shape of the same `anchor` through the desktop: included, exit 0 with `blockNumber` and `tx`; reverted `E_TX_STATUS`; not in a block when the wait runs out `E_TX_NOT_YET` (exit 4; the batch stays in flight, and the desktop or the next `anchor --ledger` asks about it again); no node answering the receipt question `E_UNREACHABLE` with `tx`; lapsed `E_TX_VOID` (exit 1; its entries go back to the queue); the entries every node reads on chain already leave the queue, recorded as on chain, and the rest are sent in the same run, `held` in the answer naming those that left; with no rest to send, or when only some nodes say so (which moves none), `E_ON_CHAIN` and nothing sent; when some left and the rest were then refused, or only some nodes say so, the answer also carries `owed`, those still to send; any other refusal before anything went out `E_SEND_REFUSED` (`token` the desktop's code, for example `INSUFFICIENT_FUNDS` for a short balance; `detail` its evidence: nodes, numbers in wei; exit 4 for the network family, 1 otherwise); when the ledger holds entries the queue does not know (a restored or fetched ledger, say) and the chain's records cannot be read to tell which still need sending, the answer is not an empty queue but that read's own reason (`E_SEND_REFUSED`, `token` the node's or the scan's code, exit 4); opening the data folder is refused for the reasons of the paragraph above. A resend at a higher fee is `anchor-bump` (see "Home, queue and settings" below).

**One sender.** The desktop's pending queue, `anchor --home` through the desktop and `anchor --ledger` with the credential all send through one sender, judged alike:

- Before signing, the chain is asked whether it already holds an anchor of these hashes from this key (read as a scan reads it). Those every node knows leave the queue and the rest are sent; with no rest, or when only some nodes know them, nothing is sent: the desktop says "Some records in this batch are already on chain; nothing was sent this time.", code `ON_CHAIN`; the command line answers `E_ON_CHAIN` with `names`, `tx` and `blockNumber`. When no node can say, nothing is sent either.
- A batch is recorded in the queue as submitted (with its transaction hash and nonce) once it is signed and before it is broadcast; a sender stopped half way and started again asks about it by its hash and never signs it again.
- A batch in flight that no node's pool holds any more is judged by the sending account's nonce on chain, by the rule the direct `anchor` reruns by: its nonce used by another transaction, it lapses and its entries go back to the queue; still unused, the desktop offers "Send again at the price now" on the ledger's status line for you to press, and `anchor --ledger` at "Send automatically" sends the same transaction again, signing anew at that nonce only when it can no longer go out at the price now; with an earlier nonce still empty neither sends it, and the command line answers `E_NONCE_GAP`; at most one transaction at a nonce is ever included.
- Entries already on chain leave the queue only by the ledger check's own judgement (what two nodes read alike): the desktop's self-audit and a send with the credential both go by it; one node saying so moves none.
- The writer lock: readying the batch and signing and sending it hold this data folder's writer lock; the receipt wait holds none, so the other side (the desktop or the command line) may write, and may send the rest of the queue, meanwhile: it finds that batch in flight, leaves it alone and sends only the rest; settling takes the lock again, reads the queue anew and changes only the entries still awaiting that batch. When the command line cannot take the lock back within sixty seconds it answers `E_HOME_HELD`, and the batch stays in flight for the desktop or the next `anchor --ledger` to settle.
- Three write gates, asked alike before a send and before a write with the credential, and the first two before a handover with the credential (`hand-over`): this data folder under its read-only mark (an imported identity whose ledger is not fetched yet, or a ledger restored from a backup and not yet checked against the chain, `LEDGER_NOT_FETCHED`; the chain holding anchors the ledger lacks, `NEWER_ELSEWHERE`: the mark names them and `detail` says how many are still missing; once their entries are in the ledger, by whichever way they came, it no longer holds and this write takes it off), the ledger's own entries breaking its chain (`BROKEN`), the ledger handed off (`HANDED_OFF`). A send answers `E_SEND_REFUSED` with that code in `token`; a write or a handover with the credential answers `E_READ_ONLY` with that code in `token` (a write to a ledger handed off still answers `E_HANDED_OFF`; a ledger handed off is handed over again as before, the same handoff file, see "Handing a ledger over" below). On a refusal not one byte is written and nothing is sent.

**Reading with a credential.** The same credential opens for reading: `audit`, `check-grant`, `chain-check`, `show --entry` and `kit-export` with `--ledger` pointing at one of the desktop's data folders (as Settings › Local data shows it) or its `ledger` folder read that sealed ledger, opened the way a write opens it and refused for the same reasons (`E_CREDENTIAL_MISSING`, `E_CREDENTIAL_EXPIRED`, `E_CREDENTIAL_SHAPE`, `E_CREDENTIAL_PASS_MISSING`, `E_CREDENTIAL_PASS_UNKNOWN`, `E_HOME_OTHER_MACHINE`); a read takes no writer lock, so the desktop writing at the same time is no refusal. `check-grant` read this way has the issuer's whole ledger, so whether the grant was revoked is answered. `kit-export` from such a data folder takes the chosen records' originals from the same place the desktop does (the files this machine signed, while still at their place with the bytes recorded, named as the desktop names them), carries the terms documents kept when the chosen grants were signed, as the desktop does, and ends the note with the desktop's "where it is anchored" line; the answer lists the originals taken in `originals` and those not taken in `leftOut`: the place of a file that is gone, no longer the bytes signed, or with a name that cannot be made legal in a package, and the work digest of a record this machine keeps no file for; with `--originals none` no original is taken and both are empty. A plain ledger folder has no record of signed files: `--originals` there is refused as misuse, and its originals are each given with `--file`. With `--ledger` in place of `--basis`, `scan` takes the basis (chain, registry contract, start block, senders) from that data folder's settings and ledger, scanning up to the head its nodes say; with no `--endpoint` (and no `--fixture`) the nodes are those the data folder's settings list for that chain, and the proxy, without `--proxy`, this machine's, read as "Putting on chain with a credential" reads them; a REST row this machine keeps no key for can be given one with `--rest-keys <file>` (one `<service> <key>` a line; a key this machine keeps wins; never written to settings or said back); no node for that chain answers `E_UNREACHABLE`, and node addresses are never echoed. Both roads of `scan` (`--endpoint` directly, and `--ledger`) judge alike: a node that does not answer the facts asked marks the reading single-source (logs one place read stand) and is named in `unanswered`, the rest compared; only when none answers is it `E_SCAN`. A node that answered a block or account proof the scan read ahead without proving it is named in `unproven`, apart: what it gave was not used, and the reading stands whole without it.

**The folder after adoption.** A plain ledger the command line made itself, once the desktop has taken it in ("Import key", then "Adopt in place"), is written from then on through the desktop's sealed copy: writing the original folder again (`hand-over` and `take-over` included) is refused with `E_ADOPTED` (exit 1), nothing written, and a line on standard error says Zikaron has adopted the ledger and its folder is no longer written; to go on writing that ledger from the command line, turn on "With a credential" in Settings › Command line and AI control and give the `ledger` of the desktop's data folder instead. A folder moved or renamed is still recognised, and the refusal holds with the switch on or off; the original folder itself is never touched. The desktop keeps, in the machine folder, a random salt and a list of adopted ledgers, one line each, the SHA-256 of the salt followed by the ledger's root entry id: the list alone names no ledger, and only someone holding that ledger can find its line.

**An identity's faces (`face-table` and the five face writes).** `face-table` reads a face table: `--root <root>` reads that root from the chains alone (`--endpoint` gives the nodes, each chain one the deployments table names), `--ledger` reads that ledger's root (a desktop data folder's ledger with the credential, on its own chains and nodes; a plain ledger folder on the chains `--endpoint` gives), `--home` reads this seat's own through the desktop (the table the Persona page's "read again" reads); exactly one of the three. It answers `table` (the face table as it is), `moment` (the moment it is read to) and `omitted` (the chains left out, with why); none read is `E_FACE_REFUSED` with `token` `FACE_UNREAD`, exit 4. The five face writes, `face-home --chain` (open or move the home chain), `face-account --platform --handle [--note]`, `face-key --address --role [--sig] [--note]`, `face-name --name` and `face-release --subject`, pass one gate and answer alike on all four roads (directly on a plain ledger folder with a key and `--endpoint`, with the credential, through the desktop, and MCP): the face table is read now, under the ledger's root, with the signing key in office; a binding, a release and a display name need the home chain standing; a home chain is opened only on a chain of the basis whose book holds the key in office under the root; a display name is written in NFC and then held to the law's table, an account name takes visible ASCII alone, a note at most 280 bytes. `face-key`'s consent is given with `--sig` (the whole `zikaron-consent:…` text another app signed, or the signature itself), or is the one the ledger holds for the same root, address and role; `face-key` signs no consent itself: to sign one from the command line, sign the text with `face-consent` first (see "Consents" below) and hand it to `--sig`; with neither it is refused `CONSENT_REFUSED`. A refusal of the gate is `E_FACE_REFUSED`, `token` the gate's code (`FACE_NO_HOME`, `FACE_ROW`, `FACE_UNWRITABLE` and the others), and not one byte is written; a home chain whose entry is sent but whose block the face table has not reached yet (the table is read to just before the chains' latest block) answers `FACE_UNREAD`, exit 4, `detail` naming the entry and the block read to: try again after the next block; one whose entry is not sent yet answers `FACE_NO_HOME`: put it on chain first; entering a book and changing the key are done on the desktop. The two writes of a move go the same way: `face-reroot --to <new root>` and `face-origin --from <old root>` (refused when it is the root itself, or, for an origin, where one is written already); once a reroot is written every face write of that root is refused `FACE_SEALED` (the reroot takes its seat before anything written after it), and a face entry left in the queue is taken off it unsent. `face-joined --root <old root> --to <new root>` reads both face tables and answers `joined` (whether each names the other) and `readTo` (each table's moment and the chains left out), reading the chains as `face-table` does.

**Each node question in a file (`ZIKARON_ASKS_OUT`).** With this environment variable set to a file path, each question this process puts to a node (one network exchange; a batch is one, a REST row's question is one) adds a line at the file's end: canonical JSON (keys sorted), with `at` the moment asked (ms), `pid` the process, `lane` the way it was asked (`index` a log index node, `node` a JSON-RPC node, `rest` a REST row), `node` the sha256 of where the node is (64 lowercase hex digits; for a JSON-RPC node `scheme://host:port/path`, scheme and host in lowercase, the port always written and the default when none is given, the path as written with any query and `/` when none; for a REST row `rest://` and its service's host, with `:port` only when not the default), `method` the method asked (a batch is `batch`, with its count `batch` and its methods `methods`; a REST row's question is `<module>.<action>`), `from` and `to` the block range of a logs question (null for other questions), `ms` the time it took, and `ended` how it ended: `answered` (with `logs` and `bytes`), `rejected` (with the node's own words in `words`, its address taken out, at most 240 bytes), `deadline`, `closed`, `status` (with the HTTP status), `broke` (with its kind in `kind`), `unserved`, `contradiction`. No node address, host name or REST key goes in the file. Through the desktop (`--home`) the window asks, and the lines go to the file the window's own environment names; the command line passes no path. Stdout and the exit code are as without it. The file is made if absent (readable and writable by its owner only) and otherwise appended to; past 8 MiB nothing more is written. When it cannot be opened or written, the command runs as usual and stderr gets one more line after the answer, in the interface's language: "The file ZIKARON_ASKS_OUT names can't be written: <path> (<reason>). Point it at a writable file." It is said once a process.

**A plain ledger folder takes one write at a time.** A keyed write to a plain ledger folder (`init`, the entry-writing verbs, `migrate`, `hand-over`, `take-over`) locks the folder itself and holds the lock from reading the tip until the entry is written, making no file, whether or not the parent folder can be written; another process writing at the same time waits, then reads the tip after it and writes after it, so the ledger does not fork. On a system that cannot lock a folder itself (Windows) the lock is a file beside it, `.<folder name>.zks-lock`; where that cannot be made either, the write goes ahead and a line on stderr says it was not locked. When this machine's data folder cannot be found (no `HOME` and no `ZIKARON_DATA`, or the pointer in the home does not read), a plain folder's write, a direct `anchor`, a revocation notice and the credential are refused with `E_NO_MACHINE` (exit 1), `token` naming which, and not a byte is written. A home inside a machine folder, and a `--data` folder, is that machine folder, whatever `HOME` says.

**Audited before writing.** Before any entry-writing verb (`init` and `retract` included) writes, "this ledger plus this entry" goes to the core for an offline audit; if it would add a chain finding (the old key writing after a key change, a skipped sequence number, a second entry at one place, a link to the wrong entry), it is refused with `E_WOULD_BREAK`, `names` saying which, and not one byte is written. A key outside the ledger's lineage (the wrong key file) writes entries the ledger never counts: refused the same way, `token` `NOT_IN_LINEAGE`, `names` empty. `--seq` and `--prev` given by hand pass the same gate.

**Node addresses** can be `http://` or `https://`, in any case; https verifies the certificate chain and host name, the same way the app connects. While `anchor` waits for a receipt, a round the node refuses is not an answer: it asks again after a pause until `--wait-secs` runs out, and says `E_UNREACHABLE` only when the node never answered in that time.

**`anchor` estimates before it sends.** After reading the fees it asks the node for a gas estimate of this very transaction (the app's own rule), and the transaction carries one and a half times the estimate, rounded up, with no other ceiling. If the node refuses the estimate for a reason about this transaction (it would revert; the node's words are in `detail`), or the estimate is larger than a transaction can carry, it is refused with `E_GAS_REFUSED` (exit 1) and nothing is sent; if the node refuses for its own reasons (a rate limit, an unsupported method, credentials needed, a wrong chain and the like) or does not answer, it says `E_UNREACHABLE` (exit 4) and nothing is sent either. After the estimate and before signing, the most this transaction can cost is compared with the key's balance: short, it is refused with `E_SEND_REFUSED` (`token` `INSUFFICIENT_FUNDS`, `detail` the amount needed, the balance and the key's address; exit 1) and nothing is sent; a balance not read says `E_UNREACHABLE` (exit 4).

**`anchor` does not anchor again what the chain holds.** With `--form registry` and `--hash`, before signing it asks the node whether the registry already holds an anchor of those hashes from this key (reading the registry's `Anchored` logs as a scan reads them, from the registry's deployment block to the head; an unknown registry from block 0). Any one already on chain, put there by the desktop or by another machine, is answered `E_ON_CHAIN` (exit 1), `names` listing those hashes and `tx`, `blockNumber` the earliest such anchor, and nothing is sent; a node that cannot say is `E_UNREACHABLE` (exit 4), and nothing is sent either. `--form bare` and `--calldata` have no log to ask by and are sent as before. Sending a queue, through the desktop and with the credential, asks the same first (see "One sender" above).

**Putting a plain ledger folder on chain (`anchor --ledger` with a key).** `anchor --ledger <a plain ledger folder> --key-file <key file> --endpoint <chain id>=<url>` (one chain; `--endpoint` repeatable for its nodes) sends what that folder holds not yet on chain, with no desktop and no credential: the chain is read as the desktop's self-audit reads a data folder (the folder's own keys declared, from the known deployment's block to the head the nodes agree on), the entries not yet anchored there are taken in ledger order, the next batch of them (never across a key change or a move to `zikaron/2`, as the desktop's queue takes one) goes through the registry the known deployments table names on that chain, and the send is the direct one (the chain asked first whether it holds them already, the block-time fence, the estimate, the receipt, and a rerun asking first as below). `--form`, `--registry`, `--hash` and `--calldata` are not taken (the folder says what it sends); a chain the table names no deployment on is misuse. Every entry already on chain is `E_ON_CHAIN` (exit 1) with the anchors held. A key whose anchors this ledger would not count is refused before anything is signed: `E_SEND_REFUSED` (exit 1), `token` `NOT_IN_LINEAGE` (a key that never held this ledger's seat) or `RETIRED` (a key that has handed the seat on), `detail` the key given and the key in office. A face entry goes alone on the chain it is seated on, carrying its bytes, past the gate the desktop's sends pass (the registry's code, the sender its author, that chain's book holding it under the root), or it is refused `E_SEND_REFUSED` with that gate's code.

**A rerun of `anchor` asks first.** Sending directly (with `--key` or `--key-file`, without `--home` or `--ledger`), `anchor` keeps the nonce, the hash and the signed bytes of every transaction it signs for one anchoring (the same chain, key, recipient and data) in `cli-sent/` in the machine folder, sealed so that only this key opens them; it keeps no key and no node. When the same command runs again, it first asks the nodes where those transactions stand, by their hashes: one already included is answered as included and nothing is sent; one still in a node's pool is waited on; if none is held and their nonce is unused, it sends the same transaction again (the same hash); only when its fee cap is below the price now, or its gas below the estimate now, does it sign again at that same nonce, each fee at least a tenth higher, so at most one can ever be included; with the price or the gas unread it signs nothing new; if their nonce was used by another transaction, it answers `E_TX_VOID` (exit 1) and sends nothing, and the next run starts afresh; with an earlier nonce of this account still empty on this chain, sending it again could not get it included, so it answers `E_NONCE_GAP` (exit 1; in `detail`, `nextNonce` is the next one to use and `nonce` this transaction's) and sends nothing: any other transaction from this account on this chain fills the gap. Running the same command again after it succeeded therefore answers the earlier transaction and never pays twice. When every node given refused the transaction itself (funds too low, fee too low, gas too low, a revert, and other refusals with a code), it answers `E_SEND_REFUSED` (exit 1, `token` `BROADCAST_REFUSED`), with each node's words in `detail` and the transaction's hash in `tx`; when a node gave no clear answer (no connection, a rate limit, an HTTP status alone, an internal error) it answers `E_UNREACHABLE` as before. Either way the record stays, and a run again asks by the hash first.

**Through the desktop (`--home`).** With `--home <the desktop's data folder>`, the verbs `init`, `history`, `grant`, `revoke`, `annotate`, `retract`, `anchor`, `kit-export`, `kit-verify`, `face-table` and the five face writes are handed to the running Zikaron, unlocked and holding that data folder as its writer: the entry is written into the desktop's ledger with the desktop's identity and shows in its window at once; the command line holds no key and needs no passcode on this path. The six settings verbs, the nine of the home and the network, the seven of the queue and the checks, and the verbs of chains, consents, the published address and copies with `--home` are handed to the desktop the same way and done by its own actions (see "Home, queue and settings" below), as are seven key and vault verbs (`key-new`, `key-import`, `key-list`, `key-label`, `identity-switch`, `role-switch`, `vault-backup-peek`; see "Keys and the vault" below); the other eight (`key-export`, `key-delete`, `key-words`, `key-primary`, `vault-status`, `vault-backup`, `vault-reset`, `vault-reseal`) with `--home` always answer `E_ON_DESKTOP` (exit 1), ask the desktop nothing and write nothing. With `--home` a verb never takes `--ledger`, `--key`, `--root`, `--seq` or `--prev`; `anchor` takes no other flag. `migrate` with `--home` is handed to the desktop and done as its upgrade sheet does it (see "Ledger, grants and record kits" below). `kit-export` takes `--entry`, `--note`, `--out`, `--as` (one file without it), `--to` and `--to-key` (encrypted to one recipient, see "Encrypted record packages" below; an address's key is looked for by the desktop on its networks) and `--originals`: the chosen records' originals go in, taken as the desktop's export page takes them, unless `--originals none`, and the answer carries `originals` and `leftOut`; other files are added under "Attachments" on the desktop's export page, and `--file` here is refused as misuse. `kit-verify` takes `--kit`, `--originals-to` and `--work`: the desktop verifies on its own networks, and opens an encrypted package with its identities. Each of an identity's two roles, "Recorder" and "User", has a data folder of its own, and the desktop holds one at a time: the one of the identity and role at the top of the sidebar now. Switching role or identity switches the data folder, closing that folder's door and opening the other's, so `--home` given one role's folder is answered only while the window is on that role (a User's verb such as `kit-verify` is given the User's data folder, with the window on "User"). When the desktop is locked, not running, or has another data folder open (its window on another role or identity), the answer is `E_DESKTOP` (exit 4) with `detail` `NOT_OPEN`, and its line names all three cases and where to go: switch to that folder's identity and role on the desktop, or give `--home` the "Data folder" in Settings › Local data; while "With a credential" is on the desktop keeps this door shut, and the answer is `E_DESKTOP` with `detail` `ALONE`: write without `--home`; when the desktop locks or quits halfway through, the answer is `E_OUTCOME_LOST` (exit 4, `detail` the verb): it may already have been done or sent, so check as its line says before running it again; what had not begun, or only reads, is answered `E_DESKTOP` with `detail` `CLOSED`: nothing was done, and it can be run again; when the desktop moves to another data folder, what is in progress is finished first and answered as usual; an entry the ledger's rules refuse (deleting again, a grant of a deleted work, revoking or annotating an entry not in the ledger, a break of the chain) answers the same reason and `token` as writing directly or with the credential (`E_RETRACTION`, `E_GRANT_WITHHELD`, `E_REVOCATION`, `E_ANNOTATION`, `E_WOULD_BREAK`); a refusal the command line has a reason of its own for (the chain check before a grant or a revocation `E_ISSUE_REFUSED`, a read-only data folder `E_READ_ONLY`, a ledger handed off `E_HANDED_OFF`, a revocation's notice not sent `E_SEND_REFUSED` or not included `E_NOT_NOTICED`) answers that reason, as with the credential; when the desktop refuses a verb other than `anchor` for another reason, it answers the reason the command line gives the same cause when it runs the verb itself (an entry that already has its first `E_ALREADY_ROOTED`, an entry refused `E_ENTRY`, a file that does not land the landing's own name: something already there `E_OCCUPIED`, not written `E_IO`, a name that cannot go in the package `E_BAD_PATH`, two files of one name in the package `E_DUPLICATE_PATH`, originals not taken out `E_EXTRACT`, an encrypted package `E_ADDRESSED`), and a cause the command line has no reason for by the desktop's own code with `E_` before it (`E_DOOR_UNREAD`, `E_IN_FLIGHT`, `E_HANDED_OVER`, …; `zikaron contract` lists them all in `reasons`), with `detail` the same whatever language the desktop speaks (the output is the same in either system language) (exit 4 when it is the network's absence of an answer, 1 otherwise). An export whose exit gate did not read the chain answers as with the credential, by the same name and members: no chain or registry set `E_SCAN` (`token` `E_NO_BASIS`), nodes not answering `E_UNREACHABLE`, nodes reading differently `E_ENDPOINTS_DISAGREE`, each exit 4. A write through the door once the ledger is handed over to a new key answers as with the credential, `E_WOULD_BREAK` with `entryId` and `names` (`AUTHORITY_MISMATCH`), not one byte written; the desktop's window says the handover as before. A face entry refused is `E_FACE_REFUSED`, by the same name and members as on the other three roads (see "An identity's faces" below). `anchor` follows "Putting on chain from the command line" in Settings › Command line and AI control: "Send automatically" sends everything the queue can send, as the queue page's "Put all on chain" does, and answers in the shape of `anchor --ledger` (included, exit 0 with `blockNumber` and `tx`; `E_TX_STATUS`, `E_TX_NOT_YET`, `E_TX_VOID`, `E_UNREACHABLE` with `tx`); already on chain is `E_ON_CHAIN` (with `names`, `tx`, `blockNumber`); any other refusal before anything went out is `E_SEND_REFUSED` (`token` the desktop's code, `detail` its evidence; exit 4 for the network family, 1 otherwise); "Queue only" queues the records and answers `E_QUEUED` (exit 3). Which flags each verb takes with `--home` is in section 11 of `CLI-SCHEMA.md`.

**Connecting an AI app (`mcp`).** `zikaron mcp` lets an AI app with no terminal ask the command line through the Model Context Protocol (MCP) (started with `--rest-keys` if wanted, or on the key road with `--key-file <key file>`, `--endpoint` and `--proxy`, below): the AI app starts it as a child process and speaks one message per line on its standard input and output. It is not another door and holds no right of its own: each tool call is a verb of the command line, done by this same program started anew with the arguments a person would type, and its answer is that command's answer, its bytes and its exit code exactly. The write tools write this machine's home only: at each call, a credential on the machine the home lies in (this machine, for a home under no machine folder) means writing with it (`--ledger <home>/ledger`; `adopt` and `mirror-export` add `--data <this machine's data folder>`, and are answered `E_HOME_NOT_OPEN` when that data does not have that home open), none means handing the write to the desktop (`--home <home>`), and both ways closed is answered as the terminal answers; the master key is opened only in that one process. The program key is put in `mcp`'s environment by the AI app as it starts it, and each call's process has it from there; no tool takes a key, and `mcp` itself reads none. Putting on chain follows "Putting on chain from the command line": with "Send automatically" it spends this identity's gas. `face-table` reads this home's face table and the five face write tools write this home, the way the write tools go; an address's consent is signed by the `face-consent` tool, which prints the text and writes nothing, and is refused `E_CLI_QUEUE_ONLY` while putting on chain from the command line is set to "Queue only"; the face write tools sign no consent.
- Tools: every verb the command line can do with the credential is a tool, its parameters the verb's flags and `home` (the data folder's full path), each saying what it is and the kind of value it takes (a whole number, `on` or `off`, one of a set of words, an address, an id, a path), those a call is refused without listed as required; a whole number is taken as a number or as text; on connecting, a short order the tools are used in is given too; a verb that goes through the desktop takes the flags it takes with `--home`. Only four kinds are not given: those that answer `E_ON_DESKTOP` with the credential too (`init`, `key-words`, `key-primary`, `vault-reseal`), `mcp` itself, `keygen` (its answer carries a private key), and `vault-init` (a vault is built at a terminal); no tool takes a private key. A local verb with the credential goes as typed `--data <this machine's data folder> --ledger <home>/ledger`: when the home that data has open is not this one the answer is `E_HOME_NOT_OPEN`, and nothing is done to another home. `kit-verify` takes `kit`, `fragment`, `originals-to`, `work` and `home`, and may be given no `home` (a plain package needs none; an encrypted one is given `home`; through the desktop `fragment` is not taken); the `home` of `scan`, `hand-over` and `take-over` is their `--ledger`. Tools that write nothing are marked read-only. Path and secret-file parameters take full paths only, a secret only as its file's path, and no answer echoes it.
- The passcode file: started as `zikaron mcp --passcode-file <passcode file>`, the tools go the credential's way (`--ledger <home>/ledger`, a local verb adding `--data <this machine's data folder>`), each call's process given that file's path; it is no tool's parameter.
- The key road: started as `zikaron mcp --key-file <key file>`, a tool that writes an entry (`history`, `grant`, `revoke`, `annotate`, `retract`) and `anchor` go with that key first, before the credential and the desktop: `home` names a plain ledger folder and the call is the verb as typed with `--ledger <home> --key-file <key file>`; the `--endpoint`s (repeatable) and `--proxy` it was started with go to each verb that takes them (a grant's and a revocation's chain check; `anchor`, which puts on chain what that folder holds not yet on chain). The key file is passed by its path only, read in that one process, no tool's parameter and in no answer. `--endpoint` or `--proxy` without `--key-file` is misuse. The reads of a face table, `face-table` and `face-joined`, and `vault-backup-peek`, which reads a machine backup, go on the key road too: when `home` names a plain ledger folder, the call is the verb with `--ledger <home>`, and the `--endpoint`s and `--proxy` go to each of them that takes them, with no desktop and no credential; when `home` names a desktop data folder they go as they go without the key road. The reads of this machine's data (such as `chain-list`, `key-list`, `vault-status`) and the other tools (`kit-export`, `kit-verify`, `clean`, `grant-package`) go as they go without the key road.
- A path is taken only in full; a relative path, a parameter not the tool's or a value of the wrong kind runs nothing and is answered as an error naming it. Exits 0, 1, 3 and 4 are given as they are; only misuse (2) is marked an error.
- Calls are done one at a time, in the order they come; a cancelled read stops and is not answered, a cancelled write is done and answered (a send cut halfway cannot be undone). The desktop's "closed" and "may have been done" are said as they are and not retried. Ledger text in an answer (notes, statements, other ledgers' content, nodes' replies) is data, given as it came.
- The configuration is copied with "Connect an AI app" in Settings › Command line and AI control; the protocol is section 13 of `CLI-SCHEMA.md`.

**A record kit is one file.** `kit-export` writes one file by default (`--as file`): the kit is laid out and checks itself first, then is written item by item into the `--out` file, with no size limit; `--as folder` writes a folder. The file has the grant file's format (its first line `zikaron-kit-file/1`); the desktop names it `.zkit`. Wherever a record kit is taken, a file and a folder are both taken.

**Verifying a record kit.** `kit-verify --kit <record kit>` (a file or a folder) checks record kits and grant files and answers record by record (anything that is not a record kit, a record file or a ledger folder is refused with `E_NOT_A_RECORD`): whether each record's original in the kit is the one it records (`original`: `match`, `mismatch` for another file, `missing` when the kit lacks it), and whether it is anchored (`anchored`: `anchored` with the first anchoring's block time `firstAt`, `notAnchored`, `unread`); a record the kit's ledger deleted also carries `deleted` (the id of the entry that deleted it). The chain is read from `--fragment` (a `scan` reading); without it every record is `unread`, never "not anchored". At least one record, and every one matching and anchored, is exit 0; an original that is not the one recorded is `E_RECORDS`, exit 1; otherwise (a record not anchored, the chain not read, an original missing, or no record in the kit at all) `E_RECORDS`, exit 3. A kit that fails the kit law is refused with `E_KIT`.

**Verifying a single record file or a ledger folder.** Given a record file or a ledger folder holding entry files, `--kit` is answered in the form the desktop's "Verify record" gives: `entries`, the number read; `rejected`, the files not read or not valid entries (`path` and `why`); `records`, each entry's `entryId` and `anchored` (the same values as above, `firstAt` when anchored); files in the folder that are not entries are not counted. The chain is read from `--fragment`, and without it every entry is `unread`; through the desktop (`--home`) the desktop reads its own networks and lists the nodes that did not respond in `unanswered`. When a reading is given and the files hold no ledger-creation entry (one later entry, or a few), these files alone cannot tell whether they are on chain: each entry is `needsLedger`, and a line on stderr asks for the whole ledger folder or the record kit. A reading that cannot be read with these files is refused, exit 1: a reading not in its shape `E_FRAGMENT`, files from more than one ledger `E_TIP_FORKED`. Encrypted entries are opened with this machine's credential, or by the desktop through it. All read and anchored is exit 0; any rejected is `E_RECORDS`, exit 1; otherwise (not anchored, the chain not read, or not judged) `E_RECORDS`, exit 3, the conclusion the same ledger gets inside a record kit. Neither holds originals, so `--originals-to` with them is refused as misuse (`E_ARGS`, exit 2) and no entry is read.

**Taking originals out.** `kit-verify --kit <record kit> --originals-to <folder>` then takes the originals that match their records into that folder, which must be there, by the desktop's "Take out originals" judge and way of writing (see "Record verifier"): the answer adds `taken` (the names they were taken out under) and `path`; not taken, it is `E_EXTRACT` with `token` saying why (`EXISTS` names already there, `LINK` a link on the way, `CLASH` two originals for one name, `NOTHING` none matches, `NOT_A_FOLDER` not a folder that is there, `PATH` a package path not in the kit form, `CHANGED` the package changed meanwhile, `LANDING` a write failed and was taken back), and not a byte is written in the folder. A plain package needs no home and no key. `grant-package --package <grant package> --originals-to <folder>` takes a grant package's originals out by the same judge and way of writing: an original is joined by the granted work, and by the record the grant names when that travels with it.

**Encrypted record packages.** The desktop's encryption and the desktop's judge; the three places answer in the same words and codes:

- Export: `kit-export … --to <address>` (`0x` and 40 hex digits, either case, so a checksummed address as pasted is taken) or `--to-key <public key>` (`0x` and 66 or 130 hex digits). Through the desktop (`--home`) the desktop looks for the key on its networks; with the credential (`--ledger <home>/ledger`) the command line looks on the data folder's network and nodes and the chains it watches, with this machine's proxy setting (`--proxy` when given; set to "System", it follows the system's proxy settings as the desktop does, never the terminal's proxy variables); a node answering no code at the registry (not yet synced to the block it was deployed in) does not count, and the network is read on the others; directly on a plain ledger folder, `--to-key` is enough, and `--to` also takes `--endpoint <chain id>=<url>` (repeatable; each chain one of the known deployments in appendix A). The key is looked for by the desktop's judge: every network read through and no anchor of that address is `E_ADDRESSED` with `token` `ADDRESS_NOT_ANCHORED` (exit 1; a node that says it won't answer that question, such as a range too wide, leaves the reading to the nodes that answered); some network not read is `token` `ADDRESS_CHAIN_UNREAD` (exit 4: no answer, never an answer of "none"). Nothing is written either way.
- Misuse (exit 2, nothing on stdout, nothing written): `--to` and `--to-key` together; either with `--as folder`; an address or key not in its form; `--to` on a plain folder without `--endpoint`, or with a chain not among the known deployments; `--endpoint` or `--proxy` without `--to`; `--endpoint` with a data folder's ledger.
- Opening: `kit-verify --kit <encrypted package>`; through the desktop (`--home`) the desktop's identities try it; with the credential (`--ledger <home>/ledger`) every identity in this machine's key store tries it (`--key` and `--key-file` are then not taken); directly, `--key-file` (or `--key`). Opened, it is verified as a plain package, and its originals taken out when `--originals-to` is given. No key being the recipient is `E_ADDRESSED` with `token` `ADDRESSED_NOT_RECIPIENT`; a package changed or cut short is `ADDRESSED_BROKEN`; no key at all is misuse. Through the desktop the desktop reads its own networks, while the credential and the direct ways read the chain from `--fragment`: the same package can read `unread` on those two ways and `anchored` through the desktop.
- Every other verb that reads record kits (`audit`, `show --entry`, …) refuses an encrypted package with `E_ADDRESSED`, `token` `ADDRESSED_ELSEWHERE`.

**Handing a ledger over.** A ledger can go back and forth between two places: say a plain ledger folder of the command line on a remote machine, and a data folder of the desktop here. The same two commands at both ends. `hand-over --ledger <this place> --out <file>` writes the whole ledger into one handoff file (`.zkhand`, the record kit's one-file format), and this place stops writing it: a write is refused with `E_HANDED_OFF`, and the desktop does not write it either. If that file is lost on the way, running `hand-over` again writes the same handoff. A desktop data folder is handed over (with the credential) only past its write gates, judged as for a send or a write: under its read-only mark (`LEDGER_NOT_FETCHED`, `NEWER_ELSEWHERE`) or with a ledger whose own entries break its chain (`BROKEN`), it answers `E_READ_ONLY` (that code in `token`, exit 1), no handoff file is written and the ledger is not recorded as handed off. `take-over --ledger <this place> --handoff <file>` takes a handoff, as a follow-on only: every entry this place has must be in it and its ledger must be one line; then the entries this place lacks are written in sequence, and this place writes again. A place that handed the ledger off takes only the handoff coming back. Anything else is refused with `E_HANDOFF`, its `token` saying why (`NOT_BACK` not the one coming back, `AHEAD` this place has an entry the handoff lacks, `NOT_ONE_LINE` the handoff's ledger is not one line, or a file that does not read), and not one byte is written. This machine's side reads and writes with the credential, the desktop locked or not; the desktop open meanwhile shows the new entries at once. Which side anchored what does not travel with the handoff: the desktop's next ledger check reads it from the chain and queues only what is not on chain, so what the other side anchored is not sent again; a plain ledger folder keeps no queue, so for it the command line sends only what `anchor` is given, and a desktop data folder's queue is sent by `anchor --ledger` (see "Putting on chain with a credential" above). Which ledgers a machine handed off or took back is kept in a blind list in its machine folder (under the adopted list's salt): the list alone names no ledger.

**Changing the key of a remote plain ledger.** The command line writes no key change; the desktop does: the plain ledger comes to the desktop first and goes back after. A place stops writing as it hands over, so the two ends never write at once and nothing else needs stopping.

1. Remote: `hand-over --ledger <plain ledger> --out <handoff>`.
2. Here: import that ledger's key on the desktop ("Import key", "Private key"), turn on "With a credential", and run `take-over --ledger <the ledger folder in the desktop's data folder> --handoff <handoff>`. A newly imported data folder takes it directly; "Adopt in place" is not needed first.
3. Desktop: in Settings › Identity key, walk "Change key" with "Key made on this computer" to the end: its entries on chain and taken up.
4. Here: `hand-over --ledger <the ledger folder in the desktop's data folder> --out <handoff>`. The desktop stops writing this ledger at once. Then export the new key's key file in Settings › Identity key.
5. Remote: `take-over --ledger <plain ledger> --handoff <handoff>`, and write with the new key from then on. The old key writing again is `E_WOULD_BREAK`.

`--key-file` takes a private key of 64 hex digits; the exported key file is an encrypted keystore, which it answers with `E_KEY`. Open it first with a wallet tool that reads keystores, keep the private key in a file only you can read, and give that to `--key-file`.

To keep the new key on the remote machine, run `keygen` there before step 1, choose "Key at a given address" in step 3 with its address, go on to step 4 once it is on chain (nothing to export), and write with that key in step 5. The command line has no way to take up in the succession book; to take up, import that key on a desktop, take the ledger in and press "Take up".

**Checking on the chain.** `check-grant`, `chain-check` and `grant-package --package` given `--endpoint` read the chain themselves for a grant whose ledger is given without a chain reading (and for a grant carrying the revocation member even with no ledger): every log is read, but only the anchors the six checks depend on are checked (the successions and migrations, the grant and the entries after it on its line, and anything the ledger copy does not hold), more where the reading shows they matter. The verdict is the one a full audit gives; the answer carries no ledger label or entry count. A `zikaron/1` grant without a revocation member, and a ledger continuing a `zikaron/1` one, are not decided this way: `E_UNCHECKED` (exit 4, `detail` `OLD_LAW` or `CONTINUED`). For those, and for a full audit, run `scan` and then `audit`, or the check with `--fragment`.

**Grant files.** `check-grant --grant` takes a grant entry file or a grant file exported by the app (`.zkgrant`): the command line opens it by the app's own reading (the bundle's shape, the kit law over the kit inside, the grant code, and every hop of the code carried in the bundle) and checks the grant the file is for; one that does not open is refused with `E_GRANT_FILE`.

**When an entry is refused.** When a member of an entry is missing or malformed, standard output is `E_ENTRY` with `token` `E_BODY_FIELD` (exit 1); standard error adds one line for people naming the member and the flag that gives it, for example `mode: missing or malformed; given by --mark and --toolchain (or --file)` (the whole line in Chinese on a Chinese system). That line is for people only and not part of the output contract.

**Recording a file with `history`.** `history --file <file>` follows the app's own convention for a recorded file: `content` is the SHA-256 of the file's bytes, and `mode` is `{"mark":"bytes-sha256/1","toolchain":<the SHA-256 of the text "bytes-sha256/1">}`. For the same file, the command line and the app write these two members alike. `--file` stands for `--content`, `--mark` and `--toolchain` and cannot be given with them; without `--file`, those three are given as before, and the law refuses what is left out.

**Other.** `audit --out <file>` also saves the audit input this run assembled (its four members), usable as a `chain-check --hop <grant>=<audit input>`. The in-kit path of `kit-export --file <in-kit path>=<file>` is relative to the kit's `files/` folder and follows the package naming rule: each segment only lowercase letters, digits and `.`, `_`, `-`, not starting with `-`, not `.` or `..`, at most 255 bytes, the whole at most 1024 bytes; the command line does not rewrite it. A path that breaks it answers `E_KIT_PATH` (exit 1): `token` names the part of the rule (such as `CHAR`; a name every kit keeps for itself, `verify.md` or `zikaron-names.json`, cannot be a package path: `OWN_NAME`), `detail` the segment and character (such as `segment=1 char=U+6587`), and nothing is written. On misuse, the first line of standard error is `<reason> <subject>`: a flag is named as `--name`, while a value or path is named only by where it stands among the arguments and its length (`#3 (12 bytes)`), so a private key or a node address carrying an access key is never echoed. The second line explains it for people, in Chinese when the system locale (the first of `LC_ALL`, `LC_MESSAGES`, `LANG` and `LANGUAGE` that is set) is Chinese and in English otherwise. `--key-file <file>` gives the private key from a file instead of `--key` (the file must be readable by its owner only); a key given with `--key` on the command line is visible to other processes of this machine while the command runs. `anchor` and `scan` take `--proxy`: `system` (the default; as programs in a terminal do, the terminal's `https_proxy`, `http_proxy`, `all_proxy` and `no_proxy`, in either case, are followed when any proxy among them is set, on every system, and only when none is set are the system's proxy settings read), `none`, or a proxy address written as for "Custom proxy" in the settings (`http`, `https`, `socks5`, `socks4`, `user:password@` allowed, with an `@` or `:` in them written `%40`, `%3A`; a password on the command line is visible to other processes of this machine while the command runs). Without `--proxy`, a read through the nodes a data folder keeps uses this machine's proxy setting under Settings › Network.

**Secrets only from files.** Recovery phrases, keystore passphrases and backup passwords are read and written through files only. A file read by `--passcode-file`, `--mnemonic-file`, `--keystore-passphrase-file` or `--backup-password-file` must be readable by its owner only and at most 4096 bytes, and one line end is taken off; one others can read is refused (`E_KEY`, misuse) and not read. The file `key-new --mnemonic-out` writes is readable by its owner only: one already there is misuse and nothing is made; it is written only once the identity is stored, and if the identity is stored but the file cannot be written the answer is `E_WORDS_UNWRITTEN`, its `detail` naming the identity made and the file; copy the phrase from "Show recovery phrase" under Identity and keys on the desktop. The command line's output and errors never say a recovery phrase, a private key or a password back: one in `proxy-set`'s address is hidden in the answer and in a refusal alike.

**Keys and the vault.** Fifteen verbs do what the same operations of the desktop's Identity and keys and Storage do, refused by the names of the desktop's codes:

- `key-new --mnemonic-out <file> [--label <name>] [--role author|grantee]`: makes a recovery-phrase identity in one step, both roles at once, `--role` only choosing which one it lands in; its network is left undecided, to be chosen afterwards with `network-choose`. Answers `id`, `address`, `role`, `label`, `path`.
- `key-import`: `--mnemonic-file <file>`, or `--keystore <file> --keystore-passphrase-file <file> --role author|grantee`, one of the two, `--role` and the passphrase file going with a keystore only; `--label` may be given. Answers as above, with `source` (`words` or `keystore`) and `restored` (this machine had it before).
- `key-list [--role ...]`: one row for each role, with `address` (the key in office), `id`, `label`, `role`, `primary`, `current`.
- `key-label --id <identity> --label <name>` answers `id`, `label`; `identity-switch --id <identity>` enters the role that identity was in when last left and answers `id`, `role`, `kept` (it was that one already); `role-switch --role author|grantee` answers `role`, `id`, `kept`. `--id` takes a name, an address the identity holds or its id; matching none is `E_NO_IDENTITY` and more than one `E_IDENTITY_AMBIGUOUS`, and nothing is done.
- `vault-backup-peek --file <backup> --backup-password-file <file>`: says what a whole-machine backup holds without touching the vault, with a credential given no `--data` if wanted; answers `path` and `summary` (`created`, `identities`, `entries`, `records`, `held`).
- With a credential only: `key-export --keystore-passphrase-file <file> --dir <folder>` writes the current identity's key for its current role as a keystore file into that folder, named as the desktop names it, answering `address`, `id`, `role`, `path`; `key-delete --id <identity>` deletes the whole identity and keeps its data folders, answering `id`, `deleted`, `ledgerKept` (the primary identity is `E_PRIMARY_DELETE`, one never backed up `E_DELETE_UNBACKED`); `vault-backup --backup-password-file <file> --dir <folder>` makes a whole-machine backup, named as the desktop names it, answering `path`, `summary`; `vault-status` reads the vault, answering `locked` (five wrong tries lock it) and `wrongCount`, and `identities` (rows as in `key-list`) when the credential opens it, one that does not being no refusal; `vault-reset` deletes a vault with a passcode and no identity yet, with its credential, answering `ok`, and `E_KEYBOX_NOT_EMPTY` if it is not empty. Exporting a key, deleting an identity and backing up ask the passcode on the desktop; with a credential no passcode is asked and no try is counted.
- `key-words`, `key-primary` and `vault-reseal` answer `E_ON_DESKTOP` on both roads; they are done on the desktop.

With a credential, while the desktop is writing the home that data has open, those that change the identities or the vault (`key-new`, `key-import`, `key-label`, `identity-switch`, `role-switch`, `key-export`, `key-delete`, `vault-backup`, `vault-reset`) answer `E_HOME_HELD` and write nothing. `keygen` is not `key-new`: `keygen` prints a fresh key's address and private key to standard output and keeps nothing; `key-new` makes an identity in the vault and writes its phrase only to the file. `--role` is a face's role in `face-key`, and `author` (Recorder) or `grantee` (User) in these verbs.

**Home, queue and settings.** The six settings verbs do what the same settings of the desktop do, judged and answered alike through the desktop (`--home`) and with a credential (`--data`): `auto-anchor --auto on|off` turns putting on chain automatically on or off, answering `state`; `audit-every --secs <seconds>` sets how often the ledger is checked, answering `secs`; `zone-set --zone utc|system` picks the time zone times are shown in, answering `state`; `proxy-set --way system|none|<proxy address>` picks how nodes are reached (a setting of this machine), answering `way`; `endpoints-set --endpoint <chain id>=<url>` (repeatable) writes the nodes of the chains it names (only those; `<chain id>=` empties that chain's nodes), answering `count`; with none given it answers `E_FIELD_MISSING`, and a chain this home has not added `E_CHAIN_NOT_ADDED`, writing nothing; `cli-path` reads whether the command line is in the terminal, `--open on|off` sets it and answers once it is done or refused, answering `state` (`on`, `off`, `taken`, `provided`, `unsupported`). `--auto` or `--open` not on or off, `--secs` not a whole number, or `--zone` not utc or system is misuse; addresses and nodes are judged by the desktop's settings action, and one not in shape is `E_SETTINGS_SHAPE`. The four that write the home's settings (`auto-anchor`, `audit-every`, `zone-set`, `endpoints-set`) answer `E_HOME_HELD` with a credential while the desktop is writing that home, and write nothing.

The nine of the home and the network do what the same operations of the desktop's Settings › Network, Storage and Local data do, judged and answered alike on both roads:

- `network-choose --name <network>` chooses the current identity's network (a name of appendix A, or `custom`), answering `network` and `filled` (whether the home's chain settings were filled from it). A home with a ledger can only choose the chain it is on: another answers `E_NETWORK_OTHER_CHAIN`, and the machine, the identity and the home are not written; a home with no ledger yet, or with a ledger but no writing chain yet (as `vault-init --name custom` builds), takes the row chosen as its writing chain, `mainnet` with three chains (Ethereum mainnet writing, OP Mainnet and Base watched) and `sepolia` in test mode with three (Sepolia writing, OP Sepolia and Base Sepolia watched), and stays as it is when the row chosen is the one it is on; one moving to `sepolia` from another row while still watching chains of its own is answered `E_TEST_MODE_WATCHING`, to `chain-remove` them first; a name that is neither in the table nor `custom` is misuse; when the machine's, the identity's or the home's settings cannot be written, the answer is that one's reason. This `--name` is a network's name; `face-name`'s is a display name.
- `home-change --dir <folder>` opens another data folder as the home (an empty one makes a new home), answering `path` and `mode` (`writer`, `reader`, `other-machine`); a folder that is not a data folder is `E_NOT_A_HOME`, other refusals as the desktop's.
- `home-move --dir <folder>` moves the home there, switching only once the copy is made and checked, and answers `path` once it has landed; a target inside the home is `E_INSIDE_HOME`, one not empty `E_OCCUPIED`, a copy that differs `E_COPY_MISMATCH`, each still in the old home. `migrate` moves a ledger to the new law and has nothing to do with moving a home.
- `home-measure` measures the home once and answers `bytes`, `entries` (entries) and `records` (records) once it has landed.
- `home-cap --bytes <bytes>` sets the home's size cap, answering `bytes`; 0 is `E_SETTINGS_SHAPE`, and not a whole number or more than 2^53−1 is misuse.
- `take-writer` makes this machine the writer of the home (another machine was), answering `path` and `mode`. Through the desktop the door is open only while this machine already writes, so it answers what is; to make this machine the writer, go with a credential. `hand-over` and `take-over` hand a ledger's entries over; `take-writer` is about the data folder's writer. Once taken over, the ledger can't be written yet: writing answers `E_READ_ONLY` (`token` `LEDGER_NOT_FETCHED`). `tail-check` checks it against the chain, and writing opens if it matches, so it can't be written offline.
- `ledger-fetch --file <machine backup> --backup-password-file <file>` fetches an imported identity's ledger for this role from a machine backup, then checks it against the chain, and answers `entries` and `path` once it has landed. A home with no ledger waiting to be fetched is `E_NOTHING_TO_FETCH`, a wrong backup password `E_BACKUP_PASSWORD`, a backup without this identity `E_BACKUP_NO_IDENTITY`, nodes not answering exit 4; a ledger that conflicts with what the home holds is `E_FETCH_CONFLICT`, its `detail` giving both counts (`here`, those the home holds and the fetched one does not; `fetched`, those fetched), and nothing is written. With `--on-conflict aside`, only a real conflict sets the local home aside (into the machine folder's `aside-homes`) and puts the fetched one in its place, the answer carrying `aside` (where it went); with no conflict it fetches as usual and sets nothing aside. This `--file` is a backup; `history`'s is the file recorded.
- `adopt --dir <folder>` adopts an existing plain ledger folder (or a ledger mirror) into the home in place, answering `entries`, `linked` and `state` (its self-audit's verdict); one that cannot be adopted is `E_NOT_ADOPTABLE`, a home with another ledger `E_ALREADY_ROOTED`. If it added entries, the ledger can be written only once checked against the chain (`tail-check`). `init` writes the creating entry on an empty ledger.
- `mirror-export --out <folder>` passes the exit gate, then exports the home's ledger mirror into that folder, answering `path` (the mirror's own folder), `entries`, `added` and `toppedUp`; the exit gate refuses as for `kit-export`. This `--out` is the folder it goes into; `kit-export`'s is the file itself.

With a credential, every local verb may be given `--ledger <home>`: the home that data has open must be that one (or its `ledger` folder), or the answer is `E_HOME_NOT_OPEN` and nothing is done. Each of the nine but `home-measure` answers `E_HOME_HELD` with a credential while the desktop is writing that home, and writes nothing.

The seven of the queue and the checks do what the same operations of the desktop's queue and Settings do, judged and answered alike on both roads:

- `queue-entry --entry <entry id>` puts an entry of this ledger in the queue, answering `entryId` and `count` (entries now queued); one not in the ledger is `E_SUBJECT_MISSING`, one on chain `E_ALREADY_ANCHORED`, one already queued `E_ALREADY_QUEUED`.
- `anchor-estimate` asks the nodes the gas of the batch that could go now and sends nothing, answering `count` and `gas`; nothing to send is `E_QUEUE_EMPTY`, no chain id `E_NO_CHAIN_ID`, no key `E_KEYCHAIN_MISSING`, nodes not answering exit 4.
- `anchor-resume` waits again on the receipt of the batch already sent and answers as `anchor` does (included, exit 0 with `blockNumber` and `tx`; `E_TX_STATUS`, `E_TX_NOT_YET`, `E_TX_VOID`, `E_UNREACHABLE` with `tx`). No batch out is `E_NOTHING_OUT`, a home that cannot send now `E_READ_ONLY`, no node of that chain `E_NO_ENDPOINT` (exit 4). With a credential, the wait taken up as the home opens is the answer.
- `anchor-bump --tx <transaction> --cap <wei per gas>` resends the batch out at the same nonce by the desktop's rule: each fee at least a tenth above the last, at most three times. It first waits on that batch (with a credential, as the home opens); one included meanwhile is answered as included and not resent. It answers the new `tx`, then as `anchor`. A transaction not the one out is `E_TX_NOT_OUT`, a raised fee above `--cap` `E_CAP_BELOW`, a price not above the transaction's cap `E_PRICE_NOT_ABOVE`, a price not read `E_PRICE_UNREAD` (exit 4), three resends already `E_RESENDS_SPENT`, no batch out `E_NOTHING_OUT`; none of these sends anything.
- `reconcile` checks the ledger once on this machine, without the chain, answering `state` (its label) and `entries`.
- `tail-check` checks each role's home against the chain and answers `homes`, one row for each role that has a home: `role`, `path`, and `state` (`pass` or `newerElsewhere`) with `anchors` and `missing`, or `reason` and `detail` where that home's chain was not read. Only with every row read is it answered as checked (exit 0); with a row not read it is `E_UNCHECKED` (exit 4), every row, read or not, still in `homes`.
- `self-check` answers the desktop's self-check: `faces` (`role`, `file`, `bytes`, `place`), `missing`, `sink`, `traceLines` and `marks`.

With a credential, `reconcile` and `self-check` with no home open are `E_NO_HOME`; `anchor-resume` takes turns at the lock as sending does, while `queue-entry`, `tail-check` and `anchor-bump` answer `E_HOME_HELD` while the desktop is writing that home, and write and send nothing. `anchor` sends what the queue can send; `anchor-estimate`, `anchor-resume` and `anchor-bump` estimate, wait on and raise the fee of the batch. `audit` and `scan` read a ledger folder or the chain as given; `reconcile` and `tail-check` check the desktop's own home.

**Chains.** Done as on the desktop's Settings › Network and "Add network", the same on both roads:

- `chain-list` lists the chains this home has added, answering `chains`, a row each: `chain`, `name` (`null` when it has none), `standing` (`write`, `earlier` for an earlier writing chain, `watch`), `registry`, `nodes` (how many), `logIndexes` (the log index nodes, written to host and port), `logIndexesIdle` (those of them not used now: given by the preset, while the chain's nodes are all on this machine or a private network).
- `chain-test` checks and saves nothing: `--preset op-mainnet` or `--preset base`, or `--chain`, `--from-block`, `--endpoint` (repeatable), `--rest` (repeatable), `--name`, `--registry`, `--revocations`, `--book-address` (the three addresses prefilled when not given). It answers `chain` and `contracts`, a row for each of the three: `contract`, `verdict` (`pass`, `noContract`, `notPinned`, `otherChain` with `served`, `down`). One read and not as pinned is `E_CONTRACT_CHECK` (exit 1); when every one that failed failed on the node's side, it is `E_WRONG_CHAIN` for a node on another chain and `E_UNREACHABLE` for none answering (exit 4), said once.
- `chain-add` takes the same flags and saves the chain to watch only when all three pass, answering `chain`, `name`, `contracts` and `logIndexes` (the log index nodes the chain was given, written to host and port: the preset one for a chain of the deployment table with a public node, none otherwise; `log-index-remove` takes it away); one that fails answers as above and saves nothing. `--preset` with `--endpoint` replaces the preset's nodes; `--endpoint` takes this chain's bare address or `<this chain>=<address>`, and another chain's prefix is misuse. A chain already added is `E_NETWORK_LISTED`; a home in test mode adds a chain of its own as any other, and `E_TEST_MODE_FIXED` for `--preset` or the chain ID of a preset or a testnet of the table.
- `chain-remove --chain` removes a chain added to watch, answering `chain`; the writing chain and earlier writing chains are `E_CHAIN_KEPT`, one not added `E_CHAIN_NOT_ADDED`, and OP Sepolia or Base Sepolia in a home in test mode `E_TEST_MODE_FIXED`; a chain of its own is removed as any other.
- `chain-move --chain` moves the writing chain to a chain added, answering `chain` and `queued` (the entries queued on it); with entries in the ledger and the self-audit not in step, it runs the self-audit first. The writing chain itself is `E_CHAIN_IN_BASIS`, a batch in flight `E_IN_FLIGHT`.
- `chain-bridge --amount <ETH> [--to-chain <chain>] [--estimate on]` deposits ETH from the writing chain to an added layer-2 chain through its official bridge, judged and answered as the network page's "Deposit ETH to …". `--amount` is ETH (at most 18 decimal places) or `all` (the balance less the fee cap); without `--to-chain` it takes the first chain of this home a route leads to. `--estimate on` only prices it, answering `fromChain`, `toChain`, `bridge`, `amount`, `feeCap`, `held` and `expectSecs` (amounts in wei); without it the deposit is signed and sent, answering `id`, `tx`, `fromChain`, `toChain` and `amount`. The deposit is written to the home's record before it is signed, and its transaction hash once signed, before it is broadcast. Refusals (exit code 1, nothing sent): no route from the writing chain `E_BRIDGE_NO_LANE`, the target not in the home `E_BRIDGE_NOT_HOME`, a deposit on the route in flight `E_BRIDGE_IN_FLIGHT`, no contract at the bridge's address `E_BRIDGE_NO_BRIDGE`, the chain not read `E_BRIDGE_UNREAD`, an amount that is no number or finer than one wei `E_BRIDGE_AMOUNT`, zero `E_BRIDGE_ZERO`, a balance short of the amount and the fee cap `E_BRIDGE_SHORT`, a fee for `all` that does not settle `E_BRIDGE_ALL_UNSETTLED`, a record that cannot be written `E_BRIDGE_UNSAVED`; a deposit reverted on the source chain is `E_BRIDGE_REVERTED` and leaves no record.
- `chain-bridge-list [--scan on] [--tx <hash> --chain <chain>]` lists this home's deposits in flight, answering `flows`: each with `id`, `from`, `to`, `amount`, `key`, `state` (`signing`, `sent` waiting to be on chain, `arriving` waiting to arrive, `late` overdue, `unfinished` reached but not credited, `failed`), `tx`, `arriveTx`, `began`, `expectAt` and `unread`; an arrived deposit is no longer listed. `--scan on` reads this key's deposits over the latest 7200 blocks of each source chain and records those the record lacks, `scanned` giving a row a chain: `chain`, `to`, `fromBlock`, `toBlock`, `found`, `added`. `--tx` takes one deposit back by its transaction hash on `--chain`, answering `found` (its `id`); a transaction that is no deposit is `E_BRIDGE_FIND_KIND`, one not yet on chain `E_BRIDGE_FIND_PENDING`, one sent by another key `E_BRIDGE_FIND_OTHER`. A deposit that cannot be read makes the answer `E_UNCHECKED` (exit code 4), its `unread` giving the reason.
- `rest-add --chain --base [--rest-key-file <file>]` adds a REST API row to a chain, its service key read from the file alone (only Etherscan must have one), answering `chain`, `base` and `added` (`false` when the row was there and only its key changed); `rest-remove --chain --base` removes one, answering `chain`, `base`, `left`; `rest-mode --state on|off` turns REST API mode on or off, answering `state`; `log-asks --asks <count>` sets the most asks a node gets, answering `asks`. A chain's RPC nodes are set with `endpoints-set`. `log-index-add --chain --url` adds a log index node to a chain, answering `chain`, `url` and `added` (`false` when it was listed); `log-index-remove --chain --url` removes one, answering `chain`, `left`.

**Consents.** `face-consent --identity <root address> --role <face role>` signs a consent with this role's key, the same action as the window's signing sheet, and prints it: the answer is `consent` (starting `zikaron-consent:`), and nothing is written to the ledger, put on chain or asked for a passcode. When "Putting on chain from the command line" in Settings › Command line and AI control is "Queue only", both roads answer `E_CLI_QUEUE_ONLY`; that switch is set on the desktop alone. The text is what `face-key --sig` takes.

**Published address, copies, repository and rechecking.** Done as the desktop's settings and record-kit page do, the same on both roads:

- `publish-set --url <https address>` saves the published address (empty clears it) and relinks this root's copies' default links, answering `url` and `relinked` (how many rows); not https is `E_REMOTE_NOT_HTTPS`; a relinking that fails answers that fault, the address kept.
- `publish-check [--kit <record kit folder>]` compares what the published address serves with a local record kit (this home's latest without `--kit`) and answers once it has landed: `url`, `total`, `missing`, `differ`; any missing or different is `E_UNCHECKED` (exit 4), the rows kept. No address set is `E_FIELD_MISSING`, no kit `E_PUBLISH_NO_KIT`.
- `kit-copies` lists this root's record kit copies, answering `kits`: `path`, `id`, `created`, `link`, `sealed`. `kit-link --copy <path> --url <https address>` sets one's link (empty restores the default), answering `path` and `link`; `kit-drop --copy <path>` drops one, answering `path`, `id` and `removed`: the files go only when they match what was kept, and one changed or gone drops its index row alone, `removed` `false`; the proofs folder beside it goes with it when it holds anchor proofs alone, and one holding other files is kept and named in `kept` (`kind`, `path`, `why`). `--copy` is the `path` `kit-copies` gives, as given; one not of this root or not there is `E_NOT_IN_LIST`. `clean` drops copies too: it clears in bulk this computer's copies not sealed and unchanged since written, `kit-drop` the one named, sealed or not.
- `repo-add --dir <folder>` registers a git repository, answering `path`; not a repository is `E_NOT_A_REPO`. `repo-check` counts the commits since the last record, answering `path`, `head` and `grew` (`null` when unknown); none registered is `E_FILE_MISSING`.
- `recheck` clears this machine's checked facts and send logs, answering `cleared`; nothing to clear is still a success, `cleared` `false`. The checks are made again by the reads after it.

**Ledger, grants and record kits.** Each does what the window's operation of the same name does. The new verbs answer alike on both roads (`--home` through the desktop, `--data` by the credential); an existing verb's new flags go with `--home`, or, when `--ledger` names a home, by the credential through the desktop's own action, not given with `--key`, `--seq`, `--prev`, `--root`, `--endpoint`, `--proxy` or `--rest-keys`; on a plain ledger folder these flags are misuse. Without the new flags each verb answers and exits as before.

- `history` takes `--file` more than once, `--dir <folder>` or `--repo <git repository>` (one of the three), and the four "for" cells `--for-app`, `--for-identity` (an address, kept in lower case), `--for-ref` and `--for-seat` (printable characters without spaces; one given, the first three are needed). A folder that is a git repository given to `--dir` is misuse, and so is a folder that is not one given to `--repo`. One file is answered with `entryId` as before; several are recorded one entry each and answered with `entries` (`entryId`, `seq`) and `ledger`; a stop midway adds `stopped` (`index`, `file`) and its reason, with an exit that is not 0. Only a file goes into this machine's records index; a registered repository's last commit is kept.
- `grant` takes `--exclusive on|off` (off by default) and `--terms-file <terms document>` (its digest must be `--terms`). The terms record is written before the entry lands; when it cannot be, nothing is written and that reason is the refusal.
- `grants-migrate` re-signs every grant that can move as its successor, keeping its exclusivity and terms document, and answers `count` and `queued`; none to move answers `count` 0.
- `kit-export` takes `--since` and `--until` (`YYYY-MM-DD`, picking the entries put on chain within those dates, the window's picker's own judgment; dates turned around or not in that form are misuse, and no entry on chain within them is `E_NOTHING_IN_RANGE`), `--companion on|off` (on by default: the 0.1.x companion goes along when the entries picked hold old-law ones, and the answer adds `companion`, its path) and `--leave-out <entry id>` (more than once, leaving out those entries' originals; one not among the originals picked is `E_NOT_IN_LIST`, and with `--originals none` it is misuse).
- `kit-verify --kit` also takes an https address, fetched as the window fetches it; an address is not given with `--originals-to`, and the plain-folder road takes none. `--work <work digest>` adds `workFound` and `mismatches` to the answer; a work not found is exit 1, `E_RECORDS`, with those members. `--file <file or folder>` (taken as the new flags above) fingerprints it by the judge of the desktop's "File" row and adds `fileFound`, `fileDigest` (the fingerprint computed), `fileEntryId` when it matches, and `mismatches` (with `file absent` when it does not); a file that cannot be read is refused as a read error; the exit code follows the same judge as `--work`; without it none of these appear.
- `migrate` upgrades a home's ledger law (through the desktop, or by the credential when `--ledger` names a home) step by step by the window's upgrade sheet's own judgment: it audits first, queues the old entries still owed, writes the closing succession and the continuing genesis, and sends when "Putting on chain from the command line" is "Send automatically" or stops when it is "Queue only". It answers `stage` (`nothing`, `anchor`, `close`, `closing`, `continue`, `continuing`, `done`), `queued` and `wait` (`true` when a step on chain is still to come; run it again to carry on). `--estimate on` only prices it, answering `stage`, `txs` and `feeWei`, each send priced on its own chain. A plain ledger folder is continued in one go as before and takes no `--estimate`.
- The held vault: `held-import --file <grant package>` or `--dir <folder>` imports, answering `held`, `grant` and `renewed`; a folder with some files not taken answers `E_UNCHECKED` (exit 4) and lists each in `refused` with `file`, `reason` and `detail`. `held-list` lists, answering `held` (`grant`, `issuer`, `grantee`, `work`, `window`) and `rejected`; while the desktop is listing, it waits for that to land. `held-review` reviews, answering `cards` (`grant`, `issuer`, `verdict`, `failed`, `said`, `chainUnread`) and `now`. `held-upstream --grant [--dir]` sets the upstream ledger folder (no `--dir` clears it) and `held-note --grant [--note] [--issuer-note]` writes this machine's notes, both answering `grant` (the grant number in any case, kept in one form); `review-every --secs` sets the review interval, answering `secs`.
- Other ledgers: `book-read --address [--dir]` finds that address's ledger copy on this machine's shelf (and `--dir`), reads it and audits it against the chain, answering `address`, `from`, `files`, `entries`, `label`, `misses` and `audit`; no copy is `E_NO_COPY`, and a copy behind the succession book is refused by that. `diligence --address [--dir] [--work] [--window-from --window-to] [--snapshot <file>]` runs diligence and audits it in one go, saving the snapshot when `--snapshot` is given and adding `snapshot` (`path`, `bytes`). `address-remember` and `address-forget --address` keep or drop an address, answering `address` and `kept`.
- `face-reseat --entry <entry id>` queues again or rewrites a face entry not seated, answering `entryId`, `from`, `rewritten` (`false` when the entry itself went back into the queue) and `queued`.

| Verb | What it does |
|---|---|
| `keygen` | Generate a key and print its address and private key |
| `init` | Write the ledger's creation entry into an empty ledger |
| `history` | Append anchored records (`--file` records files by the app's convention, more than once; `--dir`, `--repo` record a folder or a git repository) |
| `grant` | Sign a grant and write it to the ledger; the chain is read first through `--endpoint` (one or more, one chain; a home through a credential or the desktop uses its own nodes) for the revocation contract and the succession book, refusing `E_ISSUE_REFUSED` otherwise; the grant carries the revocation member; `--supersedes` names the old grant it stands in for |
| `revoke` | Sign a revocation and write it to the ledger (ruling file digest optional); for a grant carrying the revocation member, the chain is checked the same way, then the key in office sends a notice to the revocation contract and reads it back: `notice` `counted`, or else `E_NOT_NOTICED` (running the same command again resends it, writing no second entry) |
| `migrate` | Continue an old-law ledger under the new law: a plain ledger folder in one go, writing the closing succession and the continuing genesis and printing the order they go on chain; a home step by step as the window's upgrade sheet (`--estimate on` only prices it) |
| `annotate` | Write a note |
| `retract` | Write a deletion entry (the target must be a record in this ledger that is not already deleted) |
| `anchor` | Anchor a hash on chain (through the registry contract); sending directly, `--endpoint` may be given several times, all of one chain, each node answering what it can; with `--ledger` naming a desktop data folder's ledger, send its pending queue with the credential |
| `scan` | Scan for anchors using the chain settings (`--endpoint` takes http and https, and a REST row as `<Base URL>#rest=<chain id>` with `--rest-keys`; with `--ledger` naming a desktop data folder's ledger, the basis and the log index nodes come from its settings, and its nodes too when no `--endpoint` is given; `--log-index <chain id>=<url>` (repeatable) gives log index nodes in place of the settings'; every verb reading the chain through the `--endpoint` nodes it is given takes it, and `mcp` hands it to each call) |
| `audit` | Audit a ledger against scan results and print a report and verdict (`--ledger` takes a ledger folder, a desktop data folder's ledger, a ledger mirror or a record kit) |
| `check-grant` | Run the six checks on a grant (`--grant` takes a grant entry file or a grant file; `--notices` a notice input) |
| `chain-check` | Check a sublicense chain hop by hop (`--hop <grant file>[=<audit input file>]`, repeatable; `--notices` one notice input, shared by every hop) |
| `badge` | Encode or decode a credential (exactly one of `--encode` and `--decode`) |
| `kit-export` | Export a record kit (written only if it passes its self-check; one file by default, `--as folder` for a folder; `--to`, `--to-key` encrypt it to one recipient; from a desktop data folder the chosen records' originals go in, `--originals none` leaves them out) |
| `kit-verify` | Verify a record kit, a single record file or a ledger folder record by record: is each original the one recorded, is it anchored (`--file` checks an original against it); an encrypted one opened first; `--originals-to` takes a kit's originals out |
| `grant-package` | Export a grant's grant package (`--out`; `--originals all` delivers the original, `--to` encrypts it to the grantee, on a plain ledger folder with `--endpoint` to find the grantee's key), or verify one (`--package`; `--book` and `--fragment` give the succession book and the chain reading, an issuer's copy behind the book set aside as the verify page sets it aside) |
| `clean` | List the plain exports this computer left in the open; `--yes yes` removes those unchanged since written |
| `hand-over` | Hand the whole ledger to another place (writes a handoff file; this place stops writing) |
| `take-over` | Take a handoff in (a follow-on only); this place writes again |
| `show` | Show an entry's author, ID, type, previous entry, sequence and content |
| `contract` | Print the command line's own contract (verbs, each verb's flags, exit codes, refusal reasons), made from the same tables in the code |
| `mcp` | Let AI apps call the command line through the Model Context Protocol (MCP) (see "Connecting an AI app" above) |
| `face-table` | Read a face table: of a root `--root` names (from the chains alone), of a ledger's root (`--ledger`), or this seat's own through the desktop (`--home`) (see "An identity's faces" above) |
| `face-home` | Open or move the home chain (`--chain`) |
| `face-account` | Bind a platform account (`--platform`, `--handle`, optionally `--note`) |
| `face-key` | Bind an address (`--address`, `--role`; the consent given with `--sig`, or the one the ledger holds; nothing is signed here) |
| `face-name` | Set or change the display name (`--name`) |
| `face-release` | Release a binding (`--subject`) |
| `face-reroot` | Move the faces to the root `--to`; it can't be undone |
| `face-origin` | Name the root `--from` the faces came from |
| `face-joined` | Read whether the face tables of `--root` and `--to` name each other |
| `auto-anchor` | Turn putting on chain automatically on or off (`--auto on\|off`) |
| `audit-every` | Set how often the ledger is checked (`--secs`) |
| `zone-set` | Pick the time zone times are shown in (`--zone utc\|system`) |
| `proxy-set` | Pick how nodes are reached (`--way system\|none\|<proxy address>`; a password is hidden in the answer) |
| `endpoints-set` | Write the nodes of the chains named (`--endpoint <chain id>=<url>`, repeatable; `<chain id>=` empties) |
| `cli-path` | Read or set whether the command line is in the terminal (`--open on\|off`) |
| `key-new` | Make a recovery-phrase identity in one step, its phrase written to the `--mnemonic-out` file (see "Keys and the vault" above) |
| `key-import` | Import an identity (`--mnemonic-file`, or `--keystore` with `--keystore-passphrase-file` and `--role`) |
| `key-list` | List each role of each identity (`--role` filters) |
| `key-label` | Name an identity (`--id` takes a name, an address or an id; `--label`) |
| `identity-switch` | Switch identity (`--id`) |
| `role-switch` | Switch to a role (`--role author\|grantee`) |
| `key-export` | Export the current identity's key for its current role as a keystore file (`--keystore-passphrase-file`, `--dir`; with a credential only) |
| `key-delete` | Delete a whole identity, keeping its data folders (`--id`; with a credential only) |
| `key-words` | Answers `E_ON_DESKTOP` on both roads: the phrase is shown on the desktop |
| `key-primary` | Answers `E_ON_DESKTOP` on both roads: the primary identity is set on the desktop |
| `vault-backup-peek` | Say what a whole-machine backup holds (`--file`, `--backup-password-file`) |
| `vault-status` | Read the vault: locked or not, wrong tries, and the identities when the credential opens it (with a credential only) |
| `vault-backup` | Make a whole-machine backup (`--backup-password-file`, `--dir`; with a credential only) |
| `vault-reset` | Delete a vault with no identity yet, with its credential (with a credential only) |
| `vault-init` | Build this machine's vault on a machine with no window: set the passcode, import or make the identity, choose the network and write the ledger's creation entry, as the desktop's first run does (see "A machine with no window" above) |
| `vault-reseal` | Answers `E_ON_DESKTOP` on both roads: the vault is resealed to this version's floor on the desktop |
| `network-choose` | Chooses the current identity's network (`--name`; a home with a ledger only the chain it is on) |
| `home-measure` | Measures the home once |
| `home-cap` | Sets the home's size cap (`--bytes`) |
| `take-writer` | Makes this machine the writer of the home |
| `ledger-fetch` | Fetches an imported identity's ledger from a machine backup and checks it against the chain (`--file`, `--backup-password-file`; `--on-conflict aside` sets the local home aside on a conflict) |
| `adopt` | Adopts an existing plain ledger folder in place (`--dir`) |
| `mirror-export` | Exports the home's ledger mirror (`--out`, the folder it goes into) |
| `home-change` | Opens another data folder as the home (`--dir`) |
| `home-move` | Moves the home to `--dir` |
| `queue-entry` | Puts an entry in the queue (`--entry`) |
| `anchor-estimate` | Estimates the gas of the batch that could go now, sending nothing |
| `anchor-resume` | Waits again on the receipt of the batch already sent |
| `anchor-bump` | Resends the batch out at a higher fee (`--tx`, `--cap`) |
| `reconcile` | Checks the ledger once on this machine |
| `tail-check` | Checks each role's home against the chain |
| `self-check` | Runs the desktop's self-check |
| `chain-list` | Lists the chains this home has added |
| `chain-test` | Checks a chain's three contracts and saves nothing (`--preset`, or `--chain` and the other cells) |
| `chain-add` | Adds a chain to watch, saved only when all three pass |
| `chain-remove` | Removes a chain added to watch (`--chain`) |
| `chain-move` | Moves the writing chain to a chain added (`--chain`) |
| `chain-bridge` | Deposits ETH to an added layer-2 chain through its official bridge (`--amount`, `--to-chain`, `--estimate on` only prices it) |
| `chain-bridge-list` | Lists the deposits in flight (`--scan on` takes them back from the chain, `--tx` with `--chain` by hash) |
| `rest-add` | Adds a REST API row to a chain (`--chain`, `--base`, `--rest-key-file`) |
| `rest-remove` | Removes a REST API row from a chain (`--chain`, `--base`) |
| `log-index-add` | Adds a log index node to a chain (`--chain`, `--url`) |
| `log-index-remove` | Removes a log index node from a chain (`--chain`, `--url`) |
| `rest-mode` | Turns REST API mode on or off (`--state on\|off`) |
| `log-asks` | Sets the most requests per node (`--asks`) |
| `face-consent` | Signs a consent with this role's key (`--identity`, `--role`) |
| `publish-set` | Saves the published address (`--url`) |
| `publish-check` | Compares what the published address serves with a local record kit (`--kit`) |
| `kit-copies` | Lists this root's record kit copies |
| `kit-link` | Sets a copy's link (`--copy`, `--url`) |
| `kit-drop` | Drops a copy (`--copy`) |
| `repo-add` | Registers a git repository (`--dir`) |
| `repo-check` | Counts the registered repository's new commits |
| `recheck` | Clears this machine's checked facts and send logs |
| `grants-migrate` | Re-signs every grant that can move as its successor, keeping exclusivity and the terms document |
| `held-import` | Imports grant packages into the held vault (`--file` or `--dir`) |
| `held-list` | Lists the held vault |
| `held-review` | Reviews the held vault |
| `held-upstream` | Sets a held grant's upstream ledger folder (`--grant`, `--dir`) |
| `held-note` | Writes this machine's note on a held grant or its issuer (`--grant`, `--note`, `--issuer-note`) |
| `review-every` | Sets the review interval (`--secs`) |
| `book-read` | Reads another's ledger copy by address and audits it against the chain (`--address`, `--dir`) |
| `address-remember` | Keeps an address in the address book (`--address`) |
| `address-forget` | Drops an address from the address book (`--address`) |
| `diligence` | Runs diligence and audits it, the snapshot saved if asked (`--address`, `--snapshot` and more) |
| `face-reseat` | Queues again or rewrites a face entry not seated (`--entry`) |

**Exit codes**

| Code | Meaning |
|---|---|
| 0 | Affirmative |
| 1 | Negative (the entry was refused, or the verdict is FAIL, BROKEN_CHAIN or NO_LABEL) |
| 2 | Misuse (nothing on standard output) |
| 3 | Partial (PARTIAL, GAPS; an `anchor` through the desktop or with the credential that was only queued: `E_QUEUED`) |
| 4 | No answer (node unreachable, readings disagree, the desktop did not answer, and so on) |

Standard output is one canonical JSON value with no trailing newline (`mcp` aside: one message per line). `--now` injects the moment to judge at; without it, only chain time is used. For output shapes and every flag, see `CLI-SCHEMA.md` in the repository.

---

## 13 · The Android app

The Android app and the desktop app use the same ledger, identity and verification rules, and each reads what the other wrote. Everything in the chapters above is done on the phone too, only laid out differently; this chapter covers what differs.

#### 13.1 Installing and upgrading

- It comes as an APK only, not from an app store. It needs a phone with Android 11 or later on 64-bit ARM (arm64); 32-bit ARM and x86_64 Android devices cannot install it.
- Check it before installing: the SHA-256 from `sha256sum <file>` matches `SHA256SUMS.txt` on the release page, and the certificate SHA-256 that `apksigner verify --print-certs <file>` prints matches the one the release page gives.
- Open the APK from a browser or a file manager; the system asks you to allow installs from that source. Google has tightened installs of apps from developers whose identity it has not verified: on a managed device the first install may need developer mode, a day's wait, and a confirmation by fingerprint or screen lock, once only.
- A new version installs over the old one, with identities, the ledger and the kept originals all there. The app can update itself too: when "Settings › About" finds a newer version, it downloads and checks it, and the system installs it.
- So far the Android app has been walked through on an Android 15 emulator (arm64-v8a) only, not on a real phone; the download and check of an in-app update have not been carried out on Android.
- A preview can go straight to the next stable version but not back to the previous one; to go back, uninstall first.
- A debug build you make from source carries a different signature from the one on the release page; neither installs over the other, so uninstall before changing between them.
- **Uninstalling deletes everything the app holds.** Before you uninstall, export a whole-machine backup and save out the kept originals.

#### 13.2 What differs from the desktop

Not on the phone:

- the command line and AI control;
- keyboard shortcuts and the menu bar;
- drag and drop;
- more than one window;
- linking a Git repository;
- changing or moving the data folder;
- a REST API key given by an environment variable;
- layouts for landscape and tablets.

Only on the phone: recording by camera, verifying by scanning, showing QR codes, fingerprint unlock, background watch with system notifications, renewing a grant from where the last one ends, taking files in from photos and from other apps, and finding a cross-chain deposit again under "Settings › Network".

A row of tabs runs along the bottom. A recorder has five: Home, Record, Grant, Verify and Settings; a user has four: Home, My grants, Verify and Settings. Alerts open from the bell at the top right of Home. Pull a list down to read the chain again. To switch identity or role, press the identity at the top of Settings.

#### 13.3 Using a phone and a computer together

- Best is an identity of its own on each, with the other one's address linked: press the identity at the top of Settings, open "Persona" and then "Identity links", so that others can see both are the same person.
- **One identity may write on one device only.** Writing on both sides leaves two entries at the same position, and one is stopped when it is sent.
- To move a ledger to another device: on the phone, "Hand over to another device" in "Settings › Local data" gives you a handoff file, and "Take a handoff file" takes one in. Only the phone has these two; on the computer, use `hand-over` and `take-over` on the command line (see "Handing a ledger over" in chapter 12). Once it is handed over, this device writes nothing until you take it back. It works both ways between phone and computer.
- A whole-machine backup moves it too: a backup from the phone restores on a computer, and one from a computer restores on the phone. After a restore the ledger is first checked against the chain, and writing opens once it matches.

#### 13.4 Recording by camera

1. On Home, press "Photo record", and take one photo or several; or choose from photos, files or a folder, or share files to Zikaron from another app.
2. Check the name and the number of photos, and press "Add to ledger". The app keeps one encrypted copy of each original.
3. Press "Put all on chain", check the fee, and press "Confirm and send".
4. Once it is confirmed, open the record and press "Show QR code"; anyone who scans it can check the record.

Once on chain it can prove this file existed before the first-anchor block time; it does not prove when, where or by whom the photo was taken, or what it shows.

The kept originals stay in the app's private storage. A whole-machine backup does not hold them, and uninstalling the app or clearing its data deletes them. If an original is lost or changed, its record can no longer be matched to any file. So save another copy: press "Save original" in a record, or "Export originals" under "Settings › Local data". While "Keep a copy of each photo in the album" is on, every photo you take is also saved there.

For a photo chosen from the album, the copy the system hands to the app may have its location removed, so its bytes, and its fingerprint, differ from a copy taken off the phone by cable. To compare, use the copy saved out of the app.

#### 13.5 Scanning and QR codes

Press scan on Home or Verify and point the camera at a code, choose a picture that shows one, or paste copied text. What happens next:

- A record code: the record is checked against the chain, with when it was anchored and whether its signature is valid; choose the original to compare it.
- A grant code: the grant is checked under Verify; a user can add it to My grants.
- The web address of a record kit or a grant: the address is shown first, and nothing is fetched until you confirm.
- An address, or the marker of a Zikaron identity: that person's ledger is read; scanned from an address field, it fills the field.

Codes are shown from: "Show QR code" on a record, "Grant code QR" on a grant, "Link code" on a record kit, and "Address QR code" on the identity key page. A record code holds the ledger's name and the recorder's address, not the original.

If a code is too dense to scan, ask for the grant package or the record kit as a file instead.

#### 13.6 Lock and fingerprint

- The passcode is still eight letters or digits, and is confirmed as the eighth is typed.
- Leaving the app does not lock it at once; it is locked when you return after the idle time. To lock it now, press "Lock" at the end of Settings.
- Turn on fingerprint unlock under "Settings › Security"; it only types the passcode for you. It turns off by itself when a new fingerprint is added on the phone, when every fingerprint is removed, or when the phone's screen lock is turned off or reset, and when you change the passcode, restore a backup or reset in the app; you then turn it on again. Removing one fingerprint of several leaves it on.
- These always ask for the passcode itself: showing the recovery words, exporting a key file, exporting a whole-machine backup, deleting an identity, changing the primary identity, changing the passcode, restoring a backup, linking an address whose key is on this device, and signing an address into another Zikaron identity.

#### 13.7 Notifications and background watch

"Settings › Notifications › Background watch" is off to begin with, and while it is off the app sends no system notifications. Once on, the app reads the chain about every 15 minutes even when it is locked or closed, and sends a notification when a grant is revoked or about to expire, a transaction you sent has a result, a key change is waiting for you, a cross-chain deposit has arrived, or no node has answered for a while. Under "What to notify" you can choose to hear only about what needs you.

- While it is on, the phone keeps a list of the public data to look at: grant ids and expiry times, transaction hashes, contract addresses and node addresses. The list is encrypted and holds no key and no passcode.
- When you turn it off, the list and its key are deleted and the schedule is removed.
- While the phone is saving power, the system puts such reads off.

#### 13.8 Permissions

| Permission | When it is used | Without it |
|---|---|---|
| Network | Reading and writing the chain, fetching published kits | Granted on install, not asked |
| Camera | Asked the first time you take a photo or scan | You can still choose photos and pictures of codes |
| Notifications | Asked the first time you turn on background watch | Background watch does not turn on; alerts inside the app go on |
| Run at startup | Resumes background watch after the phone restarts | Granted on install, not asked |
| Install apps | Asked by the system the first time you update inside the app | Download the APK from the release page and install it |
| Fingerprint | When you turn on fingerprint unlock | Unlock with the passcode |

The app asks for no storage permission and no location. Files and photos go through the system's own picker, handed over by you one at a time.

#### 13.9 Data and backup

- All data is in the app's private storage, encrypted by the passcode, and is not in the system's cloud backup. The system's phone-to-phone transfer does not carry it either.
- A whole-machine backup is first made and read back inside the app, and then you choose where to save it; it counts as a backup once saved. One sent with "Share" is not counted.
- Restoring a backup from the lock screen replaces the data on this phone; originals kept in the app before that can no longer be opened.

## Appendix A · Built-in networks

Each network comes with four public nodes from different providers, so their answers can be cross-checked.

| | Ethereum mainnet (the wizard's first row, writing) | OP Mainnet (the wizard's first row, watched; "Add network"'s preset) | Base (the wizard's first row, watched; "Add network"'s preset) | Sepolia testnet (test mode) | OP Sepolia testnet (test mode) | Base Sepolia testnet (test mode) |
|---|---|---|---|---|---|---|
| Chain ID | 1 | 10 | 8453 | 11155111 | 11155420 | 84532 |
| Registry contract | `0x36Ea8A857a5FE813429d4D9947000C644A88809A` | same | same | `0xC29410B882c4C3b77e33659d2f06ac563e7B08a3` | `0x36Ea8A857a5FE813429d4D9947000C644A88809A` | same |
| Start block | 26087229 | 157735914 | 52140621 | 11715660 | 52436763 | 74004532 |
| Nodes | `https://rpc.mevblocker.io`<br>`https://ethereum-rpc.publicnode.com`<br>`https://1rpc.io/eth`<br>`https://mainnet.gateway.tenderly.co` | `https://mainnet.optimism.io`<br>`https://optimism-rpc.publicnode.com`<br>`https://1rpc.io/op`<br>`https://optimism.gateway.tenderly.co` | `https://mainnet.base.org`<br>`https://base-rpc.publicnode.com`<br>`https://1rpc.io/base`<br>`https://base.gateway.tenderly.co` | `https://rpc.sepolia.ethpandaops.io`<br>`https://ethereum-sepolia-rpc.publicnode.com`<br>`https://sepolia.drpc.org`<br>`https://sepolia.gateway.tenderly.co` | `https://sepolia.optimism.io`<br>`https://optimism-sepolia-rpc.publicnode.com`<br>`https://optimism-sepolia.drpc.org`<br>`https://optimism-sepolia.gateway.tenderly.co` | `https://sepolia.base.org`<br>`https://base-sepolia-rpc.publicnode.com`<br>`https://84532.rpc.thirdweb.com`<br>`https://base-sepolia.gateway.tenderly.co` |
| Log index node | `https://logs.galeed.xyz/mainnet` | `https://logs.galeed.xyz/optimism` | `https://logs.galeed.xyz/base` | `https://logs.galeed.xyz/sepolia` | `https://logs.galeed.xyz/op-sepolia` | `https://logs.galeed.xyz/base-sepolia` |

On OP Mainnet, Base, OP Sepolia and Base Sepolia the three required contracts are the same builds as mainnet's, at the same addresses; adding one still checks each. Arbitrum One is not preset: fill it in as "Custom"; a data folder that chose it before reads and writes as it did.

Logs come from the log index node and are used as given; the preset nodes answer the chain's facts, so they need not hold the complete logs. Only when the log index cannot be read are logs read from the preset nodes: a query range too wide for a node is refused by it in words; the app reads from the nodes that answer the whole range, and asks in pieces only when none did, as "How the chain is read" above says; a node that cannot answer is one witness fewer.

Each of these six networks comes with a log index node, asked first for the whole range of logs (see 11.4, "Log index nodes"). A data folder made before is given it when it opens, if the chain's nodes hold a public node; once removed in "Settings › Network", it is not given again. A chain whose nodes are all on this machine or a private network is not given it, and one already given is not used. Arbitrum One has no log index node.

Public nodes change, and the preset ones are replaced with new versions. In a data folder made before, a chain whose nodes are still exactly the ones it came with takes the whole set above when the folder opens; one whose nodes were changed does not, nor one with a registry contract of your own. What you then change or remove in "Settings › Network" stays as you leave it.

To use the testnet: turn on "Test mode" in the wizard or when making or importing an identity; a data folder made so is in test mode: its network page has the Sepolia group (the writing chain), the OP Sepolia group and the Base Sepolia group; it moves to no other chain and removes neither OP Sepolia nor Base Sepolia, and adds a chain of its own to watch by "Custom", which it can remove; a data folder in test mode from before missing OP Sepolia or Base Sepolia is given the one missing when it opens, once its three contracts pass. A data folder that enters Sepolia as a custom chain, or watches it, is used as any other and adds and moves chains; so is one already writing on Sepolia from before.

## Appendix B · Files on this machine and encryption

On an Android phone all data is in the app's private storage and is deleted when the app is uninstalled; the places below do not apply.

**The machine folder** holds the key store, the identity registry, the machine settings, the record kit index and so on. The machine settings are in two files: `machine.json` holds only what the passcode gate needs, the language and the appearance; the rest (auto-lock, proxy, network, REST API keys, the command line's two switches, the data folders used, the whole-machine backup record) is in the encrypted `machine-<…>.sealed`, read once unlocked.

- Its location is given by the pointer file `~/.zikaron-desk` (one line holding a path), which the app writes each time it starts. Without a pointer it is `~/.zikaron-desk.d/`. A machine folder inside the folder the pointer sits in is written as its path relative to that folder, so a whole user folder copied elsewhere (a synced folder, another disk) reads and writes its own machine folder and leaves the original alone; one outside it (a place you chose) is written as its absolute path and read there. A pointer an earlier version wrote as an absolute path is still read, and rewritten as a relative one at the first start. When the machine folder was copied here from elsewhere, the window says once per place it came from: "Data moved here from …; it is read and written here now". On Windows both sit in `%LOCALAPPDATA%\ZIKARON\`: `%LOCALAPPDATA%\ZIKARON\.zikaron-desk` and `%LOCALAPPDATA%\ZIKARON\.zikaron-desk.d\`.
- With the environment variable `ZIKARON_DATA` set to a full folder path, the pointer file and the default machine folder are in that folder, made if it is not there, and the places above are neither read nor written. Give the window and the command line the same value; unset or empty, nothing changes. A value that is not a full path keeps the window from opening, and the command line answers `E_ARGS`. On the window's side: opened from the Finder, the Dock, a login item or `open` (no one reads its stderr), macOS and Windows show an alert saying why and what to do, and it quits once confirmed; started from a terminal, or with stderr going to a pipe or a file, there is no alert, only the line `E_ARGS ZIKARON_DATA is not a full path: <given>` on stderr. On Linux there is only the line. Arguments given to the window program, and a window that cannot open, are said the same way.

**The data folders**, one for each role of each identity, hold the ledger, settings, pending queue, received grants and so on, in the subfolders `ledger`, `kits`, `grants-held` and `settings`. By default they sit in the machine folder: one folder per identity, its name computed with this machine's key, holding `author` (Recorder) and `grantee` (User).

**Local encryption.** Ledger entries, settings, the pending queue, the identity registry, the record index, hand-filled record kit links, the record of checked facts and of log reads already settled (`checked/facts.json`, and one `checked/logs-*.json` per read, in the machine folder), the index of what the last whole-machine backup holds, and received grants (with their last verification results and kept grant files) and terms files are all encrypted with a local data key derived from the master key (XChaCha20-Poly1305). While the app is locked none of it can be read, and someone who copies this machine's files cannot read it without the passcode. File names, and the part of each file's header that says which file it is, are computed with this machine's key, so someone holding the disk cannot tell from entry or grant numbers which entries or grants this machine keeps.

Files are written and read only in the current encrypted format. A file in any other form (a plain file, or one 0.1.2 or an earlier version wrote in an older form) is not read, and nothing converts it (see "Upgrading from an earlier version" in section 2). A file that cannot be opened (written by a newer version, or damaged, or in an older form) is never overwritten: it is named with the reason and left as it is. Files written by this version cannot be read by 0.1.2 or earlier versions.

**Files that are not encrypted this way**

- Files read before unlocking: the key store itself (encrypted separately), `machine.json` (the language and the appearance only), and the data folder pointer.
- The command line's credential `cli-credential-<…>.json` (only while "With a credential" is on): readable and writable by you only; it holds no key, only its validity and the list of program keys, each row the master key sealed under one program key, a note and when it was added; a program given one of those keys can read and write the sealed data as the command line does and send a data folder's pending queue. That is why deleting a key removes its row, and turning the switch off removes the whole file.
- The adoption list `adopted-salt` and `adopted-list`: a random salt and, per adopted ledger, one line holding the SHA-256 of the salt followed by its root entry id; no ledger name, path or entry id. The handoff list `handed-pens` uses the same salt, one line per ledger handed over or taken, and holds none of these either.
- Exports meant for others: record kits, the record kit index, kit verification results (`kits/verified/` in the machine folder), grant files, credentials, ledger mirrors, key files and whole-machine backups. A whole-machine backup is encrypted with its backup password.
- The older read-only network list (`read-networks.json` in the machine folder): this version reads it only when a data folder first opens and never writes it; it holds no account fact.
- `cli-sent/` in the machine folder: the command line's record of the anchor transactions it signed, encrypted under a key derived from the sending key; only who holds that key can read it. The `logs-*` files beside it are the logs sending directly has read; "Check everything again" clears them too.
- `kits/exports.json` in the machine folder: the list of plain exports ("Clear plain exports" removes by it), encrypted.
- `updates/` in the machine folder: a downloaded update package, its checksums and record kit, and a small file `update.json` (when releases were last checked, the downloaded version, package name and digest, whether it was verified and in which block it is anchored).
- Files other people send you.

**Whole-machine backups** derive their key from the backup password with scrypt (standard parameters N=262144, r=8, p=1) and are encrypted with XChaCha20-Poly1305.

## Appendix C · How deletion entries are read

"Delete record" writes an entry of type `retraction`, signed and put on chain like any other:

| Field | Value |
|---|---|
| `entryType` | `retraction` |
| Body `subject` | Required: the entry ID of a record in this ledger, `0x` followed by 64 lowercase hexadecimal digits |
| Body `note_md` | Optional: a note |

This is Zikaron's reading convention and is not part of the `zikaron/1` protocol text. The command line's `zikaron retract` writes the same entry by the same rules. Other tools list such an entry as an unknown type (`UNKNOWN_TYPE`), and the ledger's verdict does not change because of it.

How this app reads it:

1. A well-formed entry whose `subject` points at a record in this ledger that is not yet deleted: the record reads as deleted. It is struck through everywhere, no new grant can be signed for it, and its detail page no longer offers the grant and export buttons.
2. If the deleted record was never made public, the deletion stays local; if it was already sent or on chain, the deletion entry goes on chain as usual (see "Record on chain").
3. After a record on chain is deleted, the chain record stays as it is.
4. Grants already issued are not affected.
5. A second deletion of the same record reads as "Invalid deletion: target was already deleted".
6. A `subject` that is not a record reads as "Invalid deletion: target is not a record".
7. A `subject` not found in this ledger reads as "Invalid deletion: target entry is not in this ledger".
8. A missing or malformed `subject`, or extra fields, reads as "Invalid deletion: its content does not fit the convention".
9. An invalid deletion affects no record and never stops the ledger from being read.

Other people's ledgers in "Look up a ledger" are read by the same rules.
