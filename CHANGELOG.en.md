# Changelog

[中文](CHANGELOG.md) | English

## 0.2.6.1

A preview release on top of 0.2.6: **it has no on-chain record; only its checksum is checked after download**. It is marked as a pre-release on the release page; 0.2.6's update check does not offer it unless "Receive preview releases" is on under "Settings › About".

This version is the first to come with a web client: make an identity, record files, link accounts and addresses, and verify in a browser, with nothing to install. The desktop app can deposit ETH from Ethereum mainnet to Base.

### Known issues

- **Do not write with one identity in two places.** Writing in the web client and in the desktop app leaves two entries at the same position, and one is stopped when it is sent. If you already use the desktop app, keep using it; there is no need to import into the web client.
- The web client's "About" page gives its version as 0.2.6.

### Upgrading from 0.2.6

- **Install over it; existing data is used as it is**, with no step by hand. The formats of ledgers, record kits and whole-machine backups have not changed.
- 0.2.6 still reads data this version has written; do not have both versions open on one data folder at once. If you go back to 0.2.6 while ETH is on its way to Base, that version does not know the route and does not show the arrival; the ETH arrives all the same.
- If you write scripts: without `--to-chain`, `chain-bridge` takes the first chain in the data folder that has a route, and the order is now OP Mainnet, Base, Arbitrum One. A data folder that has Base and Arbitrum One but not OP Mainnet used to deposit to Arbitrum One and now deposits to Base; give `--to-chain`.

### The web client

- **Your key stays in the browser**, encrypted with your passcode, and never passes through the site's servers. Signing, verifying and comparing what the nodes answer are done in the browser too.
- **Making an identity**: set a passcode, write down 12 words, create the ledger. You can also import with the 12 words or an encrypted backup; after an import the ledger is checked against the chain, and writing opens once it matches. One browser holds one identity.
- **The encrypted backup has the format of the desktop app's whole-machine backup, and each can import the other's.** You download one before anything goes on chain. Clearing the browser's data deletes the identity, and the backup brings it back; the 12 words alone bring back the identity but not the ledger.
- **Face or fingerprint unlock** can be turned on where the browser and the device support it, so that you need not type the passcode each time. The passcode still works; this setting is not part of a backup.
- **Linking accounts and addresses on chain**: you check each item before it is sent. The identity's own address pays. Each transaction and the most it can cost are shown before sending; when the price rises above that, sending stops for a new estimate. After sending, the fee is not raised automatically: if the price on chain goes above the limit, the transaction waits until it comes back down. A submitted transaction still goes on chain if you close the page, and the wait for its receipt resumes when you return.
- **Recording**: choose a file, and its fingerprint is recorded and put on chain; then export a record kit. The web client does not keep the original, so keep it yourself.
- **Independent verification** of record kits and grants needs no identity.
- A file may have up to 512 MB, and an original that goes into a record kit up to 256 MB. The web client does not open encrypted record kits; use the desktop app for those.
- Issuing and revoking grants, changing keys, writing notes and the like are still done in the desktop app.

### Putting the web client on your own site

- The web client is a package of static files. Unpack it on an https host name of its own; no server program is needed.
- **A site is configured by one data file, `site.json`.** Replace it and the logo pictures it names with your own, and leave the other files as they are. It holds the site's name and home page, the addresses a visitor may be sent back to, the languages, the colours, and the chain and nodes to use. The one in the package is a sample whose addresses do not work: until you replace it, the chain cannot be read.
- The chain is Ethereum mainnet or Sepolia. Give three or more nodes run by different people, and make sure they allow web pages of other origins to read them.
- If your site sends a `Content-Security-Policy`, allow `'wasm-unsafe-eval'` and every node in `site.json`. Send `frame-ancestors 'none'` as well: the page does not work inside another page.
- **`MANIFEST.txt` lists the SHA-256 of every file in the package**, `site.json` alone excepted. "About" shows the digest of that list, to compare with the `MANIFEST.txt` of the package on the release page. A preview is not put on chain, so the last step of "How to check this version" on that page does not find the digest.
- The source files of the screens are all in the web client's package, neither bundled nor minified; this version's source archive does not contain `webui/`.

### Depositing ETH to Base

- **Under "Settings › Network", the Ethereum mainnet group now has "Deposit ETH to Base"**, through Base's official bridge, usually within 30 minutes; in test mode it goes from Sepolia to Base Sepolia. On the command line, use `chain-bridge --to-chain 8453`.

### Interface and manual

- When "Next" is refused in "Add network", or on the first-start page where you enter your own network, the page scrolls to the field at fault or to the message that gives the reason.
- A log index node that is not in use says why: this chain has no nodes set up, or its nodes are all on this machine or a private network.
- The manual says that, for handing a ledger over to another device, the desktop side uses `hand-over` and `take-over` on the command line.

### Not verified yet

- **The web client has been walked through only in Chrome without a window and in an Android emulator.** It has not been tried on a real phone, in an ordinary browser window, or with a real face or fingerprint, nor in Safari or Firefox.
- No ETH has actually been deposited to Base on mainnet.
- Upgrading to this version has not been tried out separately.

## 0.2.6

This version is the first to come with an Android app. The desktop app sends, reads and reports better: a new transaction no longer skips an empty nonce, the rest of a batch goes out when one entry in it is already on chain, ledgers are read much faster, and a reading that is not complete says so.

Relative to 0.2.5.

### The Android app

- **The desktop app's ledger features, plus recording by camera and verifying by scanning.** Take one photo or several, choose from photos or files, or share from another app to record; scan the records, grants and identities others show, and show QR codes of your own.
- Issuing, renewing and revoking grants, verifying record kits and grant packages, linking accounts and addresses, changing keys and roots, moving chain and cross-chain deposits, and handing a ledger over to another device are all done on the phone; it can watch the chain and notify you while the app is closed (off to begin with).
- **Installing**: as an APK only, not from an app store. It needs a phone with Android 11 or later on 64-bit ARM. Check the SHA-256 and the signing certificate first, then open the APK and allow installs from that source when the system asks; the steps are under "Install" in the README and in chapter 13 of the manual.
- Ledgers, record kits, grant packages and full backups are the same as the desktop app's. **One identity may write on one device only**: writing on both sides leaves two entries at the same position, and one is stopped when it is sent.
- Not in the Android app: the command line and AI control, keyboard shortcuts, drag and drop, more than one window, linking a Git repository, changing the data folder, and a landscape layout.
- The originals the app keeps are encrypted copies and are not in a full backup; uninstalling the app deletes them, so save another copy.

### Upgrading from 0.2.5

- **Install over it; existing data is used as it is**, with no step by hand. The formats of ledgers and record kits have not changed.
- **Preset chains now come with four public nodes.** In a data folder made before, a chain whose nodes are still exactly those some version shipped with takes the new ones as a set when it opens; nodes you added, removed or changed are left alone, and what you change or remove afterwards is not put back. The providers added are PublicNode, 1RPC, dRPC and thirdweb, so questions about these chains go to them too; which nodes are in use is under Settings › Network.
- 0.2.5 still reads data this version has written; do not have both open on one data folder at once.
- An Android trial package carries a different signature from the released one: export a full backup and the kept originals, uninstall it, then install this version.
- If you write scripts, note that these answers have changed:
  - Sending again a transaction that stands behind an empty nonce answers `E_NONCE_GAP` (exit 1), `detail` giving the missing nonce and its own; nothing is sent.
  - `anchor --ledger`, and `anchor` through the desktop: when a batch holds entries already on chain, the others are sent all the same. The answer has two more keys, `held` (entries that left the queue this time because they were on chain) and `owed` (entries still to send); with all of them on chain, or only some nodes knowing them, it is `E_ON_CHAIN` as before.
  - A gas estimate past 200,000 is sent and no longer answers `E_GAS_REFUSED`.
  - `leftOut` of `kit-export` also lists the records whose original is not in the package, by their work digests.

### Sending

- **A new transaction no longer takes a nonce past an empty one.** Before, a transaction only one node knew of and later dropped kept every later one off the chain. Resending a transaction that stands behind an empty nonce is no longer sent in vain either: the app says which nonce is missing and how to fill it.
- **When one entry of a batch is already on chain, put there by another machine, the others are sent all the same** instead of the whole batch being refused. When only some nodes know that entry, nothing in the batch is sent, as before.
- Anchoring many entries at once, or on a chain that counts gas higher, is no longer refused because the estimate passes 200,000: the gas limit of every transaction is one and a half times its estimate, with no other ceiling.
- A transaction the nodes dropped can be sent again once at least two nodes have answered and none of them holds it; before, one node that never answered kept it from being sent again. With a single node set, its answer decides.
- **On Base and OP Mainnet, moving the whole of an old key's balance to the new key no longer hangs for good when the L1 data fee rises**: trying again works the amount out anew at the fee of the moment and replaces the hanging transaction at a higher price. Some room is also left beforehand. If a node still finds the price too low, the app names the earlier transaction that is in the way.

### Reading the chain

- **Ledgers are read and checked much faster on a chain with a log index node**: the logs it gives are used as given, no longer checked one by one against the nodes. A contract with many logs used to take minutes and run into the public nodes' rate limits. In return, a log the index leaves out goes unnoticed; to have the nodes read the logs themselves, remove the log index node under Settings › Network.
- **When a node does not answer and the chain is not read in full, the app says so**: Alerts and the Ledger page turn yellow and name the nodes, and a chain move held for this names them too instead of asking you to wait for the check.
- A public node that once answers that it lacks a method is no longer left out for a day: it is asked again after a few seconds and used as before once it answers.
- A node that is over its limit or cannot be reached no longer slows pages and commands down: once it fails to answer during an operation it is left alone until the next one.

### Record packages and identities

- After a record package is exported, the chosen records whose original is not in it are named one by one.
- After a ledger's key is changed to another identity on the same machine, deleting either identity no longer deletes the key they share.
- An identity with a role whose key does not come from its recovery words can be deleted only once that key's file is exported.

### Command line and AI apps

- Through an AI app, each tool's parameters say what they are and the kind of value they take, and everything a call needs is listed at once, so the AI no longer finds out by trial.
- `kit-export --file` through the desktop is refused with words that say where to add other files.
- The command-line reference `CLI-SCHEMA.md` now lists `E_NO_ENDPOINT` (no node set for the chain, exit 4) and names the two refusals of recovery words, `E_PHRASE_WORDS` and `E_PHRASE_INVALID`.

### Interface

- Waiting lines, status icons, status labels and keys show work in progress as a small moving bar, and an icon turns smoothly into a check when the work is done.
- In the light look the small words of the sidebar are one step darker, so they are easier to read over a dark desktop; so are the steps ahead in the first-run panel.
- The "Appearance" group in Settings is now called "Display"; the row in it that picks light or dark is still called "Appearance".
- "Waiting to go on chain" is no longer cut short in the Recent list and on the Records page when they are narrow.
- With the window at its narrowest and the app in English, the status card on the Ledger page keeps its title; what is cut short is the status beside it, shown whole on hover.
- Words with line breaks are shown whole and no longer lie over the rows below them.

### Fixes

- Locking the app while something is still being written and then entering the right passcode no longer locks it again; locking it while a passcode change is under way now leaves it locked.
- The time of the last reconciliation moves only once the chain has been read; before, working it out again on this machine moved it too.

### Not yet verified

- **The Android app has been walked through on an Android 15 emulator (arm64-v8a) only, not on a real phone.** How the camera, the fingerprint, the background watch and installing behave on real phones has not been checked.
- The download and check of an in-app update have not been carried out on Android. If an update does not go through, download the new APK from the release page and install it over this one; the data stays.

## 0.2.5

This version comes with three main networks, Ethereum Mainnet, OP Mainnet and Base; after a restore, or after writing moves to another machine, the ledger is first checked against the chain, and writing opens once it matches; a transaction that was sent and never reached a block is sent again as it was; reading goes on when a node or a log service limits or fails; an idle window saves power; and preview releases can be received if you choose.

This version includes every change up to preview 0.2.4.2 and the fixes made after it.

### Known issue

- After changing computers or moving the data folder, **do not write with the old copy again**: writing on both sides leaves two entries at the same position, and one is stopped when it is sent.

### Upgrading from 0.2.4

- **Install over it; existing data is used as it is**, with no step by hand; the same from 0.2.4.1 and 0.2.4.2. The formats of ledgers and record kits have not changed.
- **Ethereum Mainnet, OP Mainnet, Sepolia and OP Sepolia gain one public node**, run by dRPC. Where a chain's nodes are still exactly the ones it came with, it is added at the end of the list when the data folder opens; nodes you changed are left alone. Questions for these four chains therefore go to dRPC as well. To do without it, remove it under "Settings › Network"; it is not added again.
- **More chains get a log index node**: every chain the app has one for (Ethereum Mainnet, OP Mainnet, Base, Sepolia, OP Sepolia, Base Sepolia) with at least one public node gets it, including a chain read only through public nodes of your own, and one that read "Not in use" is used from then on. One removed is not added back. Chains whose nodes are all on this machine or a private network, and chains with a registry of your own, get none; where the nodes are all on this machine or a private network, that same address added by hand is not used either.
- A test-mode data folder, when it opens, gets Base Sepolia as a watched chain once its contracts pass the check. A mainnet data folder does not get Base by itself; add it with "Add network" under "Settings › Network".
- 0.2.4 still reads data this version has written, with the ledger, the keys and the settings all there; do not have both versions open on one data folder at once. Back on 0.2.4, that version does as it did: a chain whose nodes are all your own does not use its log index node, and a transaction that never reached a block is signed anew.
- If you have used a preview release, "Receive preview releases" is still on after upgrading; turn it off under "Settings › About" to stop receiving them.
- For scripts, these answers have changed:
  - A file or package that cannot be written is refused by its cause instead of `E_LEDGER`: `E_IO` (it could not be written), `E_OCCUPIED` (something is already there; nothing overwritten), `E_BAD_PATH` (a file name that cannot be used inside the package), `E_DUPLICATE_PATH` (two files inside the package with one name). The exit code is still 1.
  - An item that is not in the list is refused as `E_NOT_IN_LIST` (exit 1), before `E_SETTINGS_SHAPE` or `E_SUBJECT_MISSING`: `log-index-remove`, `rest-remove`, `kit-drop` and `kit-export --leave-out`.
  - `kit-verify` given a `--work` or `--file` with no matching record in the package answers `E_RECORDS`, exit 1; on a package that holds no record of a work it answers `E_RECORDS`, exit 3, instead of success.
  - After a whole-machine backup is restored, after `take-writer` takes over data another machine wrote, and after `adopt` takes in new entries, writing an entry answers `E_READ_ONLY` and sending answers `E_SEND_REFUSED`, both with `token` `LEDGER_NOT_FETCHED`. Run `tail-check` first, and write once it matches the chain.
  - `anchor --ledger`, when the ledger holds entries the queue does not know and the chain's records do not read, answers `E_SEND_REFUSED`, exit 4, with that read's reason as `token`; before, it answered that the queue was empty, exit 1.
  - The same `anchor` run again answers, while the earlier transaction can still go out, the hash of that transaction as `tx`, no longer a new one.
  - A command through the desktop that is cut off by a lock or a quit, and may already have been sent or done, answers `E_OUTCOME_LOST`, exit 4, with the verb as `detail`; before, it answered `E_DESKTOP` with `detail` `CLOSED`.
  - `clean` lists the on-chain proofs folder beside each record package as a `proofs` row; `clean` and `kit-drop` refuse at once, deleting nothing, when a local file they have to change does not read.
  - `migrate` on a ledger of the old law reads the chain first: with "Queue only" and no node to read, it answers `E_NO_ENDPOINT`, exit 4, and the queue stays as it is; before, it queued the old entries without reading the chain.
  - `log-index-add`, given the address the app comes with in another spelling, answers and keeps the app's own spelling as `url`, and answers `added` `false` when it is already there.

### Preset networks

- **The three main networks are laid together**: choosing the first row, "Ethereum mainnet/OP Mainnet/Base", when a data folder is made writes to Ethereum Mainnet and watches OP Mainnet and Base. Test mode writes to Sepolia and watches OP Sepolia and Base Sepolia.
- The app now comes with Base (8453) and Base Sepolia (84532); "Add network" and the command line's `chain-add --preset` have Base.
- A test-mode data folder can watch chains of your own and remove them; the networks the app comes with are still refused there.
- A data folder that has a ledger but no writing chain yet, such as an imported identity's, can choose a network directly, and a watched chain can become the writing chain before the ledger has been checked against the chain.
- Choosing another network takes away only the chains laid with the former one and left as they were; chains you added stay.

### Checked first, then written

- **After a restore from a whole-machine backup, the ledger is first checked against the chain**, since the backup may be older. With a network set the app checks by itself, and writing opens once it matches; when the chain holds newer entries, fetch the newer ledger first.
- **After "Write from this machine" takes over data another machine wrote, the same check comes first**, and also after "Adopt in place" takes in a ledger.
- Offline, writing stays closed after these three until the check has been made. Nothing changes otherwise.
- When the first line of "Local data" says it is paused and a network is set, "Reconcile now" beside it checks against the chain, and writing opens if it matches; otherwise it still checks the ledger on this machine only, and its result says "Checked on this machine".

### Sending

- **A transaction that never reached a block is sent again as it was**: when no node holds it any more, running again first sends the same transaction, signing nothing new; one sent on a chain other than the writing chain too. Only when its fee cap is below the current price, or its gas is too low, is it signed anew at the same nonce, with both fee rates at least a tenth higher; at most one transaction at a nonce reaches a block. When the current price does not read, nothing new is signed.
- "Send again at the price now" is also at least a tenth above the last one, so nodes do not refuse it for too small a raise.
- **Moving the balance off an old key after a key change**: a first try that never landed can be signed again, and money received in between goes with it.
- When the balance looks short before sending, the node is first given time to catch up with the latest block, so funds that have just arrived are no longer missed.

### Reading the chain

- **Log index nodes, in sight and clearable**: "Add network" and the custom page of the first run have a cell "Log index nodes". It is filled in when the chain ID and registry typed are a chain the app comes with, and left empty when the nodes are all on this machine or a private network. One you clear is not filled in again. On the command line, `chain-add` answers `logIndexes`, naming the one in use.
- Each log a log index node gives counts only once a node's receipt for that transaction holds it; a node whose receipt does not reads the range itself. What has been checked is not checked again.
- Logs of the preset contracts are read from their deployment block, even when the start block given is earlier.
- **A node that no longer keeps an old receipt counts as that node not having it**: the nodes are no longer said to disagree, and the whole reading is not slowed down.
- A node that takes only a few questions at a time is asked in smaller batches, and a node that does not have the block asked for yet is waited for.
- A node's answers count only once it has named its chain, and only if the chain is the right one.
- A REST service that needs no key can be added without one; only Etherscan must have it.

### Grants and record kits

- **Grants show what replaces what**: the list and the details say "Replaces #N" or "Replaced by #N", and a press opens the other one; before revoking, the sheet says the other one is revoked with it.
- A grant signed in the window can have a custom length past 999 days, up to the same limit as the command line.
- For a grant taken in by its code that the issuer's ledger copy does not hold yet, the time on chain is read from the chain and no longer shows as not read.
- A record kit or grant file made right after anchoring names that anchor.
- A plain record kit exported on the command line with a credential is listed under "Record packages exported on this machine" too, and "Clear plain exports" lists one package once.
- Clearing plain exports, and deleting a local copy, delete the on-chain proofs folder beside the package; a folder holding other files is kept, and the answer says so. The local files to be changed are read first; if one does not read, it is refused and nothing is deleted.
- **A fetch address set by hand stays with its package**: after a package is moved away and another is exported to the same place, the new one no longer takes the old one's address.

### Preview releases and updates

- "Settings › About" has **"Receive preview releases"**: with it on, the update check looks at stable and preview releases and takes the highest; it is off by default on a stable release. A preview release has a four-part version number, such as 0.2.4.2. It has no on-chain record: only its checksum is checked after download, the card says "Not on chain; only its checksum was checked", and it is never downloaded by itself. Turning the switch off deletes a preview installer already downloaded.
- The update check knows two forms of package file name: today's, and one with `-preview` or `-stable` after the version.

### Command line and AI apps

- A refusal says what to do on a line of its own, through the desktop as well.
- **A command through the desktop that is cut off by a lock or a quit no longer always says the desktop closed**: when it may already have gone out, the answer says where to look before running it again. When another data folder opens, what is in progress is finished first.
- With "Queue only", `anchor` compares the queue with the ledger too, so entries written from the command line are no longer left out.
- Every command-line verb that reads the chain through `--endpoint` takes `--log-index`, and so does `mcp`.
- When a "Recorded for" field is given a character it does not take, the field and the character are named.
- Deleting a program key asks first.
- With the environment variable `ZIKARON_ASKS_OUT` set to a file path, each question asked of a node adds a line to that file, to see where a chain read spends its time. Neither a node's address nor a key is written to it.

### Less power

- **With many records, an idle window no longer keeps the processor busy**: with 1,500 records an idle window used almost a whole core; it now uses about a quarter of a second a minute.
- A window left idle no longer wakes twice a second where the data folder has no ledger or auto-lock is off.
- Spinning marks stand still where the system asks for less motion.

### Interface

- The keys that leave ("Cancel", "Close", "Return", "Back", "Later", "Exit" and the like) are at the lower left, apart from the main key at the right, in sheets and on the New grant, Export record kit and forgotten-passcode pages.
- In menus and pickers the whole row under the pointer lights up, clear of the dividers and the edges.
- Notices inside sheets and cards no longer have a frame of their own, and sheets leave the same space between the title and what is under it.
- When fetching a ledger, the backup file is one row: its name at the left, "Choose a file" at the right.
- Choosing another file clears the last one's failure when restoring from a backup, importing a key file, or recovering the passcode with a backup. When a restore moves aside old files that do not open, the message saying the restore succeeded says where they went.
- "Sync failed" at the lower left shows only when a sync could not read.
- A ledger moved to the new law long ago is no longer said to wait for the move while its chain has not been read; the upgrade card gives a price, and goes on, only once it has.
- "Last reconciled" says when; the self-check says "Passed" or what is missing; the line on the send card is now "Gas units".
- The sidebar's small words are a step lighter in the dark, tips have a shadow, and names in a table are no longer squeezed away in a narrow window.

### Fixes

- A second window on the same data folder opens read-only; before, with the command line allowed to write alone, both could write. Once the first window is closed, the later one can write: come back to it or click in it, with no need to open it again.
- A node address with `?` straight after the host, such as one with a key in its query, now connects, and errors do not show the key.
- When `ZIKARON_DATA` is not usable and the window cannot open, macOS and Windows show an alert saying why.
- A row that opens something also opens when the value on it is pressed.

## 0.2.4.2

A preview release on top of 0.2.4.1: **it has no on-chain record; only its checksum is checked after download**. It is marked as a pre-release on the release page; 0.2.4.1's update check offers it, and a full release's does not unless "Receive preview releases" is on under "Settings › About".

This version mainly keeps one ledger from being written in two places: after a restore, or after another machine takes over the writing, the ledger is first checked against the chain, and writing opens once it matches. A transaction that was sent and never reached a block is sent again as it was instead of being signed anew each time.

### Known issues

- After changing computers or moving the data folder, **do not write with the old copy again**: writing on both sides leaves two entries at the same position, and one is stopped when it is sent.
- Upgrading to this version has not been tried out separately; the packages of each platform are made the way 0.2.4.1's were.

### Upgrading from 0.2.4.1

- **Install over it; existing data is used as it is**, with no step by hand. The formats of ledgers and record kits have not changed.
- 0.2.4.1 still reads data this version has written, with the ledger, the keys and the settings all there; do not have both versions open on one data folder at once. Back on 0.2.4.1, that version does as it did: a transaction that never reached a block is signed anew, and data that was restored or taken over still cannot be written until it has been checked against the chain.
- On a chain whose nodes are all on this machine or a private network, the log index node the app comes with is no longer used and reads "Not in use", also where you added that same address by hand.
- A record package copy that already carries the wrong fetch address from 0.2.4.1 cannot be told apart; correct it once in its "Fetch address".
- For scripts:
  - After a whole-machine backup is restored, after `take-writer` takes over data another machine wrote, and after `adopt` takes in new entries, writing an entry answers `E_READ_ONLY` and sending answers `E_SEND_REFUSED`, both with `token` `LEDGER_NOT_FETCHED`. Run `tail-check` first, and write once it matches the chain.
  - The same `anchor --key` run again, and `anchor --ledger` with "Send automatically" on, answers, while the earlier transaction can still go out, the hash of that transaction as `tx`, no longer a new one.
  - `clean` lists the on-chain proofs folder beside each record package as a `proofs` row, wherever the package is listed.
  - `clean` and `kit-drop` refuse at once, deleting nothing, when a local file they have to change does not read.
  - `log-index-add`, given the address the app comes with in another spelling, answers and keeps the app's own spelling as `url`, and answers `added` `false` when it is already there.
  - `reconcile` does what it did: it checks the ledger on this machine without reading the chain. The contract said it reconciled with the chain, and has been corrected.

### Checked first, then written

- **After a restore from a whole-machine backup, the ledger is first checked against the chain**, since the backup may be older. With a network set the app checks by itself, and writing opens once it matches; when the chain holds newer entries, fetch the newer ledger first.
- **After "Write from this machine" takes over data another machine wrote, the same check comes first**, and also after "Adopt in place" takes in a ledger.
- **Offline, writing stays closed after these three** until the check has been made. Nothing changes otherwise.
- When the first line of "Local data" says it is paused and a network is set, "Reconcile now" beside it checks against the chain, and writing opens if it matches; otherwise it still checks the ledger on this machine only, and its result says "Checked on this machine".

### Sending

- **A transaction that never reached a block is sent again as it was**: when no node holds it any more, running again first sends the same transaction, signing nothing new. Only when its fee cap is below the current price, or its gas is too low, is it signed anew at the same nonce, with both fee rates at least a tenth higher; at most one transaction at a nonce reaches a block. When the current price does not read, nothing new is signed.
- "Send again at the price now" is also at least a tenth above the last one, so nodes do not refuse it for too small a raise.

### Record packages and clearing

- **"Clear plain exports" also clears the on-chain proofs folder**: for a package exported only on the command line, that folder used to stay behind. A folder holding other files is kept, and the answer says so.
- Before clearing, and before deleting a copy, the local files to be changed are read first; if one does not read, it is refused and nothing is deleted.
- **A fetch address set by hand stays with its package**: after a package is moved away and another is exported to the same place, the new one no longer takes the old one's address.

### Log index nodes

- When a chain's nodes are all on this machine or a private network, the log index node the app comes with is not asked, whichever way the chain was added. Before, keeping it in "Add network" and then changing the nodes to this machine made new records on a fork read as not on chain.
- One you clear is not put back when the chain later has a public node again, and the first-run page does not fill it in again when opened once more.
- The app's own address with a slash at its end, its host in capitals or its port written out is known as the same one.

### Preview releases and updates

- What was called an interim release is now a **preview release**, and the switch under "Settings › About" is "Receive preview releases". It works as before.
- The update check knows two forms of package file name: today's, and one with `-preview` or `-stable` after the version.

### Interface

- Sheets leave the same space between the title and what is under it, and a note at the lower left stands apart from the keys at the right.
- Choosing another file clears the last one's failure when restoring from a backup, importing a key file, or recovering the passcode with a backup.
- When a restore moves aside old files that do not open, the message saying the restore succeeded says where they went, with no separate red notice, and "Alerts" keeps a line for it while the app runs.

### Fixes

- One data folder opened by another spelling of its path, such as through a symbolic link, is still the same one. Before, the window stayed paused after the check against the chain had passed, until the app was started again.
- After changing the data folder, the check against the chain reads the new one, with no restart.
- Choosing the test network again while already in test mode changes nothing; before, it was refused when you had added chains of your own.

## 0.2.4.1

A preview release on top of 0.2.4: **it has no on-chain record; only its checksum is checked after download**. It is marked as a pre-release on the release page, and a full release's update check does not offer it unless "Receive interim releases" (its name in this build; "Receive preview releases" from the next one) is on under "Settings › About". That switch starts with this version, so from 0.2.4 download it from the release page.

This version comes with three chains, Ethereum Mainnet, OP Mainnet and Base; reads the logs of the chains it knows from a log index node by default; shows in the grant list which grant replaces which; and on the command line names refusals more exactly, with a line saying what to do.

### Known issue

- After restoring from an older whole-machine backup, **press "Sync" at the bottom of the sidebar first**, and write new entries only once the ledger has been checked against the chain. An entry written before that may fork from one already on chain and is stopped when it is sent. Fixed in 0.2.4.2.

### Upgrading from 0.2.4

- **Install over it; existing data is used as it is**, with no step by hand. The formats of ledgers and record kits have not changed.
- **A data folder you already have gets the preset log index nodes the first time this version opens it**: every chain the app has a log index node for (Ethereum Mainnet, OP Mainnet, Base, Sepolia, OP Sepolia, Base Sepolia) with at least one public node gets one, including a chain read only through public nodes of your own, and one that read "Not in use" is used from then on. The logs of these chains are asked of it first. To do without it, remove it under "Settings › Network"; it is not added back. Chains whose nodes are all on this machine or a private network, and chains with a registry of your own, get none.
- A test-mode data folder, when it opens, gets Base Sepolia as a watched chain once its contracts pass the check. A mainnet data folder does not get Base by itself; add it with "Add network" under "Settings › Network".
- 0.2.4 still reads data this version has written, with the ledger, the keys and the settings all there; do not have both versions open on one data folder at once. Back on 0.2.4, a chain whose nodes are all your own no longer uses its log index node and reads "Not in use" again.
- Four answers that scripts read have changed:
  - A file or package that cannot be written is refused by its cause instead of `E_LEDGER`: `E_IO` (it could not be written), `E_OCCUPIED` (something is already there; nothing overwritten), `E_BAD_PATH` (a file name that cannot be used inside the package), `E_DUPLICATE_PATH` (two files inside the package with one name). The exit code is still 1.
  - An item that is not in the list is refused as `E_NOT_IN_LIST` (exit 1), before `E_SETTINGS_SHAPE` or `E_SUBJECT_MISSING`: `log-index-remove`, `rest-remove`, `kit-drop` and `kit-export --leave-out`.
  - `kit-verify` given a `--work` or `--file` with no matching record in the package now answers `E_RECORDS`, exit 1; before, the exit code was 0 or 3 and only `workFound` or `fileFound` said so.
  - `anchor --ledger`, when the ledger holds entries the queue does not know and the chain's records do not read, answers `E_SEND_REFUSED`, exit 4, with that read's reason as `token`; before, it answered that the queue was empty, exit 1.

### Preset networks

- **The three main networks are laid together**: choosing the first row, "Ethereum mainnet/OP Mainnet/Base", when a data folder is made writes to Ethereum Mainnet and watches OP Mainnet and Base. Test mode writes to Sepolia and watches OP Sepolia and Base Sepolia.
- The app now comes with Base (8453) and Base Sepolia (84532); "Add network" and the command line's `chain-add --preset` have Base.
- A test-mode data folder can watch chains of your own and remove them; the networks the app comes with are still refused there.
- A data folder that has a ledger but no writing chain yet, such as an imported identity's, can choose a network directly, and a watched chain can become the writing chain before the ledger has been checked against the chain.
- Choosing another network takes away only the chains laid with the former one and left as they were; chains you added stay.

### Log index nodes

- **In sight and clearable when adding a network**: "Add network" and the custom page of the first run have a cell "Log index nodes". It is filled in when the chain ID and registry typed are a chain the app comes with, and left empty when the nodes are all on this machine or a private network. One you clear is not filled in again. On the command line, `chain-add` answers `logIndexes`, naming the one in use.
- Logs are asked of the log index node first, once for the whole range. Each log it gives counts only once a node's receipt for that transaction holds it; a node whose receipt does not reads the range itself. When it does not read, the nodes are asked as before. What has been checked is not checked again.
- Logs of the preset contracts are read from their deployment block, even when the start block given is earlier.
- Every command-line verb that reads the chain through `--endpoint` takes `--log-index`, and so does `mcp`.

### Preview releases and updates

- "Settings › About" has **"Receive interim releases"**: with it on, the update check looks at full and preview releases and takes the highest. It is off by default on a full release and on by default on a preview one. A preview release is checked against its checksum only, says "Not on chain; only its checksum was checked", and is never downloaded by itself. Turning the switch off deletes a preview installer already downloaded.
- A preview release has a four-part version number, such as 0.2.4.1.

### Grants and record kits

- **Grants show what replaces what**: the list and the details say "Replaces #N" or "Replaced by #N", and a press opens the other one; before revoking, the sheet says the other one is revoked with it.
- A grant signed in the window can have a custom length past 999 days, up to the same limit as the command line.
- For a grant taken in by its code that the issuer's ledger copy does not hold yet, the time on chain is read from the chain and no longer shows as not read.
- A plain record kit exported on the command line with a credential is listed under "Record packages exported on this machine" too, and "Clear plain exports" lists one package once.
- Deleting a local copy deletes the on-chain proofs folder beside it; a folder holding other files is kept, and the answer says so.

### Command line

- A refusal says what to do on a line of its own, through the desktop as well.
- When a "Recorded for" field is given a character it does not take, the field and the character are named.
- With the environment variable `ZIKARON_ASKS_OUT` set to a file path, each question asked of a node adds a line to that file, to see where a chain read spends its time. Neither a node's address nor a key is written to it.

### Interface

- The keys that leave a sheet ("Cancel", "Close", "Return", "Back", "Later", "Exit" and the like) are at its lower left, apart from the main key at the right.
- In menus and pickers the whole row under the pointer lights up, clear of the dividers and the edges.
- Notices inside sheets and cards no longer have a frame of their own.
- When fetching a ledger, the backup file is one row: its name at the left, "Choose a file" at the right.

### Fixes

- A second window on the same data folder opens read-only; before, with the command line allowed to write alone, both could write.
- When the balance looks short before sending, the node is first given time to catch up with the latest block, so funds that have just arrived are no longer missed.
- A node that does not have the block asked for yet is waited for instead of counting as a failed read.
- A node address with `?` straight after the host, such as one with a key in its query, now connects, and errors do not show the key.
- When `ZIKARON_DATA` is not usable and the window cannot open, macOS and Windows show an alert saying why.
- A row that opens something also opens when the value on it is pressed.

## 0.2.4

This version deposits ETH from Ethereum Mainnet to OP and Arbitrum through the official bridges; a server with no window can have the command line alone, build an encrypted key store and work from a passcode file; logs can be read from nodes that serve logs only, and logs no longer count as single-source; the command line and MCP check a single record file or a ledger folder directly; Windows has one installer whose wizard follows the system language, Chinese or English.

### Upgrading from 0.2.3

- **Install over it; existing data is used as it is**, with no step by hand. This machine's data stays where it is; this version changes no format of ledgers or record kits.
- When a data folder opens, every chain on the preset registry that still has a preset public node (Ethereum Mainnet, OP Mainnet, Sepolia, OP Sepolia) gets the preset log index node, and logs are read from it; chains whose nodes are all your own, and custom networks, get none. To do without it, remove it under "Settings › Network"; it is not added back.
- A test-mode data folder, when it opens, gets OP Sepolia as a watched chain once its contracts pass the check.
- **After upgrading, do not open the same data with 0.2.3 again**: 0.2.3 reads the settings this version writes, but drops each chain's log index nodes as soon as it saves the settings; it does not know the bridge deposit records, and its backups leave them out.
- Three answers that scripts read have changed:
  - Logs no longer count as single-source: `singleSource` and `singleSourceChains` say only whether the facts asked of the nodes had one answering node, so scripts reading them will see them lit less often.
  - When every node refuses a direct `anchor` transaction outright, the answer is `E_SEND_REFUSED` (exit 1) instead of `E_UNREACHABLE` (exit 4), with `token` `BROADCAST_REFUSED` and each node's words in `detail`. A script that retries by exit code should not retry on 1.
  - When this machine's data folder cannot be found, a plain ledger folder's write, a direct `anchor`, a revocation notice, `hand-over`, `take-over` and opening the vault with a credential answer `E_NO_MACHINE` (exit 1), `token` naming which, and nothing is written.
- Where a data folder lies inside a machine folder while the environment names another, the command line and MCP now take the credential, the vault and the send records from the machine folder the data folder lies in. A send 0.2.3 left unfinished in the folder the environment names is not seen by this version; finish it in 0.2.3 before upgrading.
- From 0.2.2, see "Upgrading from 0.2.2" under 0.2.3 below.

### Bridge deposits

- **Deposit ETH from Ethereum Mainnet (from Sepolia in test mode) to OP and Arbitrum through the official bridges**: the source chain's group under "Settings › Network" has "Deposit ETH to {chain}"; while the destination chain is not added yet it reads "Deposit ETH" and says "Add {chain} first".
- The sheet "Deposit across chains" shows from and to, the route ("{chain} official bridge"), when it arrives (OP "Usually within 30 minutes", Arbitrum "Usually within 60 minutes · run by Arbitrum"), the one transaction to sign and the fee cap; entering an amount or pressing "All" prices it, and "Available" shows the balance.
- The chain card lists each deposit in flight: "Signing", "Sent · waiting to be on chain", "On chain · waiting to arrive", "Overdue · check the transaction in a block explorer", "Reached {chain} · not credited", "Failed · the execution on {chain} reverted"; it reads again every 30 seconds and says "Deposit arrived · {chain}" on arrival. A route takes no new deposit while the last one has not arrived.
- Command line: `chain-bridge` (`--amount`, with `--to-chain`, or `--estimate on` to price only) and `chain-bridge-list` (deposits in flight; `--scan on` takes them back from the chain, `--tx` with `--chain` by hash); MCP has the two tools of the same names.

### Test mode

- Test mode writes to Sepolia and watches OP Sepolia, both listed under "Settings › Network"; neither can be removed in test mode, and OP Sepolia goes when test mode is turned off.

### Machines with no window

- **Server packages**: `zikaron-0.2.4-linux-x86_64-musl.tar.gz` and `zikaron-0.2.4-linux-aarch64-musl.tar.gz`, the command line `zikaron` alone, statically linked, needing no system library, with the checksums in `SHA256SUMS-server-linux.txt`.
- **`vault-init`** builds this machine's key store on a machine with no window: the passcode, importing or creating an identity, the network and the entry that creates the ledger, as the window's first run does. One that stopped midway finishes when run again.
- **`--passcode-file`**: every verb that reads or writes a data folder can open the vault with a passcode file, with no window open and no credential; `mcp` takes it too. The passcode and the recovery phrase are read from files only (`--passcode-file`, `--mnemonic-file`, or `--mnemonic-out` to make a new one and write it to a file); a file other accounts can read is refused.
- Built from source, the window is an optional build feature (`--no-default-features` builds the command line alone).

### Nodes and chain reads

- **Log index nodes**: each chain can have nodes that serve logs only. "Settings › Network" lists each chain's "Log index nodes", to add and remove; the command line has `log-index-add`, `log-index-remove`, and `--log-index` on `anchor`, `scan`, `check-grant` and `chain-check`. Logs are read from it and the other facts from the nodes; when it cannot read, the nodes are asked as before. The preset one is used only while the chain still uses a preset public node, and otherwise reads "Not in use · this chain's nodes are all your own". `chain-list` has two more columns per chain, `logIndexes` and `logIndexesIdle`.
- **Logs no longer count as single-source**: logs that one node alone could read are taken, and the nodes are then asked about them; "single-source" says only whether the facts asked of the nodes had one answering node.
- The settled margin and how far a node's head may lag follow each chain's block time: the margin is 384 blocks on the two OP chains and 3072 on Arbitrum One; on Arbitrum a node's head up to 512 blocks behind is no longer a failed read.

### Command line and MCP

- **A single record file or a ledger folder**: `kit-verify --kit` takes one record file or a whole ledger folder, answering `entries`, `rejected` and `records` (each with `anchored`); a record that cannot be judged alone is `needsLedger`, and the window says "Cannot be verified alone · Provide the ledger folder or record kit". A link is read where it points.
- A plain ledger folder takes one write at a time: `init`, the entry-writing verbs, `migrate`, `hand-over` and `take-over` lock the folder, and a second writer waits, so the ledger does not fork.
- Where a data folder lies inside a machine folder, the command line and MCP take the credential, the vault, the handoff note and the send records from that folder, and MCP judges writing alone by it; with no credential there the answer is `E_CREDENTIAL_MISSING`.
- `grant-package --package` answers `ok` at the top level.
- Each line of `scan`'s `unanswered` names the node and its words.
- `kit-export --file` with a package path that is a file every record kit carries answers `E_KIT_PATH`, `token` `OWN_NAME`.
- When `mcp`'s input closes, the calls already queued are done and answered.

### Updates

- After cancelling a download, "Check for updates" checks as usual.
- While checking, the "Check for updates" key itself shows it is busy, and "Download update" cannot be pressed.
- A standing update notice follows a change of the interface language.

### Installers and licences

- **Windows has one installer**, whose wizard is in Simplified Chinese or English as the system's display language is.
- This app's licence (`LICENSE-NOTICE`, `LICENSE`, `LICENSE-CC0`) is on the installer's licence page and in every package, the server packages included; "Settings › About" has "This app's licence".

### Interface

- The interface wording was gone over: status lines read "state · detail", an error's second sentence says what to do, and colloquial phrases became standard ones (for example "This read failed", "Check failed · could not reach the release page", "No response").
- When adding a custom network, changing the chain ID changes the prefilled registry and the other prefilled addresses to that chain's preset values; a cell you changed stays.

### Fixes

- Typing the twelve recovery words key by key, with a space between words, no longer spills into other cells.
- Taking a record kit's originals, two names that differ only in case are refused only on a system where they land on the same file.
- An original named exactly as a file every record kit carries (such as `verify.md`) is renamed "name (2)", and the whole kit exports as usual.

## 0.2.3

This release can check for and download updates in the app, offering a package for install only once it is verified on chain; Windows gets an installer; while waiting for a receipt every node is asked at once and two places giving the same receipt count; and on chains such as OP Mainnet that charge an L1 data fee, estimates, fee caps and balance checks include that fee.

### Upgrading from 0.2.2

- **Install over the old version and keep using your data**; there is nothing to do by hand. This machine's data stays where it is; this release does not change the format of ledgers, settings or record packages. The two new update switches are written to the machine settings only once changed, so 0.2.2 still reads the data this release writes.
- **On Windows, moving from the zip to the installer**: if you turned on "Enable the zikaron command" in the old version, turn it off under Settings > Command line and AI control first, then quit, delete the unpacked folder and run the installer. This machine's data is in `%LOCALAPPDATA%\ZIKARON\` either way; nothing needs moving.
- From 0.2.1, see "Upgrading from 0.2.1" under 0.2.2 below.

### Checking for and downloading updates

- **An updates card under Settings > About**: whether you are up to date, a release found with its date and size, "Download update", and "Cancel" midway. Two switches: "Check for updates automatically" (on by default; once after unlocking, then a full day apart) and "Download updates automatically" (off by default). Only a release higher than this one is offered, drafts and pre-releases aside; a higher release without this machine's kind of package says "No package for this machine". A release found, and a package downloaded and verified, each bring a notice that stays until you close it, with "Download update" or "Install" on it.
- **A downloaded package passes two checks before "Install" is offered**: the release page's checksums, then a record in the publisher's ledger, anchored on Ethereum mainnet, naming it with that digest. A package that fails is deleted; one the chain could not be read for is kept as "not yet verified", and "Try again" checks it again.
- **"Install" hands the package to the system, for you to install**: macOS opens the disk image, Windows installed by the installer opens the new installer, and otherwise the package's folder is opened. The package's digest is computed again first, and a package that no longer matches is deleted with a word why; if the system cannot open it, you are told where it is. Each system takes its own kind of package: macOS the disk image, Linux the AppImage or the deb, Windows the installer where it was installed by one and the zip where it was unpacked.
- It reaches only the release page and that release's files, with no version, system or identifying detail in the requests; the command line and MCP never connect.

### Windows installer

- **A new `ZIKARON-0.2.3-windows-x86_64.msi`**: for the whole machine or for you only; it adds "Zikaron" to the Start menu. The installer wizard is in Simplified Chinese. Before installing, a "附加任务" (Additional Tasks) page has two checkboxes, both checked and either can be cleared: "添加到 PATH" (Add to PATH), so a new terminal runs `zikaron`, and "创建桌面快捷方式" (Create a desktop shortcut), which puts a "Zikaron" shortcut on the desktop; both "下一步" (Next) and "高级" (Advanced) pass through this page. A silent install leaves either out with `ADD_TO_PATH=0` or `DESKTOP_SHORTCUT=0`. A new version replaces the old one and keeps the choices made before; a lower one is refused. Uninstalling removes the programs, the Start menu item, the desktop shortcut and the `PATH` entry, and keeps the machine data. The zip is still provided.
- Installed by the installer, "Enable the zikaron command" leaves `PATH` alone: it shows "Provided by the installed package" when the installer added its folder to `PATH`, and otherwise says the command is not on PATH and that running the installer again adds it.
- The installer began as a contribution by yihtseu (https://github.com/kaptonia/galeed/pull/1), with thanks.

### Chains and fees

- **L1 data fee**: on chains such as OP Mainnet that charge an L1 data fee, the estimate, fee cap and balance check of anchoring, a revocation notice, a key change, a chain-move fee, an enrolment, a ledger upgrade and a resend's quote all include it. Where that fee cannot be read, you are told why and nothing is sent.
- While waiting for a receipt every node is asked at once, and two places giving the same receipt count it as in a block; a node in the list that lags or hangs no longer makes a send wait out the deadline.
- Pressing a single send such as a key change again first asks every node whether the earlier transaction landed, no longer the first node in the list alone; one already in a block is no longer offered a higher-fee resend.
- The gas balance of each chain under Settings > Network is read again after you pay on that chain.

### Command line

- When sending finds entries already on chain, only the entries every answering node says are on chain leave the queue; a queue that cannot be written answers `E_UNREADABLE` with the reason.
- On a machine set up by the installer, `cli-path` answers `state` `provided`; where the installer did not add its folder to `PATH` it answers `unsupported`, and `--open` is refused `E_CLI_PATH_UNSUPPORTED`, saying that running the installer again adds it.

### Fixes

- Switching identity while a chain is read in the background no longer says the reading was not kept.

## 0.2.2

This version lets one environment variable say where this machine's data lives; "Verify record" can check an original; a new record is confirmed before it is written; each chain's gas balance and every fee are said in that chain's own unit.

### Upgrading from 0.2.1

- **Install over it and keep using your data**; there is nothing to do by hand. With `ZIKARON_DATA` unset, this machine's data stays in the platform's default place, the same as 0.2.1. This version changes no format of ledgers, settings or record kits, so 0.2.1 still reads what it writes.
- If you set `ZIKARON_DATA`, only this version and later honour it: 0.2.1 looks in the platform's default place and does not see the data in that folder.
- From 0.2.0, follow "Upgrading from 0.2.0" under "0.2.1" below.

### This machine's data

- **The `ZIKARON_DATA` environment variable**: set to a folder's full path, it holds all of this machine's data for the window, the command line and MCP, and the platform's default place is neither read nor written; unset or empty, nothing changes. Given as a relative path, the window does not open and says why, and the command line answers `E_ARGS` with exit 2, writing nothing. The config "Copy config" gives an AI app carries it, and so does the one copied after a program key is added.

### Verify record

- **Check an original**: the "Verify record" page has a "File" row; choose a file, folder or Git repository and it is fingerprinted as when it was signed, compared with the records in the kit, and the matching record is named. `kit-verify --file` on the command line (through the desktop, or a credential pointed at a home) and the `file` parameter of MCP's `kit-verify` judge and answer alike.
- An original dropped into the box above is answered "This is not a record kit or a record file." (the command line answers `E_NOT_A_RECORD`) instead of "1 mismatch".
- A symbolic link given to verify a record or to make a new record is read as the file, folder or record kit it points to, the same in the window, the command line and MCP; a link to nothing is said as not found.

### New record

- **Confirm, then write**: "Add to ledger" opens a "Check, then add to the ledger" card naming the file, the record name and fingerprint, when the fee is charged, and that a record cannot be fully removed once added; a second press there writes.
- With a folder or Git repository chosen, the "File" row shows only its name, cut short where it does not fit; point at it for the full path.

### Chains and fees

- **Gas balance on each chain**: each chain's group in Settings > Network has a "Gas balance" row, every chain read on "Read chain". The identity card's middle cell is now "Writing chain".
- Fee estimates, caps, balances and transfers are said in the chain's own unit: ETH on a preset chain, a bare number on a chain you added; a sum over several chains carries a unit only when they share one.

### Interface

- **"In progress" at the bottom left names the action you pressed**, as do "… is already running; request skipped" and the busy words on a key.
- **Folders on Windows**: a place that takes a file or a folder asks which first; such keys read "Choose a file or folder" on every system.
- On a page with several drop zones (the record box and the "File" row of "Verify record"; "File" and "Terms" of "Verify grant"), what you drop lands in the one you let go over.
- The identity page's tab "Name and faces" is now "Identity links".

### Fixes

- With the upgrade card open during a key change, "… is already running; request skipped" no longer comes up again and again.
- Renaming an identity to a name another one holds no longer says "this one was not imported".

## 0.2.1

In this version each data folder has its own set of chains: chains can be added, the writing chain moved at a press, and every chain is read at once. The command line does what the desktop does, MCP can do what the command line can, and the app is named Zikaron.

### Upgrading from 0.2.0

- **Install over it; existing data is used as it is**, with no step by hand. The first time a data folder is opened as the writer, the writing chain, earlier writing chains and nodes in its settings are rewritten as this version's set of chains, and the chains of this machine's former table of read-only networks are copied in as chains it watches; the table itself is left in place. A data folder writing on Arbitrum One or Sepolia is used as any other and reads and writes as it did.
- **After upgrading, don't open the same data with 0.2.0 again**: 0.2.0 cannot read the chain settings this version writes, and finds no writing chain and no nodes. Don't restore a machine backup made by this version with 0.2.0 either.
- Upgrading from 0.1.3 to 0.1.5: see "Upgrading from 0.1.5" under 0.2.0 below.

### Chains and networks

- **Adding chains, moving chain at a press**: each data folder has its own set of chains: the writing chain, the earlier writing chains a move leaves, and chains added to watch, read and never written. "Add network" in Settings > Network adds OP Mainnet or a custom chain, its registry, revocation and succession book contracts each checked; with one not passing nothing is saved, and the card says which. A REST API row is added in that chain's "REST API" card. "Make it the writing chain" makes a chain already added the writing chain at a press, there and back; a move puts only the successions, the move to the new law and an old ledger's closing succession on the new chain, the other entries staying on the chain they were anchored on and still read. Editing the writing chain in place and the four-cell move card are gone. Arbitrum One is no longer a preset.
- **Every chain read at once**: reading another's ledger, verification, checks, reviews, the self-audit, the exit gate and the face table read every chain at once, each within its time; a chain that does not read is marked alone, what the others read still holds, and only an action touching that chain is held back. Where that chain's nodes disagree, the refusal is "Nodes returned different results." (`E_ENDPOINTS_DISAGREE` with `token` `DISAGREE` on the command line), judged as for the writing chain. The network page shows one group a chain, the top line saying how many chains and how many online; the most questions per node, REST API mode, automatic anchoring and the proxy share one "Reading and anchoring" card.
- **Test mode**: the first-run wizard and new or imported identities list only "Ethereum mainnet" and "Custom" under Network, with a "Test mode" switch below that uses the Sepolia testnet. A data folder made with the switch on is in test mode: no chain is added and the chain does not move; Sepolia entered as a custom chain or added to watch is a chain like any other.

### The identity page

- The "Name and faces" tab ends with a "Show released items" switch, off by default: off, only the accounts, addresses and display name in use are listed.
- Opening the home chain, binding an account or an address, releasing and changing the display name no longer write a second entry while the same one is queued or sent and not yet read back: writing it again is refused, and the key's place shows that entry's state ("Pending", "Not seated").
- A refused cell says what is wrong with one sentence for each form; the "Role" cell says to use lowercase letters, digits or hyphens; the "Platform" and "Role" cells are no longer prefilled.
- Where batches before it mean several confirmation cards in a row, the title shows "1/N".
- "Public on chain, never erased." is gone from the open-home-chain, display name, bind account and bind address cards; on the open-home-chain card the chosen chain is filled across its row, and a chain not entered is grey and cannot be chosen.

### Lists and home

- An upgraded ledger numbers its old-law and new-law segments each from the start: the Records page, another's ledger, the grants page and the export pick table order rows by their place in the ledger and know them by entry, so entries with the same number in the two segments no longer interleave or open each other; another's ledger's "last anchored" names the entry last anchored.
- "Cancel" and "Verify and export" on the export page sit under the left column of cards.
- The "Last batch" card is gone from home and alerts; the ledger page and the pending tab keep that row.

### Command line and AI apps

- **Local verbs**: 64 new, through the desktop (`--home`) or by the credential (`--data <machine folder>`), by the window's own action, answered once it lands: settings (`auto-anchor`, `audit-every`, `zone-set`, `proxy-set`, `endpoints-set`, `cli-path`, `log-asks`, `rest-mode`); identities and keys (`key-new`, `key-import`, `key-list`, `key-label`, `identity-switch`, `role-switch`, `key-export`, `key-delete`); the vault and machine backups (`vault-status`, `vault-backup`, `vault-backup-peek`, `vault-reset`); the home (`network-choose`, `home-measure`, `home-cap`, `home-change`, `home-move`, `take-writer`, `ledger-fetch`, `adopt`, `mirror-export`); the queue and checks (`queue-entry`, `anchor-estimate`, `anchor-resume`, `anchor-bump`, `reconcile`, `tail-check`, `self-check`, `recheck`); chains and REST rows (`chain-list`, `chain-test`, `chain-add`, `chain-remove`, `chain-move`, `rest-add`, `rest-remove`); the published address and kit copies (`publish-set`, `publish-check`, `kit-copies`, `kit-link`, `kit-drop`); git repositories (`repo-add`, `repo-check`); the held grants (`held-import`, `held-list`, `held-review`, `held-upstream`, `held-note`, `review-every`); another's ledger and diligence (`book-read`, `address-remember`, `address-forget`, `diligence`); `face-reseat`, `grants-migrate`, `face-consent`. `key-export`, `key-delete`, `vault-status`, `vault-backup` and `vault-reset` go by the credential only; `key-words`, `key-primary` and `vault-reseal` are done on the desktop alone, the command line answering `E_ON_DESKTOP`. Recovery phrases, keystore passphrases, backup passwords and REST service keys are read from files only, and the phrase file `key-new` writes is readable and writable by its owner alone.
- **New flags on existing verbs** (through the desktop, or by the credential on a home): `history` takes several files, a folder, a git repository and the four "For" cells; `grant` takes exclusive and a terms document; `kit-export` picks entries by date, adds the package for 0.1.x and leaves originals out one by one; `kit-verify` takes an address and a work; `migrate` upgrades a home's ledger, carrying on to the end or saying the stage reached, `--estimate` first. `ledger-fetch` can set the local home aside on a conflict.
- **Consents signed on the command line**: `face-consent` signs a consent with the seat's key and prints it, writing nothing to the ledger; it is allowed while putting on chain from the command line sends, and refused `E_CLI_QUEUE_ONLY` while it only queues.
- **MCP as able as the command line**: every verb the command line can do with a credential is an MCP tool, its parameters its flags, answering and refusing alike; withheld are only what is done on the desktop by hand (`init`, `key-words`, `key-primary`, `vault-reseal`), `mcp` itself and `keygen`, whose answer holds a private key.

### Other

- **The app is now named Zikaron**: the window title, the heads of the passcode gate and the first-run wizard, the About page, the Settings title, the name the system shows and two lines of the command line all say "Zikaron"; the macOS app bundle is now `Zikaron.app`, and the disk image's volume name with it. Data folders, the bundle identifier, the program names and the versioned release file names are unchanged, and existing data and settings are used as they are.
- **Nix flake**: `flake.nix` and `flake.lock` at the repository's root let Nix build `zikaron-desk` and `zikaron` from source on Linux, with the licence and the third-party licences (from SakuraRainn's PR #6).

### Fixes

- In a whole-kit export, of two originals sharing a name with different contents the later lands as "name (2)" and is taken out under it.
- An export held by a chain that could not be read names that chain, and the export page no longer counts entries anchored on it as not on chain.
- Verifying a kit whose stated chain is not added reads this data folder's chains, marking only the entries with no anchor found as unreadable right now.
- "Gas balance" refreshes with each chain read.
- "Record name" follows the file chosen.
- In "Choose a record" the row not yet on chain no longer wears "Grant after it is on chain".
- Checking a grant asks only that grant's revocation notices and key records, no longer reading whole contracts back.
- Asking several nodes, once one has answered the rest get at most twice its time, three seconds at least; the anchors' proofs for an export take the first that builds; a node that times out rests a few seconds.
- Switching identity enters the role that identity was last left in.
- Naming an identity with another identity's name is refused, as on making or importing one.
- The grantee home's "Active grants" leaves out revoked ones, and its "pending" count is the Records page's.
- A two-hop grant package's top card shows its first anchor time.
- A kit copy removed by "Clear plain exports" takes its hand-set link with it; a new export to the same place no longer picks up the old link.
- The grey note row in a card is drawn at a row title's size, in the middle of its cell.
- The restore-from-backup card shows its row head whole.

## 0.2.0

This version moves to the new law, `zikaron/2` and `zikaron.kit/2`: an identity can change its key, and losing the old key afterwards leaves the ledger untouched; a ledger can move chain and be read on several; a grant can go out with its original, encrypted for the grantee, in one package. 0.1.x ledgers upgrade with one confirmation, their anchors still good.

### Upgrading from 0.1.5

- **Install over it**: the machine folder and data folders of 0.1.5 and earlier (from 0.1.3) are used as they are, with no step by hand. One exception: on a machine with "With a credential" on, the old credential file is no longer read; the desktop removes it on unlock and turns the switch off. To use it, turn "With a credential" on again and add a program key.
- **The upgrade opens on first start**: an identity with an old-law ledger opens "Upgrade to the new law", listing the transactions it sends and their estimated cost; one confirmation takes it through (old entries on chain, the old ledger closed, the new law's first entry). Interrupted, it goes on from there next time, signing and sending nothing twice. A ledger not upgraded is still read; new entries are written once it is upgraded.
- Upgraded, one ledger shows its two segments in one table, the old segment's anchors still good. Record kits and grant files 0.1.x exported are still read.
- **Once upgraded, don't open the same machine folder with 0.1.x again**: this version rewrites the identity list in a new form as it opens, and new-law ledgers are a new form too; the older version reads neither. For a ledger with an old segment, the export page's "Add a package for 0.1.x" lets someone still on 0.1.x read that segment.

### The new law

- **Root and key in office**: an identity's address to others is always its root; entries are signed and transactions sent with the key in office.
- **Change key**: one entrance in settings, two ways: "Change key" in Settings > Identity key. With entries off chain, or a chain whose succession book doesn't read, no change starts, and the card says where to go. **Key made on this computer**: the next generation of the same recovery words, or new words (by identity: both roles change); its fees are sent by you, or with "Send from old key" at the "Old key's balance" step, which moves the old key's balance to the new key chain by chain. **Key at a given address**: the new key's private key is elsewhere; once written, only that address's private key can go on writing and this computer is read-only; the other side presses "Take up" once it has the ledger. Once the change is written and on chain, what is left on the old key on each chain can go to an address typed in (the new key's by default) with "Send the old key's balance", or stay with "Leave on old key". The change is written to the ledger, put on every chain and entered in the succession book (on Sepolia today). A replaced key is kept only to open what was sealed to it.
- **Changing the key of a remote plain ledger**: the command line writes no key change. A plain ledger goes to the desktop by `hand-over` and `take-over`, and back after; the manual's command line chapter has this section. The ledger page's "More" keeps only "Add note".
- **Moving chain, several chains**: "Move chain" in Settings > Network. Key changes and the move to the new law go on the new chain first, in order, then the rest; the chain before stays in the basis and is still read.
- After someone else changes key: checking their grants, encrypting to their key in office and the revocation watch read their ledger's lineage and the succession book first.

### An identity's faces

- **The new law `zikaron.face/1`**: an identity writes platform accounts, addresses on chain and a display name into its ledger, each sent on its home chain in a transaction carrying its bytes; anyone holding only the chain reads from the root the faces that stand now, their spans, the display name, the home chain and the key lineage.
- **The Persona page**: under "Home" on the Recorder's rail, three tabs, "Overview", "Name and faces" and "Home chain". Setting the display name, binding and releasing accounts and addresses, opening and moving the home chain, entering each chain's book and signing again what isn't seated are all there; every cell comes from the face table and each chain's book as read again.
- **Signing into an identity**: Settings > Identity key gains "Sign this address into a Zikaron identity": this identity's key signs its consent for the identity and role typed in, to paste where that identity binds the address.
- **Someone else's faces**: "Other ledgers" on the check page gains a block of their faces; on the command line `face-table`, five verbs that write face entries, and MCP tools of the same names.
- **Move to a new root**: an identity whose root key is lost or leaked moves its faces to a brand-new root from the Persona page's Home chain tab: the old root writes a reroot, the new root writes its origin, and once the two tables name each other it reads Checked. Only faces move: the old root's ledger, grants and key changes carry on, and its Persona page shows only "Moved to root". On the command line `face-reroot`, `face-origin`, `face-joined` and MCP tools of the same names.
- The "Enter in the book" row that showed in Settings > Identity key only after a refusal is gone: entering is on the Persona page's home chain tab. A key change takes up the home chain's book first, and doesn't start with a face entry not seated or a chain not entered.

### Grant packages and record kits

- **Grant package**: "Export grant package" on a grant's detail page, with its original or not, encrypted for the grantee or not; dropped on the verifier it shows the grant check, whether the files match, and "Take out originals". On the command line, `grant-package`.
- **Record kit**: the manifest is written under `zikaron.kit/2`, naming the chain it is anchored on and where each entry is anchored; renamed originals come back under their names, and a folder original's top name travels in the manifest. A ledger with an old segment also gets a package 0.1.x can read.
- The verification result's "Details" names the basis read.

### Local data

- **Clear plain exports**: a row in Settings > Local data listing the plain record kits, grant packages and ledger mirrors this machine wrote and that are unchanged, removed once confirmed; on the command line, `clean`.
- The kit verification result file keeps only what its readers read: no longer this machine's address, and of transaction numbers only each record's earliest anchor; the command line's record of a direct send is kept encrypted.

### Nodes

- **REST API**: a "REST API mode" switch in Settings > Network; while it is on, Etherscan and Blockscout APIs can be added (a Base URL and your own API key). Each is a node just as an RPC node is, in the same agreement; one service counts once. The key stays on this machine, never in the ledger.
- **RPC nodes**: one row each, added and removed one at a time; an address alone is on this ledger's chain.
- **Reading logs in pieces**: each node is asked the whole range first; when every node refuses it, each halves its own range until a piece is answered, then goes on at the width answered, and the first node to finish ends the read for the rest. Each node has a limit on questions per read, "Most questions per node" in Settings > Network (1 to 1000, 256 by default), the one value the desktop, the command line and requests through the desktop read; a node that reaches it gives way without holding up the others, and a read that does not finish gives its last refusal in its own words and points to that row.
- **Which nodes are asked**: a node that could not be reached or gave no usable answer in a read is asked nothing more in that read, nor waited for; a method a node said it does not offer is not asked of it for a day.
- **One answers, one answers empty**: when several nodes are asked and one gives an answer while another answers empty, the read waits until two agree, never taking the empty answer as "none".
- **Waiting on a receipt**: only nodes of the batch's chain are asked; a node of another chain is asked nothing past its chain id, so with one node of each in the table a landed receipt reads as landed. When every node serves another chain, the stuck batch says "Every node serves another chain: no price to offer".

### Command line and AI apps

- **Program keys**: "With a credential" now gives each program a key of its own. Add one in Settings > Command line and AI control (past the passcode, shown once); the program brings it in the environment variable `ZIKARON_CLI_PASS` when it starts the command line; deleting one voids that one. No key or a key that opens nothing is refused by name (`E_CREDENTIAL_PASS_MISSING`, `E_CREDENTIAL_PASS_UNKNOWN`).
- `scan --ledger` reads REST API rows with the keys this machine keeps; `singleSourceChains` counts the nodes that answered, as `singleSource` does.
- New verbs `migrate` (an old-law ledger continued under the new law), `grant-package` and `clean`; `audit`, `check-grant`, `chain-check` and `kit-verify` answer the new law's reports, and `UNPROVEN` joins the exit codes.
- The MCP read tools' input schemas name the parameters a call must give.
- Through the desktop (`--home`), an entry the ledger's rules refuse answers the same reason and `token` as writing directly or with the credential (`E_RETRACTION`, `E_GRANT_WITHHELD`, `E_REVOCATION`, `E_ANNOTATION`, `E_WOULD_BREAK`); every other refusal answers the reason the command line gives the same cause (`E_ALREADY_ROOTED`, `E_ENTRY`, `E_EXTRACT`, `E_ADDRESSED`, `E_READ_ONLY`, …), or, for a cause of the desktop's own, its code with `E_` before it (`E_DOOR_UNREAD`, `E_IN_FLIGHT`, …), no longer one name for all; a path through the desktop is made whole by the kind its verb's row declares; the desktop's `detail` no longer follows the desktop's language, and the output is the same in either system language.
- `kit-verify` also answers each record's `deleted` (the entry of the kit's ledger that deleted it); `clean` lists the anchor proofs folder beside a record kit with it (kind `proofs`), kept when it holds other files (`foreign`).
- Through the desktop (`--home`), the line given for `NOT_OPEN` names all three cases: the desktop is locked, not running, or has another data folder open (its window on another role or identity), and says where to go; someone whose window is open and unlocked on the other role is no longer told the desktop is locked or not open.
- `scan --endpoint` judges as `scan --ledger` does: a node that does not answer marks the reading single-source and is named in `unanswered`; only when none answers is it `E_SCAN`.
- `kit-export --file` answers a package path the package's naming rule does not take with `E_KIT_PATH`, naming the segment and the character.
- `anchor` sending directly (`--key`) passes the balance gate before signing: a balance short of the most the transaction can cost answers `E_SEND_REFUSED` (`token` `INSUFFICIENT_FUNDS`), and nothing is sent.
- A `--ledger` naming a desktop data folder itself names its `ledger` folder; a relative path is read from where the command runs. `init --ledger` naming a desktop data folder whose ledger holds no entry yet answers `E_ON_DESKTOP` (the ledger is created on the desktop).
- Writing an entry with the credential, the gates are asked in order: the read-only mark, the ledger's last position, a broken chain, a handed-off ledger; a fork at the last position answers `E_TIP_FORKED`.
- A check of grants (`check-grant`, `chain-check`, `grant-package --package`) given `--endpoint` and no `--now` takes the latest block's time on the chain it reads as now, as the desktop does; where a check is `UNKNOWN` for a missing piece, the answer adds `gaps`, naming each.
- An MCP tool's parameter that takes a path says so: an absolute path on this machine.
- `adopt`, `attest`, `depth`, `fpm-sign`, `ack-sign`, `anchor --form bare` and `scan --adoptions` are gone.

### Removed

- The three "Depth" figures, "Import anchor proofs", "Sign a claim for someone", and a record kit's proof attachments.

### Fixes

- With "Through the desktop app" on and the desktop unable to open its door (a data folder path too long, say), the switch says why.
- The first start's sixth step, "Whole-machine backup", counts the ledger as it is after its first entry.
- The "Clear plain exports" card no longer shows a check on "Delete" as it opens.
- On the wizard's second passcode pass, "Enter it again" lines up with the cells; "Look up a ledger" no longer fades in twice.
- Setting the machine folder aside reads the key store when pressed: a key store that reads again is not moved.
- The status tag beside a detail page's title is drawn; the upstream ledger folder can be cleared; a grant check with no node names the gap.
- The first start no longer shows the two "Recommended" tags.
- After exporting a grant package, the toast names the folder it is in, not the file again.
- Verifying a record kit: a record its author deleted says "Deleted" and by which entry, and a note the ledger wrote on a record is shown under its row; exporting all leaves a deleted record's original out, said apart in the toast.
- A check's details, a send's failure and every error's details no longer show error codes or a node's own text: the verdict and each check's state read "Passed", "Failed" or "Undecided", and nodes are said by kind.
- The upgrade card's count and cost follow the stage it stands at: coming back half way, no figure before the chain is read, and a step sent and waiting is not counted again.
- With one node down and another bounding a log question's width, a send goes out; when the read before a send does not come through and a node was reached and refused, it says "Nodes were reached, but none could answer", no longer "Cannot reach any node"; the details give each node's reason.
- Clearing plain exports clears the anchor proofs folder beside a record kit with the kit: when the kit was moved away, the folder left behind is cleared too, and one holding other files is kept.
- Auditing a new-law grant shows the issuer ledger's state and entry count.
- The app's name in the menu bar, dock, task bar and launchers is "ZIKARON Desk", as in its window.
- With three nodes or more in the table and one that keeps rate limiting, that question rests from it by what it said, no longer asked of it at every read.
- Every moment in the window is drawn in the zone the settings name, unmarked: "Last synced" in the side bar no longer adds "UTC".
- The default time zone is "Follow the system": one never chosen follows the system's zone; UTC once chosen stays.
- Exporting the whole ledger from the export page, a deleted record's original is marked "Record deleted; its original stays out" in the list before the export and after it.
- Coming back to an upgrade half way, a step written and not sent reads "Not sent yet" and is counted, and "Upgrade" sends it on; the key says why while it is grey.
- With "With a credential" on, "Copy config" under "Connect an AI app" adds a program key and writes it into the configuration's `env`, so the app writes as soon as it is connected; with it off the configuration carries no key, as before.
- The Identity page reads no disk while it stands still: whether its write keys are grey goes by the answer judged when the page opened, the seat changed or a read or write landed, and a press still judges on the spot; before, the longer the ledger, the slower the page.
- If the primary identity changed to new words and the machine lost power or the app was forced to quit as the new recovery seal was written, the next unlock writes that seal from what was recorded before the change; before, the vault was left with no recovery seal, and nothing said so.
- When the chain holds records this machine lacks, the notices now say "N records on chain are not on this machine"; in Clear plain exports, the folder beside a record kit is listed as "On-chain proofs".
- For an imported identity with no ledger yet, "no records of this key on chain" holds only for the chain it was checked on: if the chain or the registry changes before the ledger is created, the new chain is checked again, and the ledger can be created once that is done; while the ledger still needs fetching, the ledger page offers "Fetch ledger", not "Create ledger".
- When "Look up a ledger" is given something that is not the whole ledger from its start, it says so and asks for the whole ledger or its publish address.
- A grant's window said short carries the years unless both ends fall in this year; "Last on chain N days ago" rounds down, and under a day reads "Last on chain today".
- A new app icon, its outline unchanged.
- **Dropping files on Linux**: in a Wayland session the window runs on Wayland and takes the files and folders dragged onto it itself; before, it ran on X11 whenever an X display existed, and received none under xwayland-satellite (common with niri) or in a pure Wayland session. On GNOME with XWayland it runs on X11 as before; on GNOME with XWayland turned off drops do not reach the window, so use the file dialog. On Linux a drop zone that takes either a file or a folder first asks which to choose when clicked, so a folder no longer has dragging as its only way in. Reported by DNKYr (issue #3 and PR #4 on the public repository).

## 0.1.5

This version fixes the passcode cells on first start that took no typing, and a set of problems in the window and on the command line; a new grant's end day can be picked on a calendar.

### Upgrading from 0.1.4

- **Install over it**: 0.1.4's and 0.1.3's machine folder and data folders are used as they are, with nothing else to do. This version does not change the form of any data, so 0.1.4 still reads what this one writes. Data from 0.1.2 or earlier comes across as the 0.1.3 section's "Upgrading from an earlier version" says.

### Interface

- **A grant's end day**: with custom validity on a new grant, the end date block opens a calendar too; the day picked is the day the grant ends, at the start's hour and minute, and its length is worked out from it. Days up to the start's cannot be picked.
- **Segments within a page**: switching segments on the Verify and Records pages slides the selection across without playing the whole page in again.

### Command line and AI apps

- **MCP**: the protocol layer joins the command line's shared skeleton; answers and behaviour are unchanged.

### Fixes

- **Setting the passcode on first start**: the passcode cells on the wizard's first step take what is typed; before, nothing went in, and a new machine could not pass the first step.
- **State pills at the head of detail pages**: the pill on the right of a detail page's head (grants, ledger entries, others' pages and more) is drawn again.
- **Input methods**: letters a Chinese, Japanese or other input method is still composing no longer go into a field; only the chosen characters do, also when Return is pressed or the focus moves mid-composition.
- **Whole-machine backup export**: the dialog shows "Collecting", "Encryption", "Writing" and "Reading back" in turn and closes only once the export has landed; Cancel and Esc wait meanwhile. Before, it closed at the start, looking done.
- **A note's entry**: once a note is written its entry is cleared, so the next one is not hung on the same entry; the picker's first item, "No entry", takes the entry back.
- **A command waiting as the desktop quits**: locking, closing the data folder or quitting answers a command waiting through the desktop with `CLOSED` before the connection ends; before, under load, it could read as a broken connection. A command line that does not read its answer no longer holds the desktop: it waits five seconds at most.
- **The last press of an identity switch stands**: pressing the identity you started from while a switch runs lands on it; before, it landed on the one pressed before.
- **A way on when the key store cannot be read**: the lock screen has "Move this machine's data aside and start over": the whole machine folder is set aside beside it, not a byte deleted, and the first-run wizard opens, where a whole-machine backup restores it.
- **After resetting an empty key store**: resetting an empty key store from the lock screen opens the first-run wizard again; before, the window was left empty.

## 0.1.4

This version lays out and draws the whole app anew, with motion that flows and no flash on refresh; alerts list only what needs attention; AI apps can call the command line through MCP, by the same two ways as before, "Through the desktop app" and "With a credential". A record package's originals can be taken out once it is verified, and a record package can be encrypted to one recipient, so that only they can open it.

### Upgrading from 0.1.3

- **Install over it**: 0.1.3's machine folder and data folders are used as they are, with nothing else to do. Data from 0.1.2 or earlier comes across as the 0.1.3 section's "Upgrading from an earlier version" says.

### Record packages

- **Take out originals**: "Take out originals" on the verify result card takes the originals that match their records into a folder you choose, under their own names; a signed folder comes out whole. A name the folder already holds refuses the whole batch with not a byte written; everything is written into a staging place and checked against its fingerprint before it is moved into place, and a failure on the way takes it all back; a link is refused, and nothing is ever written outside the chosen folder.
- **Encrypted record packages**: turn on "Encrypt the record package" on the export page and give the recipient's address (the app finds a transaction they signed on chain and recovers their public key) or their public key, and the `.zkit` exported opens for them alone. The package does not say who it is for; whoever is not the recipient cannot even verify it. The limits are in the user manual's "Record kit" section.
- "Details" in Settings > Identity key has a "Public key" row with a copy key: what others fill in to encrypt a record package to you.
- An encrypted record package dropped elsewhere (others' ledgers, due diligence) is refused with "This is an encrypted record package. Open it on the verify page".
- Opening an encrypted record package, a key of one identity on this machine that does not read no longer stops the others: the next is tried; when none opens it, the one that did not read is named, never "none is the recipient".
- **A node behind no longer voids a read-only network**: a node not yet synced to the block its registry was deployed in no longer marks the whole network "fingerprint mismatch"; the verify page, others' ledgers, the grant check, due diligence and exporting to an address read it on its other nodes; only when no node has the contract there is it a mismatch.
- Exporting to an address: a read-only row with the current network's own chain and registry is that network itself, and failing to reach it no longer says the chain could not be read; with no chain set for the data folder, the read-only networks read through with no anchor say "not anchored".
- **A signed folder has the same fingerprint on every system**: paths inside it are joined by `/` everywhere; a folder signed on Windows by earlier versions still matches when verified, exported or taken out on macOS or Linux. A folder signed on Windows by this version does not match when checked on Windows by 0.1.3 or earlier; the other side should upgrade too.
- Taking out originals: the same file attached alone and inside an attached folder comes out under the name it was signed with alone; a file inside a signed folder that comes out whole is no longer placed again beside it; a signed file kept inside a folder comes out under its own name.
- The command line with the credential, scanning its home, finding a recipient's key and sending its home's queue, goes by this machine's proxy setting; set to "System", it follows the system's proxy settings, never the terminal's proxy variables (not even those an AI app starts it with).

### Interface

- **A new layout**: each settings page opens with an overview card (an icon, the name and state, three figures), with its rows in groups below; a form's field names stand above its fields; a sheet's rows line up with its title and its footer stays at its foot. The lock screen, the passcode gate's states and the first-run wizard are drawn anew.
- **Materials and depth**: the background, cards, floating panels and sheets each sit at one level, their shadows and grounds following it. On macOS the system's own material lies under the window (from macOS 26 the window corners and traffic lights follow the system's new style), on Windows 11 Mica; elsewhere the ground is opaque as before.
- **Motion that flows**: changing pages and lists, toasts coming and going, sheets opening and closing, folds, segmented controls and switches all move, and a change of course goes on from where things are; content updated in place moves in place, without replaying the page's entrance. With the system's "Reduce motion" on, only fades are left.
- **No flash, no false state**: while the ledger or the grants list refreshes the page keeps drawing the last reading and swaps in the new one where it stands, never emptying first; a ledger check under way no longer shows "Problems" for a moment.
- **Switching language**: words that change cross-fade where they stand.
- **Date picker**: pick a year and a month, then the day.
- **Folds and drop-downs**: with too little room below, the window slides to show them whole; on a page with keys held at its foot, what opens stops above the keys instead of behind them.
- **Highlights**: hover and selection blocks keep an even gap on all four sides, their corners matching the card's; in a sheet's list (such as "Choose a record") the first and last rows light as tall as the rows between.
- **Type**: Latin letters, figures and signs in medium and semibold weights use Inter (SIL OFL 1.1, embedded with the app).
- **Words**: explanatory small print is kept to what is needed; the app has no small blue links any more, plain keys or whole clickable rows stand in their place; a time is just the time (e.g. `2026-10-17 00:42:11`).
- **A new record** is made in one step; its name defaults to the file's full name, extension and all.
- **Network**: nodes and chain settings are edited in one "Edit nodes and chain" sheet, with one "Save".
- **A new grant**: the "Checks before issuing" card and the first-grant checklist (its two ticks and its reset) are gone; the form takes the page's whole width.
- **A new grant's custom validity**: the start's day is picked on its date block's calendar, with an hour and minute beside; the length is given in days, hours and minutes (at most 999 days); the end is worked out from the two and shown on the date block at the right. Start and end are no longer typed as seconds.
- **The "Command line" page is now "Command line and AI control"**.
- **Sheets**: the fixed reminder notes on confirmation cards are gone.
- **Delete keys**: the last step of deleting an identity or a record, and the second press that removes a local copy or a read-only network, is a red delete key.
- **Copy keys**: in details only machine values (addresses, fingerprints, hashes, paths and the like) carry a copy key; words and counts do not.
- **On macOS the window is drawn through Metal**; Windows and Linux keep OpenGL.
- **"Choose a record" in a new grant** opens a sheet: a search field, start and end dates (with a calendar), and the records below; click one to choose it. Records that cannot be granted yet are greyed out with the reason.
- **A key is as wide as what it says now**: no room is kept for what it says while busy, and its width eases as the words change.
- **The setup wizard's column** is as wide as the main window's side bar; leaving the wizard goes straight to the main window, with no ghost of it left behind.
- **Switching identity no longer stalls**: the sidebar's switch between Recorder and User, and switching identity in settings, run in the background, and the new identity's pages replace the old in place once read; switching again on the way, the last one stands; a switch that fails says why and stays where it was.
- **A field named as its dialog's title no longer repeats the name** (as "Publish address").
- **Sheet details**: no scroll bar along a sheet's right edge when its content fits; an "Advanced options" or "By hand" fold at a sheet's foot stands off the keys below as anything else there does, closed or open; switching to another app and back with a sheet open no longer flashes the window or brings the sheet up again.
- **Page form details**: a form on a page ending in an "Advanced options" fold stands off the keys below as a field does, closed or open.

### Alerts

- The alerts page, the rail's count and the toasts list only what needs attention (warnings and errors); the whole-machine backup no longer appears among the alerts. With none, the page says "Nothing needs your attention".

### Command line and AI apps

- **`zikaron mcp`**: AI apps call the command line through the Model Context Protocol (MCP), with no terminal needed. The write tools (`history`, `grant`, `revoke`, `adopt`, `annotate`, `retract`, `kit-export`, `anchor`, `kit-verify`) each go "With a credential" or "Through the desktop app" as the switches stand at that call; `kit-export`'s package and the originals `kit-verify` takes out land in the folder you give, the rest write this machine's data folder only. The read tools are `show`, `audit`, `scan`, `check-grant`, `chain-check`, `depth`, `badge` and `contract`; `scan` takes only `home` and reads with that data folder's chain settings and nodes; `audit`'s `out` and `badge`'s `encode` are not given. Each call is that command, and its answer's bytes and exit code are those of the same command typed in a terminal; making keys, every way that takes a private key, handing a ledger over and the fee bump are not given. Putting on chain follows "Putting on chain from the command line": with "Send automatically" it spends this identity's gas.
- **"Connect an AI app"**: in the "Terminal" group of Settings > Command line and AI control, "Copy config" copies the configuration to paste into the AI app's MCP settings.
- **Taking originals out and encrypted record packages work on the command line and in AI apps too**, through the desktop and with a credential alike, with the desktop's conclusions and refusals word for word: `kit-verify --originals-to <folder>` takes the originals out (a plain package needs no home and no key); `kit-export --to <address>` or `--to-key <public key>` exports an encrypted package (with a credential, the key is looked for on the data folder's network and this machine's read-only networks; directly on a plain ledger folder, give `--to-key`, or `--to` with `--endpoint`); `kit-verify` opens an encrypted package with the desktop's identities through the desktop, with this machine's identities with a credential (`--ledger <home>/ledger`), or with `--key-file` directly. An encrypted package's refusals are the new `E_ADDRESSED`; a network not read is exit 4 (no answer), through the desktop too. Taken out, the answer adds `taken` (the names) and `path`; not taken out, the refusal is the new `E_EXTRACT`, its `token` saying why, with nothing written in the chosen folder. Other verbs that read packages (such as `audit`) refuse an encrypted package with `E_ADDRESSED` (`ADDRESSED_ELSEWHERE`), pointing to `kit-verify`. In AI apps `kit-export` takes `to` and `to-key`, and `kit-verify`'s `home` may be left out.
- **`kit-export` takes the originals as the desktop does**: exporting from a desktop data folder, through the desktop (`--home`) and with a credential alike, the chosen records' originals go in by default, taken as the desktop's export page takes them, and the answer lists `originals` and `leftOut`; `--originals none` (the `originals` parameter of the AI app tool) leaves them out. Before, the road through the desktop took none, and the credential's road could not leave them out. A plain ledger folder still takes its originals one by one with `--file`, and `--originals` there is refused as misuse.
- `scan --ledger <a desktop data folder's ledger>` with no `--endpoint` takes that data folder's nodes with the credential (and this machine's proxy), read as anchoring with a credential reads them.
- `CLI-SCHEMA.md` gains section 13, the protocol; `contract` lists `mcp` among the verbs.

### Fixes

- **A new grant starts from the chain's present**: opening a new grant reads the latest block's time from the current network once, and both the presets and a custom start day count from it; if the latest cannot be read, the chain time heard last is used and the date blocks say so. Before, the start was the chain time this machine had last heard, possibly days earlier, so the window signed was shorter than the one chosen.
- **A data folder replaced by a file says so**: switching role or identity to a data folder another program replaced with a plain file is refused with "A file stands where a folder should be", suggesting to move the file away or choose another place; before, this was an unknown fault (on Windows, a missing file). The same on macOS, Linux and Windows.
- **A wrong key in the key store is not used**: a slot holding a key whose address is not the slot's own is refused by the desktop (the other slots still read), as the command line refuses it; before, it was used.
- A file written by its bare name into the current folder lands as reported (before, the write could be reported failed while the file had in fact been replaced).
- Resetting a forgotten passcode with the recovery phrase or a key file, typing a word cell by cell or the file's password no longer moves the focus to the new passcode line halfway; it moves on Return or Tab in the last cell or the password, a click on the passcode line, or one paste filling all twelve cells.

## 0.1.3

This version lets the command line write the data the desktop keeps sealed even while the desktop is closed or locked, authorised by you on the desktop, for a time you choose, and taken back whenever you like; a ledger can be handed back and forth between two places, and a record kit is now one file; following the system's proxy runs the system's automatic configuration script and takes proxies that ask for credentials, HTTPS proxies and SOCKS4; the machine settings keep only the two the passcode gate needs in plain. **Data an earlier version left is not read and nothing converts it: bring it across by hand as in "Upgrading from an earlier version" below.**

### Upgrading from an earlier version

- **This version's form only**: an earlier version's machine folder (key store, identity registry, settings), local files in an earlier encrypted form, plain files and older key store forms are not read and nothing converts them (the reason is named and the file left as it is); this version starts from an empty machine folder.
- **One step by hand brings a ledger across**: follow "Upgrading from an earlier version" in section 2 of the manual: ① in 0.1.2, "Export ledger mirror" to a folder outside the machine folder, then quit; ② move the earlier version's machine folder aside together with its pointer file (Appendix B of the manual says where both are); ③ start this version, set a passcode and import the identity with the same recovery phrase; ④ when the wizard reaches "Create the ledger", do not create a new ledger: click "Adopt existing ledger folder" and "Adopt in place" the mirror's `author` folder, which checks every entry again and checks the ledger against this key's records on chain, and the step is done; ⑤ run the ledger check on the Ledger page and see it come back "OK".
- Encrypted local files written by this version cannot be read by earlier versions.

### Command-line writing

- **Two switches**: the "Automation level" group in Settings > Command line. "Through the desktop app" decides whether the door is open (`--home`, no passcode); "With a credential" asks for the passcode and a validity each time it is turned on: days, hours and minutes in three cells (at most 365, 23 and 59, together a minute to a year, a wrong cell framed red), or the "Does not expire" switch (the cells fade). While "With a credential" is on, "Through the desktop app" is greyed and the door is closed: there is one command-line path at any time.
- **Credential**: turning "With a credential" on writes a credential in the machine folder that only you can read and write; with it the command line writes the sealed ledger and anchor queue directly, taking no passcode and no `--key`. Turning the switch off removes it; its expiry removes it with a line saying so; a new master key makes it worthless, turns the switch off and says so; a changed passcode leaves it working; a credential failure counts no passcode try.
- **Taking turns with the lock**: while "With a credential" is on, the desktop takes the data folder's writer lock only for each write and lets it go after, reading things again first if the command line wrote; a desktop write that meets the command line writing is not done and says so, with a key to the switches. The command line meeting the desktop writing answers `E_HOME_HELD`; a data folder whose writer mark names another machine answers `E_HOME_OTHER_MACHINE`.
- **The folder after adoption**: once a plain ledger the command line made is taken in by the desktop ("Import key", then "Adopt in place"), writing its original folder answers `E_ADOPTED` and the folder is never touched; the machine folder keeps only a blind list (the SHA-256 of a random salt followed by the root entry id), never a ledger name, path or entry id.
- **`retract`** writes a sealed ledger with the credential like the other entry-writing verbs; `init` is not taken there.
- New refusal reasons: `E_CREDENTIAL_MISSING`, `E_CREDENTIAL_EXPIRED`, `E_CREDENTIAL_SHAPE`, `E_HOME_HELD`, `E_HOME_OTHER_MACHINE`, `E_ADOPTED`.
- **Handing the ledger over is done on the desktop by hand**: `succeed --home` always answers `E_ON_DESKTOP` and is not handed to the desktop.

### Command-line reading, record kits and handoffs

- **The credential opens for reading too**: while "With a credential" is on, `audit`, `check-grant`, `chain-check`, `depth`, `show --entry` and `kit-export` read the ledger in a desktop data folder with the same credential, refused for the same reasons as a write; `check-grant` so reads the issuer's whole ledger and can say whether a grant was revoked. `kit-export` from such a data folder takes the chosen records' originals and the "where it is anchored" line as the desktop does; `scan --ledger` takes its basis from that data folder's settings.
- **`kit-verify`**: the command line verifies a record kit record by record (is each original the one recorded, is it anchored), by the desktop's "Verify record" judge.
- **A record kit is one file**: the desktop and the command line export one `.zkit` file by default (the grant file's format), written and read item by item, with no 64 MiB limit any more; export a folder to publish at an address (the desktop's "Export as a folder", the command line's `--as folder`). Verifying takes a file or a folder.
- **The command line does not anchor again what the chain holds**: `anchor --form registry` asks the registry first whether this key already anchored those hashes, and answers `E_ON_CHAIN` and sends nothing when one is; used remotely through an agent, what this machine anchored is not paid for twice.
- **One place for originals**: a file the command line writes into a desktop data folder with `history --file` and the credential is recorded in the same index of signed files as the desktop's, so an exported record kit carries the original.
- **The idle desktop looks at the disk every second**: while "With a credential" is on and the desktop is unlocked, it wakes once a second to look at the disk, so what the command line writes shows without waiting for the mouse or the next timer.
- **Handing a ledger over**: `hand-over` writes the whole ledger into a handoff file and this place stops writing it; `take-over` takes a handoff as a follow-on only and this place writes again. A remote machine's command-line ledger and this machine's desktop can pass a ledger back and forth, one place writing at any time; this machine's side uses the credential, the desktop locked or not. New refusals `E_HANDED_OFF`, `E_HANDOFF`, `E_RECORDS`.

### Command-line anchoring and the Settings "Command line" page

- **Sending the queue with the credential**: while "With a credential" is on, `anchor --ledger <the ledger folder in a desktop data folder>` sends that data folder's pending queue with the credential, the desktop open or not: the chain, registry and nodes come from that data folder's settings, the proxy from this machine's, and the key is the one the desktop's key store keeps for that identity and role; `--key`, `--key-file`, `--endpoint`, `--form`, `--registry`, `--hash`, `--calldata` and `--proxy` are not taken (misuse, exit 2), `--wait-secs` is (90 seconds without it). With "Putting on chain from the command line" at "Send automatically" it sends everything the queue can send, waits for the receipt and settles it (off the queue, block recorded); at "Queue only" it sends nothing and answers `E_QUEUED`, exit 3 (as through the desktop). With nothing to send but a batch in flight (a sender stopped half way), it asks about that batch by its hash; with neither, it answers `E_SEND_REFUSED` with `token` `QUEUE_EMPTY`. The answers have the shape of the way through the desktop (included, `E_TX_STATUS`, `E_TX_NOT_YET`, `E_UNREACHABLE` with the transaction, `E_TX_VOID`, `E_ON_CHAIN`, `E_SEND_REFUSED`); a resend at a higher fee is pressed on the desktop only.
- **One sender, judged alike on three roads**: the desktop's pending queue, `anchor --home` through the desktop and `anchor --ledger` with the credential send through one sender. Before signing it asks the chain whether this key already anchored any of these hashes, and sends nothing when one is there (the desktop says "Some records in this batch are already on chain; nothing was sent this time.", code `ON_CHAIN`; the command line answers `E_ON_CHAIN`). A batch is recorded in the queue as submitted (with its transaction hash and nonce) once signed and before it is broadcast, so a sender stopped half way asks about it by its hash when it starts again and never signs it again.
- **A batch no node holds, and entries already on chain: one rule on every road**: a batch in flight that no node's pool holds any more is judged by the sending account's nonce on chain, by the rule the direct `anchor` reruns by: its nonce used by another transaction, it lapses and its entries go back to the queue (`E_TX_VOID`); still unused, the desktop offers "Send again at the price now" on the ledger's status line for you to press, and `anchor --ledger` at "Send automatically" signs that batch again as recorded at its own nonce and sends it, answering as a send does, while "Queue only" sends nothing (`E_TX_NOT_YET`); at most one transaction at that nonce is ever included. A batch some of whose entries the chain already holds still sends nothing this time (`E_ON_CHAIN`); those entries then leave the queue, recorded as on chain, by the ledger check's own judgement (what every node reads alike), so the next run sends the rest; one node saying so moves none.
- **The writer lock while sending**: readying a batch and signing and sending it hold the data folder's writer lock; the receipt wait holds none, so the other side (the desktop or the command line) may write and send the rest of the queue meanwhile, leaving the batch in flight alone; settling takes the lock again, reads the queue anew and changes only the entries still awaiting that batch. When the command line cannot take the lock back within sixty seconds it answers `E_HOME_HELD` and the batch stays in flight.
- **Three write gates, asked alike before a send and a write with the credential**: a data folder under its read-only mark (an imported identity whose ledger is not fetched yet, `LEDGER_NOT_FETCHED`; the chain holding anchors the ledger lacks, `NEWER_ELSEWHERE`), a ledger whose own entries break its chain (`BROKEN`), a ledger handed off (`HANDED_OFF`): a send answers `E_SEND_REFUSED` with that code, a write with the credential `E_READ_ONLY` with that code in `token` (a ledger handed off still answers `E_HANDED_OFF`); not one byte is written and nothing is sent.
- **A handover passes the write gates too**: `hand-over` of a desktop data folder with the credential first passes the first two gates, as a send and a write do: under the read-only mark, or with a ledger that broke its chain, it answers `E_READ_ONLY` (that code in `token`, exit 1), writes no handoff file and does not record the ledger as handed off; a ledger already handed off is handed over again as before, the same handoff file.
- **`anchor --home` refusals**: a refusal before anything went out is `E_SEND_REFUSED` (`token` and `detail` as before; exit 4 for the network family, 1 otherwise), in place of 0.1.2's one name for every desktop refusal; the chain already holding the anchors is `E_ON_CHAIN` (with `names`, `tx`, `blockNumber`). Other verbs the desktop refuses still answered that one name.
- New refusal reasons: `E_SEND_REFUSED`, `E_READ_ONLY`.
- **The Settings "Command line" page**: the settings home lists eight sections instead of seven, "Command line" (Terminal and AI agent automation) coming after "Local data" and before "About", in three groups: "Terminal" holds "Enable the zikaron command" (in 0.1.2 under Settings > Local data, named "Enable command line"); "Automation level" holds "Through the desktop app" and "With a credential"; "Anchoring" holds "Putting on chain from the command line" (in 0.1.2 under Settings > Network), its line saying both ways follow it, through the desktop app and with a credential. Each keeps its behaviour and where it is kept. The card that turns "With a credential" on says that while putting on chain from the command line sends automatically, the command line can spend this identity's gas. The messages for a credential in trouble, and for meeting the command line writing, point to Settings > Command line.

### Local data

- **Machine settings in two files**: `machine.json` holds only the language and the appearance (the passcode gate needs them); auto-lock, proxy, network, the command line's switches, the data folders used and the whole-machine backup record are in the encrypted machine settings, read once unlocked. Other settings an earlier version kept in `machine.json` are not read and go at the next save.
- **A write cut short no longer jams the ledger**: a temporary file left when a write (changing the master key, adopting) failed or lost power midway no longer makes a strict read refuse the whole ledger; a write that does not land removes its temporary file, and the writer sweeps leftovers when it opens the data folder.
- **Entry files are yours alone**: a ledger's entry files (a plain ledger the command line made included) are readable and writable by you alone from the moment they exist, no longer by the system's default permissions.
- **Adoption takes one whole ledger**: "Adopt in place" (the same in Settings > Local data's advanced options and in the first-run wizard) takes entries holding exactly one root entry (the "Create the ledger" entry); entries with none (some of a ledger's files without its first entry, say) or with two are refused whole before anything is written, saying there must be exactly one, with choosing the ledger's whole folder or a ledger mirror as the next step. A home that already has its own ledger takes only that same ledger (what it holds is skipped); another ledger is refused whole and nothing is written, the next step saying to start over as "Upgrading from an earlier version" in the manual says and click "Adopt existing ledger folder" at the wizard's "Create the ledger" step.
- **Every backup failure is recorded**: a whole-machine backup failing at any step (making the folder, collecting, encrypting, writing, reading back) counts as the last one failed, and the backup light stays at "last failed" until a backup succeeds; before, only a failed read-back counted.

### Proxy

- **Following the system runs its configuration script**: when the system names an automatic configuration script (PAC), connections go as it says, then the proxies typed in. The app fetches the script itself (never through a proxy; over `https` from anywhere, over `http` only from this machine, a literal loopback address or `localhost`; a `file:` script is not read; redirects are followed, each hop held to the same two), and runs it in an isolated JavaScript engine (QuickJS): only the standard PAC functions, no network, files, modules or timers, at most 2 seconds and 8 MiB a run; name lookups the script asks for are answered outside it, at most 1 second each. The ways the script names are tried in turn until one connects; `SOCKS` tries SOCKS5, then SOCKS4. A script that cannot be fetched, run or read leaves the way it would go without one (the proxies typed in, or straight), and the settings page's "New connections now" line says the script was not used and why.
- **Following the system: three things to note**:
  - The system's automatic discovery ("automatically detect settings") is not read: `wpad` is never looked for by name, and a system with only that switched on counts as nothing set (straight), so no network the machine joins can hand it a script.
  - A configuration script on another machine over `http` is neither fetched nor run (nor is one a redirect points to on the way), and the way goes without it (`PAC_REMOTE_HTTP`), so nobody on the network can hand in a script; the settings page suggests an `https` address or a custom proxy. Where a company or local network serves its script over remote `http`, enter the proxy as a custom proxy.
  - The command line reads the terminal's proxy variables first: with `--proxy system` (the default), `https_proxy`, `http_proxy`, `all_proxy` and `no_proxy` (either case) are followed when any proxy among them is set, the same on macOS, Windows and Linux, and only when none is set are the system's proxy settings read; a proxy set in the terminal and not in the system is followed by the command line. The desktop is unchanged.
- **Reading each system**: Windows is read as the system answers the current settings (the script, the proxy list and its exceptions), the machine's when it sets one for every user; every way of writing the proxy list is read (no scheme, `http://`, one per protocol, `socks=` alone). Linux reads the desktop's stored settings first (KDE's `kioslaverc`; GNOME, Cinnamon and MATE's GSettings, from the dconf database or the keyfile, running no program), then the environment. macOS is read from the network configuration, the script included.
- **Proxies that ask who you are**: HTTP Basic for an HTTP proxy, user name and password for SOCKS5; a custom proxy takes them in its user name and password cells, the command line's `--proxy` as `user:password@`; credentials in the environment, the system settings and a script's answer are used too. The password is kept in the encrypted machine settings, wiped once handed to the proxy, and never shown again: the settings page says "Password set".
- **HTTPS proxies and SOCKS4**: a custom proxy may be `https://` (TLS to the proxy and TLS to the node, each certificate checked) or `socks4://` (a user name only); host names are always left to the proxy to resolve.
- **A custom proxy leaves local networks alone**: private (`10/8`, `172.16/12`, `192.168/16`), link-local (`169.254/16`, `fe80::/10`), this machine and `.local` nodes always go straight.
- **The custom proxy in cells**: type (HTTP, HTTPS, SOCKS5, SOCKS4), host, port, user name and password each in a cell, typed as they are (no hand-written `%40` or `%3A`); the port takes 1 to 65535, a user name or password at most 255 bytes, a password needs a user name, and a wrong cell is framed red with its reason while "Save" waits; SOCKS4 has a user ID cell only. A whole proxy address may go into the host cell: one pasted whole is split into the cells at once, one typed or put in piece by piece once the host cell is left, never mid-way; a user name or password the address does not carry stays as filled. A saved password goes only with the very proxy it was given to: with the type, host, port and user name unchanged and the password cell left empty, it is used as before; change any of them and it does not go along, so enter it again.
- The command line's `--proxy` takes the same kinds of proxy, written as before (one proxy address).
- **A proxy that fails is named**: when the leg to the proxy cannot be opened or is refused, the message says the proxy cannot be reached (`PROXY_UNREACHABLE`) and points at the proxy setting, not at the node.
- **A proxy that asks for credentials says so**: a proxy asking for a user name and password when none were given (HTTP 407, SOCKS5 asking for them, SOCKS4 not taking the user ID) is "The proxy asks for a user name and password" (`PROXY_CREDENTIALS_MISSING`); one refusing those given is "The proxy refused the user name and password" (`PROXY_CREDENTIALS_REFUSED`); the next step points at the custom proxy's user name and password, no longer telling someone already following the system to go back to it. The command line answers `E_UNREACHABLE` with the same `token`, and says how `--proxy` carries credentials.
- **A script not used is said when the connection fails**: when the configuration script was not used (not fetched, not run, not read, or on remote `http`) and the way taken without it does not connect either, the failure's next step says the script's trouble and the way out, such as "Proxy script is on remote http; not used. Set a custom proxy." or "Can't fetch the proxy script. Start your proxy app, or set a custom proxy."; the command line says it on its error line, with `--proxy` as the way out; nothing is said when the connection is made. The reason is named: `PAC_UNFETCHED`, `PAC_SCHEME`, `PAC_REMOTE_HTTP`, `PAC_TOO_LARGE`, `PAC_FAILED`, `PAC_TIMEOUT`, `PAC_MEMORY`, `PAC_NO_FUNCTION`, `PAC_ANSWER`.

### Network and anchoring

- **The gas estimate takes the largest across nodes**: when nodes estimate different amounts of gas, the largest is taken (a higher gas limit costs nothing extra; above 200,000 it is still refused), no longer "Nodes returned different results"; anchoring through Sepolia's preset nodes is no longer refused for it.
- **A slow HTTPS node is cut at the deadline**: an HTTPS node (or proxy) answering a byte at a time, dragging out the handshake or no longer taking data is cut when the request's deadline comes, no longer holding the page until it stops.
- A gas estimate from the nodes that does not read as a number (all of them answering empty included), or a chain height or latest block time that does not read, is "Cannot parse data returned by the chain." (`CHAIN_SHAPE`), no longer that the node cannot be reached.

### Identity and passcode

- **Actions that ask for the passcode again only check it**: showing the recovery phrase, exporting a key file, deleting an identity and the other actions that ask for the passcode again check it in the background and open nothing; if the app locks while it is being checked, the action is not done and the app stays locked (before, the action went ahead and the app came back unlocked).
- **Creating, importing or switching an identity keeps your role**: you stay in the role in use (Recorder or User) when the identity has it, else land in the role it has; before, it was always the Recorder.
- **A recovery-phrase primary identity can recover the passcode with a key file too**: a forgotten passcode can be reset with a key file exported from either role of the primary identity and its password, as well as with the recovery phrase ("Recover with a key file" on the recovery page).

### Interface

- **"Back" in the first-run wizard**: "Back" on the page checking the recovery words returns to the same twelve words (the three check cells emptied), and only from a step's first page to the step before; before, it went back to the passcode step, and "Next" then returned to the check, so the words could only be dropped and started over.
- **A way out of the first-run wizard**: once this machine has a passcode and an identity, "Exit setup" is at the bottom left of the wizard's sidebar (Esc does the same; the language switch is just above it); on the first start it appears as soon as both are set, and the same after a restart; before, the first start had none and could only go on through the wizard. Leaving at "Create the ledger" keeps the identity and creates no ledger, and the wizard stops at that step again at the next start.
- **Adopting a ledger in the wizard**: at the first-run wizard's "Create the ledger" step, "Adopt existing ledger folder" stands beside "Create the ledger" (while this data folder has no ledger) and opens a card of the same name: choose a ledger folder, or a mirror "Export ledger mirror" wrote, under "Ledger folder" and press "Adopt in place". It is the same adoption as in Settings > Local data's advanced options: the entries are checked one by one and sealed into this data folder, the folder itself is not changed, and refusals are worded the same. Once adopted, this data folder has its root entry and the step is done just as after creating the ledger; adding gas comes next.
- **Set up a ledger from the Ledger page**: when a Recorder has no ledger here yet, a blue "Create the ledger" is under the Ledger page's table (the same key as on the sublicense page); it opens the wizard at that step; before, the page showed an empty table only.
- The payment QR code on the first-run wizard's "Add gas" step carries the chosen network's chain ID (EIP-681), so a wallet set to another network asks to switch instead of paying there; with no chain ID known, no code is shown.
- Dropdowns, menus and the date picker open within their page and no longer lie over the sidebar.
- A passcode field covered by another page or card no longer takes keys or the focus: with "Restore from backup" open over the passcode gate, say, what you type no longer goes into the hidden passcode field beneath.
- The sidebar's "Last synced" carries the date once past midnight, no longer showing yesterday's time as if it were today's.
- The Ledger page's "Pending" filter is now "Unconfirmed": it lists every entry the chain has not yet confirmed, wider than the queue-based "Pending" on the Records page, so the two no longer share a word.
- **Drop zone titles**: the drop zone on the home page and the one at the top of the Records page are both titled "Drop files to record them"; "New record" stays the card's title and the words over the window while a file is dragged onto it.
- **Buttons without three dots**: buttons and menu items no longer end in "…" (such as "Export ledger mirror", "Edit nodes", "Choose a file", "New identity"); status lines such as "Syncing…" and input hints such as "Paste an address 0x…" keep theirs.
- **"Deleted locally" on the ledger check card**: "Not on chain yet" is judged as the pending queue and Alerts judge it, so an entry deleted before it was made public and its deletion entry (the pair deleted locally) are not counted there; they get a line of their own, "Deleted locally", in grey and never a warning.
- **The first row under a table's head**: in a table with a head, the hovered or selected first row's background keeps its top corners square against the line under the head, no longer leaving two notches below it.
- **Hints in line with a key**: a hint or status line on the same row as a key (a mark and a few words with a button at the row's end, say) sits on the key's middle line, no longer hanging half a row low.
- **A scroll area inside a page no longer runs the page on**: an area that scrolls inside a page (the grant code field of the User's home "Verify a grant" card, the "Choose entries" card's list, the third-party licence texts in About, the list of a card for choosing one item, a card's body) keeps the mouse wheel while the pointer is over it, so the page around it no longer scrolls on once the area reaches its end; an area showing all it holds, with nothing more to scroll, lets the wheel scroll the page.
- **"File not found." on unlocking after a restart**: started again after it did not quit normally (forced to quit, or crashed), the app sometimes said "File not found." the moment it was unlocked, naming the command line's door file in the machine folder. The count met that file just as it was removed and made again; a file that comes and goes in the machine folder or a data folder (the door's file, a write's temporary file) is now taken as not there while files are counted or measured, not as an error.
- The English interface names a single record "Entry" instead of "Entries" (the column heads of the record and grant tables, the record and grant details, the row names on the delete and issue cards).
- A message's keys and icon stay on its first line, no longer moving when the details open.
- **Daylight time is counted**: on Windows, times shown in the system zone follow each year's own daylight rule, no longer an hour off in summer, and where the zone changed its rule, older entries show by that year's rule; with `TZ` set to one POSIX rule, daylight time is counted too.

### Other

- The first-run wizard's "中文" | "English" in its left column switches the interface language from the first step on, kept on this machine (before, it could not change without a data folder); the passcode gate no longer switches the language.
- Waiting for a receipt, a node a few blocks behind the others no longer ends the wait early; it runs to its end. When a send through the desktop answers "not in a block yet", `count` is the seconds actually waited.
- A new message waits for the last one to fade out instead of lying over it; full-window pages (the passcode gate, recovery, first run) keep their content clear of the scroll bar; the validity's three cells centre their numbers.
- **The open desktop follows what the command line writes**: once a second the desktop looks at the ledger on disk, and entries the command line wrote alone show at once in the ledger, the pending count, the home cards and the local data page's summary; with "auto anchor" on, the send card opens for them as after a record of the desktop's own.
- **The pending queue follows the ledger and the chain**: entries a self-audit finds on chain that still wait in the queue unsent (the command line anchored them itself, say) leave it, recorded as anchored, and are never sent again; entries the chain does not hold that are not queued (an adopted ledger's, say) join it after the next self-audit.
- The message after a record names the sequence number actually written (no longer one short when the command line wrote meanwhile).
- While "With a credential" is on, a command with `--home` answers `E_DESKTOP` with `detail` `ALONE` (write without `--home`), no longer that the desktop is locked or not open.
- `anchor --home` through the desktop answers from the run that request started alone: a batch broadcast before the desktop locks, with its receipt wait not begun, is `E_TX_NOT_YET` (with its `tx`, `count` 0), no longer taken as a lost result; an estimate made while the chain, registry or node settings changed is refused by name (`E_SEND_REFUSED`, `token` `GAS_NOT_ESTIMATED`).
- When the command line refuses an entry, the part of the stderr line naming the flags that give it follows the system's language (before, it was Chinese only).
- The verification note a record kit carries for whoever receives it (`files/verify.md`) is written in Chinese and in English, the two sections giving the same steps and the same counts of entries, files and proofs (before, it was Chinese only).
- When a node refuses, cannot be reached, runs out of time, answers out of shape, sits behind a proxy asking for credentials, or a scan cannot finish, the evidence (the desktop's error details, the command line's `detail`) no longer carries a fixed Chinese sentence: it gives the method, the node, a code and numbers, and the node's or the transport's own words, while the words for people follow the interface's or the system's language; when a scan window cannot be read at the span a node takes, each side says in its own words what to do (move the start block forward, or use another node). The block range a node says it takes is read from its own words only.
- A release carries no path of the machine that built it: the proxy script engine's C sources (QuickJS) are built without assertions, as its own release builds are, so on Linux they no longer embed the build directory's full path.

## 0.1.2

This release reworks how the app talks to nodes (proxies, rate limits, comparing several nodes), lets the command line write and put records on chain through the running desktop app, adds resending a stuck batch with higher fees, and moves local data to a new version of its encrypted format. The ledger law and the record kit format (zikaron/1) are unchanged: ledgers, record kits and data folders written by 0.1.1 read and write as before in 0.1.2. Encrypted local files written by 0.1.2 cannot be read by 0.1.1, so do not open the same data with 0.1.1 after upgrading.

### Network and nodes

- **Proxy**: Settings > Network has a new "Proxy" setting: System (the default), Off, or Custom proxy (`http://` or `socks5://`). Nodes on this machine are never reached through a proxy. The manual's "Network" section covers VPNs.
- **Steadier connections**: when a node's address resolves to several IP addresses, each is tried; every request has one overall deadline; a chain read cut off mid-connection is asked once more (a transaction is never sent twice); a rate-limited node is asked again after waits from one table; one request goes to every node at the same time.
- **Comparing nodes by what each request needs**: each kind of request compares only the facts its result depends on; the chain head is the lowest of the nodes', and a node too far behind is named; nodes serving another chain are left out.
- **Keys in node addresses stay private**: an access key inside a node address never appears in any message, detail or log, whatever the address's form (IPv6, no port given, the key in the path).
- **The main network's registry is checked when saved**: a registry you enter by hand whose code is not the build ZIKARON pins is not saved.
- IPv6 node addresses can be written in brackets (for example `http://[::1]:8545`).
- Every request's `User-Agent` names the product only.

### Putting records on chain

- **Resend with higher fees**: when a batch sits in the nodes' pools without being included, "Resend with higher fees" signs it again at the same nonce at the price now; the old and the new transaction are both watched and the first included counts. A batch is resent at most three times.
- **When no node holds a batch**: if its nonce is still unused, "Send again at the price now" sends it again; if another transaction used its nonce, the batch lapses and its entries go back to the queue. 0.1.1 kept waiting for a receipt forever.
- **The tip is read correctly**: 0.1.1 always read the tip as its 1 gwei cap; the tip the chain actually paid is read now.
- **The balance check before sending** asks every node at the lowest block they have all reached and compares them; a node that gives no answer is never read as zero.
- **The confirmation card says when fees fall back**: when the base fee cannot be read and the fallback is used, the card says so.
- **The command line tells two refusals apart**: a node that refuses the gas estimate because the transaction would fail (`E_GAS_REFUSED`), and one that refuses for its own reasons such as a rate limit (`E_UNREACHABLE`).

### Command line

- **Writing and putting on chain through the desktop**: with `--home <data folder>`, eleven writing verbs (`adopt` among them) are done by the running desktop app, the entry shows in its window at once, and the command line holds no key. `anchor` through the desktop follows "Putting on chain from the command line" in Settings > Network: send automatically, or queue only and wait for you to send from the desktop.
- **Enable command line**: a new switch in Settings > Local data makes `zikaron` available in any terminal (a link in `/usr/local/bin` on macOS and in `~/.local/bin` on Linux, this user's `PATH` on Windows).
- **Adopting anchor proofs judges a co-signature whole**: a co-signature with only one of its two halves is refused, on the page and on the command line alike.
- **A rerun never pays twice**: without `--home`, `anchor` records the hashes it signed; when the same command runs again it asks by hash first, answers an included transaction as included and signs no new nonce, and answers `E_TX_VOID` when what it sent lapsed.
- **`zikaron contract`** prints the command line's own contract (verbs, flags, exit codes, refusal reasons), made from the same tables in the code.
- A usage error no longer echoes the value you typed (for example a mistyped private key); it names only the flag and where it went wrong.
- Messages on standard error follow the system language, Chinese or English.
- New `--key-file` reads the private key from a file; key files derived with pbkdf2 are accepted too.
- `anchor --form registry` without `--registry` is a usage error (exit 2) before any node is asked.

### Local data

- **A new version of the encrypted format**: the whole file header is authenticated, and file names and the part of each header that says which file it is are computed with this machine's key, so someone holding the disk cannot tell from entry or grant numbers what this machine keeps. Older files are read, only the new version is written, and nothing is migrated in bulk.
- **Files that cannot be read are never overwritten**: a file written by a newer version or damaged is left as it is and named with one of six reasons; settings a newer version wrote are carried back as they are.
- **One writer per data folder across machines**: when a data folder on a synced or removable drive is open on two machines, the later one is read-only and can take over with "Write from this machine"; a writer mark that cannot be read leaves the data read-only and the mark untouched.
- **A data folder from elsewhere is refused before it opens**: one that belongs to another identity or another machine is refused without writing a byte.
- **Entries land on FAT and exFAT volumes** (0.1.1 failed on every entry there).
- **Whole-machine backups** carry the read-only network list; the backup lamp has four colours (up to date, entries added since, never backed up, last backup failed), and a failed backup is named under Alerts.
- **A backup never replaces a file**: when the name chosen for a backup is already taken, the next free number is used.
- **Saving on Windows waits out a busy file**: when another program (a virus scanner, for example) holds a file for a moment, the save tries again for up to a second instead of failing with "no permission".
- **Programs the app starts never hold its lock**: on macOS and Linux, a program started from the app no longer keeps the data folder locked after the app quits.
- A broken key file, or one with parameters out of bounds, is refused before any key derivation runs, so it cannot tie up the machine.
- Recovery words that were shown are wiped from memory on hide, lock and quit; a passcode is wiped as soon as it has been handed on.

### Interface

- File dialogs no longer freeze the window.
- Switching identity uses the identity menu again, with its title and the blue frame on the identity in use.
- The first layer of the English interface no longer carries Chinese node messages; what each node said is in folds such as "What each said".
- English in toasts and key-value tables wraps between words.
- The "Third-party licences" list scrolls smoothly and fills its frame.
- Long type labels are shortened with the full text on hover; the English for "存证" is now Record.
- Wording across the settings pages is shorter.

### Fixes

- A batch that no node held stayed waiting for its receipt forever.
- How far a backup is behind counts the entries added since the backup; 0.1.1 could show an old backup as current after a data folder was deleted and recording went on.
- Importing an identity that is already here answers by name (already on this machine, or the name is taken).
- A chain height a node returns in the wrong shape is refused by name, never read as 0.
- A record place given on more than one line is refused by name instead of reading only the first line.
- A grant code's shape is checked first, so a half-pasted code no longer says the root cannot be reached.
- A strict ledger read names a zero-byte entry file instead of skipping it.
- A grant file's length header is read in one spelling only.
- Closing a panel or overlay no longer flashes its text in the placeholder colour while it fades.
- Quitting no longer waits for network reads to finish: on every system an exchange in flight is cut within a quarter of a second.
- After the app quits, the command line with `--home` is told at once that the app is not running; on Windows it could be left waiting on a channel the app had already closed.
- A grant code pasted from a messenger or an email with line breaks, spaces or invisible marks (zero-width characters, a byte-order mark) is read as the code itself.

### Known limitations

- The Windows and Linux builds are built and tested automatically but have not yet been tried widely on real machines; please report problems on GitHub.
- When a data folder's writer mark cannot be read, the pop-up messages use general wording; the bar at the top of the page says what actually happened.

## 0.1.1

This version adds Windows and Linux clients; the preset networks grow to four and each identity uses its own network; the gas fee is worked out from the chain; reading other people's material can read several chains at once; slow operations in the window run in the background. The ledger law and the record kit format (zikaron/1) are unchanged: ledgers, record kits and data folders written by 0.1.0 are read and written by 0.1.1 as before.

### Platforms

- **Windows**: Windows 10 and 11 on x86_64, as a zip: unpack and run; the programs carry their own runtime. Machine data lives in `%LOCALAPPDATA%\ZIKARON\` by default. The programs are not signed; see section 2 of the manual for installing and the first start.
- **Linux**: `.deb` and AppImage for x86_64, needing glibc 2.31 or later (Ubuntu 20.04, Debian 11 and later).
- Every package carries the third-party licences; they are also under "About" in the app.

### Networks

- **Four preset networks**: Ethereum mainnet, Sepolia testnet, Arbitrum One, OP Mainnet. The registry contract has the same address and the same build on the three production networks.
- **Each identity uses its own network**: pick the network when you create or import an identity; identities on one machine may be on different chains. Nodes, chain id and contract filled in by hand belong to the identity that filled them in and do not change when the preset table does. A 0.1.0 identity is given this machine's former network once, on upgrade.
- **New mainnet preset nodes**: `rpc.flashbots.net`, preset in 0.1.0, keeps only the last ten to twenty thousand blocks of logs, so syncing reported "Nodes returned different results.". When a data folder opens with the 0.1.0 pair of nodes unchanged, they are replaced with the new pair; edited ones are left alone.
- **Read-only networks**: Settings > Network can add any number of read-only networks, used only to check others' material and never to send transactions. Before one is read, the code fingerprint of its registry contract is checked; on a mismatch it is not read.
- **Reading others' material reads several chains**: Verify record, Others' ledger, Due diligence and Verify grant read the main network and every read-only network, and say chain by chain whether it was read. A chain that was not read is marked "Chain not read", never taken as absent.
- **Verifying offers to add a network**: when a record kit names a network you have not added, the kit is still checked but its anchors are not; the page names the chain, and "Add" takes the chain id, registry contract and start block to Settings.

### Anchoring and fees

- **The gas fee comes from the chain**: the cap is (base fee × 2 + tip) × gas limit. The tip is the median of the last 20 blocks' paid tips, at most 1 gwei. 0.1.0 used fixed values.
- **The gas limit follows the estimate**: the node's estimate × 1.5 (rounded up), at most 200,000; an estimate above 200,000 is refused and nothing is sent. 0.1.0 always carried 200,000, so its balance threshold and the cap on the confirm card were about ten times too high. The balance check before sending, the cap on the confirm card and the transaction sent use the same number.
- **The estimate is made afresh every time**: every time the confirm card opens; changing the node, the network or the data folder voids it. 0.1.0 reused the last estimate and, after switching chains, could send with another chain's figure.
- **Amounts in significant digits**: small amounts no longer show as `0.0000 ETH`; caps round up, balances round down.
- **The receipt is awaited until the deadline**: after sending, the receipt is asked for until confirmed or timed out; a node briefly unreachable is not a failure.
- **The command line estimates before anchoring too**: if the node says the transaction would fail, or the estimate is above 200,000, nothing is sent and the refusal is `E_GAS_REFUSED` (exit 1). The 0.1.0 command line did not estimate and broadcast transactions that would fail.

### Syncing and reading the chain

- **Only the logs that matter are asked for**: queries carry the senders this machine cares about instead of pulling back everyone's records from the registry contract, so syncing no longer slows down as the chain's record count grows.
- **A refused query is asked again**: when a node refuses a query it is asked again as it was; only after three refusals is the range split by the limit the node gave. A limit written with thousands separators is understood.
- **What has been checked is not asked again**: records several nodes agreed on are kept on this machine and not asked for again; new records are asked for; a replaced block is asked again. Settings > Local data > Advanced options can recheck everything.
- **Nodes are compared only on the fields a verdict uses**: differences in unrelated fields are no longer a disagreement. With the two preset nodes, 0.1.0's self-check sometimes reported a disagreement, and importing on-chain records could be refused because of it.

### The window

- **Slow work runs in the background**: estimating gas (the primary key says "Estimating"), sending ("Sending"), fingerprinting a file, recording with a file ("Recording"), changing the data folder ("Moving"; meanwhile that data can be read but not written). The window no longer freezes.
- **Pickers with search**: "Choose a record" and "Recent addresses" in New grant, the address book, the target entry of a note, "Choose entries" when exporting a record kit, and switching identity open as floating cards with a search field.
- **Filter by date**: Records, Ledger, Grants and My grants can be filtered by on-chain date, picked from a calendar.
- **Verify pages**: both the Recorder and the User have Verify grant, Verify record and Others' ledger.
- **Grant cards** show when the grant went on chain.
- **The network page** shows only the network's name on its top line.
- **Chinese text on Windows** follows the system and uses Microsoft YaHei UI, with a real bold for titles; when it is not there, the embedded Noto Sans SC is used.
- **Hide entries deleted on this machine**: a new switch in Settings > Local data; when on, the Records and Ledger lists leave out entries deleted before they went on chain, which stay on this machine only; entries deleted after going on chain are still listed. Display only, off by default.

### Record kits and verification

- **A record kit says where it is anchored**: on export, a line `anchored-on: eip155:<chain id> · registry <contract> · from <start block>` is added at the end of the note.
- **Verification results are written down**: each record kit verified leaves a result file under `kits/verified/` (format `zikaron.kit-verification/1`) naming only the chains actually read, for other apps to read.

### Command line

- `--endpoint` accepts `https://` and checks the certificate.
- Writes are audited offline first: a write that would break the ledger is refused with `E_WOULD_BREAK`, and not a byte is written.
- `history` gains `--file`, recording a file by the same convention as the app; when the content does not qualify, standard error gets one more line saying why.
- `check-grant` reads `.zkgrant` grant files exported by the app; `--ledger` can point at a ledger mirror folder or a record kit.
- `audit --out` saves a copy of this audit's input.
- Exit codes, refusal reasons and what standard error says are set out in the repository's `CLI-SCHEMA.md`.

### Fixes

- Imported identities (recovery phrase, private key, key file) could not create a ledger. Now a ledger checked against the chain can be written, wherever it came from.
- Importing a private key as the primary identity at first start now requires exporting a key file at the same time, so it can be recovered later.
- A damaged key store no longer sends you into the first-start wizard; it says "The key store cannot be read", with the reason and the file's path.
- After a key change on the command line the old key can no longer write; with two roots in a ledger and no `--root`, writes are refused.
- "Change data folder…" accepts only an existing data folder or an empty folder, and no place inside the current one (0.1.0 copied the folder into itself, layer by layer).
- "Copy grant code" on a sublicense carries the whole chain up to the root; the issuer's note is kept on the last hop only.
- "Import grants folder…" checks the files one by one; a bad one does not hold up the rest.
- Exporting a record kit with an entry that is not in the ledger is an error instead of being skipped quietly.
- A passcode longer than the field can take is refused instead of cut short.
- Restoring a whole-machine backup checks every member's file name and refuses any that climbs out of its folder.

### Known limitations

- When anchoring from the command line, any node refusal of the estimate is reported as the transaction would fail, without telling rate limits and the like apart; nothing is sent, and the node's own words are in `detail`.
- When the base fee cannot be read and the fallback fee is used, the confirm card does not say it is the fallback.
- With only one node configured, logs and receipts are not cross-checked against each other; two or more nodes are not affected.
- The official OP Mainnet node sometimes answers that the range is limited; asking again usually gets through.
- The Windows and Linux clients have passed automated builds and tests but have not yet been tried widely on real machines; please report problems on GitHub.

## 0.1.0

First release: macOS (Apple silicon).
