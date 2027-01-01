# web: the web client's core

A workspace of its own beside the product's crates. It takes the crates that touch no disk and no socket
(`zikaron-vault`, `zikaron-ledger`, `zikaron-webread`, `zikaron-webunlock`) and becomes one WebAssembly module. The
screens (`webui/`) draw what it says and hand it what the visitor does; see `webui/README.md` for that side.

| Path | What it is |
|---|---|
| `zikaron-web/src/web.rs` | the state of one page: steps, turns, what waits to be stored, the chain readings under way |
| `zikaron-web/src/screens.rs` | the screens: making, bringing in, backing up and opening an identity, home, settings |
| `zikaron-web/src/quick.rs` | opening with a face or a fingerprint |
| `zikaron-web/src/who.rs` | the identity kept in the browser: sealed files, keys, ledger, queue, backup |
| `zikaron-web/src/links.rs` | the screens that link accounts and addresses |
| `zikaron-web/src/records.rs` | recording a file, what waits and what stands, the record's kit |
| `zikaron-web/src/verify.rs` | checking a kit or a grant; needs no identity |
| `zikaron-web/src/sends.rs` | what is to be sent: price, balance, one transaction after the other, its receipt |
| `zikaron-web/src/chain.rs` | what is read of the chain: the ledger's records, the face table, the contracts |
| `zikaron-web/src/pay.rs` | the bytes of a transaction, and amounts as text |
| `zikaron-web/src/plan.rs` | what was agreed to and is not written yet |
| `zikaron-web/src/reads.rs` | runs several chain questions at once for one piece of work |
| `zikaron-web/src/keep.rs` | logs once settled, sealed, so that they are not asked for again |
| `zikaron-web/src/shelf.rs` | what the browser keeps, and what is not stored yet |
| `zikaron-web/src/site.rs` | the site's chain and nodes, and what a site asks for |
| `zikaron-web-module` | the module's calls, and nothing else |
| `sample-chain` | the tests' chain as a program, one line in and one line out, for the checks of `webui/`; no part of the module or the package |

## Building and testing

    cargo test --release                                                               (in web/)
    cargo build --release --target wasm32-unknown-unknown -p zikaron-web-module        (in web/)

The second gives `target/wasm32-unknown-unknown/release/zikaron_web_module.wasm`. In the product's own tree
`tools/release` packs it with the screens: `release web <new folder>` builds it and lays it as `core.wasm` beside the
files of `webui/` that a host serves, with `THIRD-PARTY-LICENSES.txt` for the crates in it and `MANIFEST.txt`, one line
`<SHA-256>  <path>` for each. The same sources give the same list. Without the screens it makes nothing and says so.

What a site gives is `site.json`, which is data. It is laid with the rest and is not in the list; the last line of the
list says so. Because nobody can tell from the list that it was changed, a `site.js` or a `site.css` is refused, and so
is a page that asks for a script or a style sheet that is not among the files.

## The module's calls

The page gives one function, `host.random(at, len) -> 0`, which fills that memory, and returns anything else if it could not.

| Call | What it does |
|---|---|
| `room(len) -> at`, `free(at, len)` | memory for something handed in. What is passed to a call below is given up with that call: do not free it |
| `kept(key, len, at, len)`, then `boot()` | hands in everything the browser keeps, one key at a time, then starts |
| `step(name, len, args, len, nowMs) -> n` | one step; `args` is JSON |
| `page(name, len) -> n` | what a screen shows; `-1` for a page nobody knows |
| `longest() -> n` | the most bytes a picked file may have |
| `file(name, len, at, len) -> id` | a file the visitor picked; the next step names it as `{"file": id}` |
| `tick(nowMs) -> n` | the next turn |
| `answer(ticket, came, status, at, len, nowMs) -> n` | a node's answer: `came` 0 with the bytes, 1 too late, 2 cut with the reason |
| `saved(id, took, nowMs) -> n` | whether the browser stored that save |
| `given(id, took, nowMs) -> n` | whether the browser took that file |

The module also exports `memory`, and `__getrandom_custom`, which its random source calls by name and the page does not.

`n` is the length of the JSON answer that starts at `out()`, or `-1`. It is good until the next call; so are the bytes a
turn points at. The memory may have grown, so take a new view of it after each call.

A turn is `{ask, drop, wakeMs, done, save, give}`. `ask` and `drop` are those of the crate `zikaron-webread`. `save` is
`{id, changes: [{key, at, len}]}`, with `at` null for a key to remove: store all of them or none, and answer with
`saved`. `give` is `{id, name, type, at, len}`: hand the file to the visitor and answer with `given`. After a `step`,
call `tick` and go on while `wakeMs` names a time, until `done` is true. Opening a passcode takes a second and stops the
page while it runs, so draw between a step and the tick after it.

Nothing the core says was done was done before the browser stored it.

A file longer than `longest()` is not read: name it in the step as `{"file": {"name": ..., "size": ...}}`, and the page
says how much is taken. `file` holds its bytes for the next step only.

Bytes in a step's `args`, such as `secret`, are an array of numbers.

## Writing and sending

- After an import nothing is written until the ledger was held against the chain. Records on the chain that are not here,
  a chain the ledger wrote on and the site gives no node for, or a home on another chain keep writing shut.
- What the visitor agrees to link is kept as a plan. Each line is signed only when it is its turn and the chain has read
  back the entry that opens the home; its entry, its transaction and the transaction's bytes are stored before it is sent.
- Every transaction is preceded by the same reading of the ledger, by the code of the contracts, the balance and the
  price. No transaction costs more than the visitor was shown: a price above it leads back to the estimate.
- Records go in one transaction, with the beginning of the ledger when that is not on the chain yet; each link is one of
  its own. What only the desktop writes (a change of key, a note, a grant) stays queued, is not sent and is counted apart
  (`desktop` on the home page).
- A page opened again waits for what is out. It sends the same bytes again when no node has them, and never signs another
  transaction with that number while the first may still land.
- The tests put the same answers to this core and to the desktop's reading and compare the table, the records and what is
  missing (`tests/alongside.rs`). They stand on a chain made up in memory (`tests/common/ground.rs`).

## Records and checking

- A picked file is read whole and hashed a part at a time. Up to 512 MB can be recorded, up to 256 MB go into a kit.
  The file stays in the page's memory until it is locked or closed; nothing of it is stored.
- A kit is made only after the ledger was held against the chain. If the chain has records that are not here, no kit is
  given and writing is shut until a backup brings them. A kit asked for by a site leaves the file out unless the visitor
  saves another copy with it.
- Checking judges the package here and asks the nodes when each record was first on the chain. What two places say
  differently, or none says, is `unread`, never "not on the chain"; what one place alone says is marked `single`, the
  time of a block included, and is asked again the next time.
- A grant is judged as the desktop judges it: the six checks, the notices of the revocation contract, the key in office.
  The tests compare each light, the basis and the verdict, and pass kits both ways (`tests/alongside.rs`).

## A new screen

1. Name it in `open` (`screens.rs`): what it shows on arrival, or which screen the visitor is sent to instead.
2. Give it an arm in `act` for its steps. A step that takes time sets a state that says so, then calls `work`; work ends
   in `Go`: done, more work, a save (with what follows when it was stored and when it was not), or a file to hand over.
3. A chain question goes through `look_for`: write it as plain `async` code over a `Look`; several may wait at once
   (`reads::both`, `reads::all`). What comes back late, after another question of the same name or a lock, is dropped.
   Follow it with `aside` where something is to be stored, so that the visitor is not held up.
4. A screen that needs the keys belongs in `KEYED` (`web.rs`); one that writes asks `may_write` first, and one that
   sends a transaction asks `may_send`.
