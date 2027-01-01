# zikaron CLI · for programs

What a program needs to call `zikaron`: verbs, flags, exit codes, refusal reasons and answer keys, one item a line.
`zikaron contract` answers the verbs, each verb's flags and must-give cells, the exit codes and every refusal
reason as one JSON value, read from the same tables the command line runs by; where this page and that answer
differ, the answer holds.

## 1 · General rules

1. stdout is one canonical JSON value (no whitespace, members in byte order), no trailing newline; `mcp` aside.
2. Misuse (exit 2) writes zero bytes to stdout; its first stderr line is `<REASON> <subject>`.
3. A shell answer starts `{"ok":…}`: `true` when affirmed; otherwise `false` with `reason`.
4. `audit`, `check-grant`, `chain-check` (and `grant-package --package`'s `check`) pass the core's object through unchanged; only the exit code is chosen. `grant-package --package` is a shell answer: `ok` is `true` exactly at exit 0, with no `reason` (its `check` says why).
5. A ledger verb writes a file only by `--out` (or `--originals-to`): written whole beside its place, then moved in; an existing name is refused, nothing overwritten. A local verb writes only where its flag names (`--out`, `--mnemonic-out`, `--dir`, `--snapshot`).
6. Every flag is a long flag taking a value; each verb's flag list is closed; a flag outside it is misuse.
7. Time: deadlines and windows are judged by `--now` or the chain's time; a grant check given `--endpoint` and no `--now` takes the latest block's time on the chain it reads; neither, and a window's check is `UNKNOWN`.
8. A run that could not keep part of what its chain reads settled adds `unkept`.
9. A grant check with a check `UNKNOWN` for a missing piece adds `gaps`.
10. Lines for people go to stderr, in Chinese when the first set of `LC_ALL`, `LC_MESSAGES`, `LANG`, `LANGUAGE` is `zh…`, English otherwise; they are not part of the contract. A refusal says what happened, then, on a line of its own, what to do; a desktop that gives no such line is answered with the first alone.
11. A secret is never echoed: a misuse subject names a typed value by its place and length (`#3 (12 bytes)`), a flag by `--name`.
12. Secrets come from files (`--key-file`, `--passcode-file`, `--mnemonic-file`, `--keystore-passphrase-file`, `--backup-password-file`, `--rest-key-file`, `--rest-keys`); `--key` also takes a private key typed on the command line, which other users of the machine can see in its process list; the program key comes from `ZIKARON_CLI_PASS`. A file written with a secret (`--mnemonic-out`) is owner-only.
13. A local verb (section 5, second list) is done by the desktop's own action, through the running desktop (`--home`) or by the credential or the passcode file (`--data`), and answered when that action lands.

## 2 · Exit codes

- `0` affirmed: answered yes (`COMPLETE`, `GREEN`, `KIT_OK`, `BADGE_OK`, a local verb done).
- `1` denied: answered no (`FAIL`, `BROKEN_CHAIN`, `NO_LABEL`, a refusal of the law or the shell).
- `2` misuse: malformed arguments, an unreadable path, a flag the verb does not take; stdout empty.
- `3` partial: answered, neither yes nor no (`PARTIAL`, `GAPS`, `UNPROVEN`, `E_QUEUED`, a record not anchored).
- `4` unanswered: could not answer (no node reached, readings disagree, scan refused, no randomness, `E_UNCHECKED`, no desktop); never "absent".

## 3 · Answer shapes

- Affirmed: `{"ok":true, <keys of section 7>}`.
- Refused: `{"ok":false,"reason":"E_…", <keys>}`; `token` the refusing layer's code, `detail` its evidence in machine words.
- Base answer: the `zikaron/2` audit report (a continued ledger's old segment in `continues`; an unmoved `zikaron/1` ledger by its own core), or the `zikaron.kit/2` six checks or chain check (`zikaron.kit/1` for a `zikaron/1` grant of a ledger not continued).
- A local verb refused by the desktop answers its own keys too where it has them (`chain-add`'s `contracts`, `history`'s `entries` and `stopped`).

## 4 · Refusal reasons

Each line: reason, exit, when.

- `E_ARGS` 2: malformed arguments; also `ZIKARON_DATA` set to a path that is not a full path (stderr `E_ARGS ZIKARON_DATA`), before any verb.
- `E_UNREADABLE` 2: a path does not read, or a ledger is sealed local data outside a home; 1 when the sealed layer refuses a home's file or this machine's lists.
- `E_KEY` 2: a private key not a scalar in [1, n−1]; 1 when a key gives no address.
- `E_RANDOM` 4: no randomness.
- `E_LEDGER` 1: the store refused (`detail`, `names?`, `count?`).
- `E_OCCUPIED` 1: a file or package to be written finds something already at its place; nothing overwritten (`path`).
- `E_IO` 1: a file or package could not be written (`path`, `detail`).
- `E_BAD_PATH` 1: a file name cannot be used inside the package (`path`).
- `E_DUPLICATE_PATH` 1: two files inside the package have the same name (`path`).
- `E_NOT_IN_LIST` 1: the item named is not in the list (`log-index-remove`, `rest-remove`, `kit-drop`, `kit-export --leave-out`; `detail` the item).
- `E_ENTRY` 1: the core refused the entry (`token`; `E_BODY_FIELD` adds a stderr line naming the flags).
- `E_TIP_ABSENT` 1: the lineage has no entries.
- `E_ENTRY_ABSENT` 1: a named entry is not in the ledger.
- `E_TIP_FORKED` 1: more than one entry at the last seq, or two roots and no `--root`.
- `E_NOT_MOVED` 1: a `zikaron/1` ledger takes no new entry before `migrate`.
- `E_ALREADY_MOVED` 1: `migrate` on a `zikaron/2` ledger.
- `E_SCAN` 4: the anchoring layer refused the scan (`token`; `E_NO_BASIS` with no chain or registry set).
- `E_ENDPOINTS_DISAGREE` 4: no two places give one reading, or two readings each given twice.
- `E_UNREACHABLE` 4: no node answered, the send failed, or the wait ran out.
- `E_NO_ENDPOINT` 4: no node is set for the chain the verb has to read or send on; nothing sent.
- `E_TX_STATUS` 1: included with status other than 1.
- `E_TX_NOT_YET` 4: the wait ran out before inclusion (`tx`, `count`).
- `E_TX_VOID` 1: what was sent will never be included; its nonce went to another transaction.
- `E_KIT` 1: the kit law judged the package invalid (`state`).
- `E_NOT_A_RECORD` 1: `kit-verify --kit` given something that is neither a record package nor a record file, such as an original (`detail` the path).
- `E_KIT_PATH` 1: `kit-export --file` path breaks the package naming rule (`path`, `token`; `OWN_NAME` for a name the kit keeps for itself, `verify.md` or `zikaron-names.json`).
- `E_BADGE` 1: badge encode or decode refused.
- `E_FRAGMENT` 1: a fragment lacks anchors or basis, or cannot be read with the entries given (`token` `NO_LABEL`, `detail`).
- `E_ALREADY_ROOTED` 1: `init` on a ledger with a root (`author`, `count`).
- `E_NOT_EMPTY` 1: `init` on a ledger that is not empty.
- `E_RETRACTION` 1: `retract` refused by the retraction rule (`token`).
- `E_WOULD_BREAK` 1: the entry would add a chain finding (`entryId`, `names`; `token` `NOT_IN_LINEAGE` for a key outside the lineage).
- `E_GRANT_FILE` 1: a grant file or package does not open (`token`).
- `E_GAS_REFUSED` 1: the node refused the gas estimate for the call itself, or gave a number larger than a transaction can carry.
- `E_OUTCOME_LOST` 4: through the desktop, the desktop locked, quit or left the data folder after this was begun (`detail` the verb): it may have been done or sent. Look before running it again; stderr names the verb to look with.
- `E_DESKTOP` 4: `--home` got no answer, and nothing was begun or only read; `detail` one of `NOT_OPEN`, `CLOSED`, `PATH_TOO_LONG`, `NOT_YOU`, `BROKEN`, `NO_MACHINE`, `ALONE`.
- `E_ON_DESKTOP` 1: done on the desktop only (`init --ledger` naming a home with no entry yet; `key-words`, `key-primary`, `vault-reseal`; `key-export`, `key-delete`, `vault-status`, `vault-backup`, `vault-reset` with `--home`).
- `E_NO_DESK` 4: this command line is not joined to the desktop's actions.
- `E_QUEUED` 3: `anchor` on a home whose setting leaves sending to the user (`count`).
- `E_CREDENTIAL_EXPIRED` 1: the credential expired; removed.
- `E_CREDENTIAL_MISSING` 1: no credential ("With a credential" off).
- `E_CREDENTIAL_SHAPE` 1: the credential is not in its shape, or the key brought opens another master key; removed.
- `E_HOME_HELD` 1: the desktop is writing the home now; try again.
- `E_HOME_OTHER_MACHINE` 1: the home's writer mark names another machine.
- `E_ADOPTED` 1: a plain folder this machine's desktop adopted; written through the desktop.
- `E_NO_MACHINE` 1: this machine's data folder cannot be found (no `HOME` and no `ZIKARON_DATA`, or the pointer in the home does not read); `token` `NO_HOME`, `POINTER_SHAPE`, `POINTER_UNREAD`; a plain folder's write (`hand-over`, `take-over` included), a direct `anchor`, a revocation notice, `vault-init` and opening a vault need it. A home inside a machine folder, and a `--data` folder, is that machine folder whatever `HOME` says; with no credential there the answer is `E_CREDENTIAL_MISSING`.
- `E_RECORDS` 1 or 3: `kit-verify`, not every record holds (1 for an original that is not the one recorded, or a `--work` or `--file` with no matching record; 3 also when the package holds no record of a work: `records` is empty).
- `E_HANDED_OFF` 1: the ledger was handed off and not taken back (`handoff`).
- `E_HANDOFF` 1: `take-over` refused the handoff (`token`).
- `E_ON_CHAIN` 1: a hash given is already anchored from this key (`names`, `tx`, `blockNumber`); nothing sent. On a home, the entries every answering node holds leave the queue and the rest are sent in the same run, so this answers only when none is left to send or when only some of the nodes hold them; `owed` then names those still to send. A queue that cannot be written answers `E_UNREADABLE` (`token`) instead.
- `E_TOO_EARLY` 4: the head is not yet later in time than the last anchor (`detail` `chainId= headTime= after=`).
- `E_NONCE_GAP` 1: what was sent before and is sent again stands behind an empty nonce of this account on this chain, so it cannot be included (`detail` `nextNonce= nonce=`, the next nonce to use and its own); nothing sent, the records stay. Any other transaction this account sends on this chain fills the gap.
- `E_SEND_REFUSED` 1 or 4: refused before anything went out (`token`, e.g. `INSUFFICIENT_FUNDS`, `QUEUE_EMPTY`, `GAS_NOT_ESTIMATED`; `CHAIN_SHAPE` for an L1 data fee that does not read); 4 for a network refusal; 1 with `token` `BROADCAST_REFUSED` when every node given refused the transaction itself (`tx`, `detail` each node's words; the record is kept, and a run again asks by its hash first).
- `E_READ_ONLY` 1: the home is read-only (`token` `READ_ONLY`, `LEDGER_NOT_FETCHED`, `NEWER_ELSEWHERE`, `BROKEN`).
- `E_GRANT_WITHHELD` 1: `grant` refused by the gate before signing (`token`, `names`).
- `E_REVOCATION` 1: `revoke` names no grant of this ledger (`token`, `entryId`).
- `E_ISSUE_REFUSED` 1 or 4: the chain-side check before a grant or revocation with the revocation member (`token`, `detail`).
- `E_NOT_NOTICED` 4: the revocation was written but its notice was not read back counted (`notice`).
- `E_ANNOTATION` 1: `annotate` names an entry that may not be named (`token`, `entryId`).
- `E_EXTRACT` 1: originals not taken out (`token` `PATH`, `NOTHING`, `CLASH`, `NAME`, `NOT_A_FOLDER`, `EXISTS`, `LINK`, `CHANGED`, `LANDING`).
- `E_ADDRESSED` 1 or 4: a package sealed to one recipient refused (`token` `ADDRESSED_…` or `ADDRESS_…`).
- `E_FACE_REFUSED` 1 or 4: the face gate, the chain's book, or no face table read (`token`, `detail`).
- `E_CREDENTIAL_PASS_MISSING` 1: no program key in `ZIKARON_CLI_PASS`.
- `E_CREDENTIAL_PASS_UNKNOWN` 1: the program key opens no row (`detail` `FORM` or `NONE`).
- `E_UNCHECKED` 4: a grant whose check cannot be made on the logs it reads; a local verb with rows not checked (`tail-check`, `publish-check`, `held-import`).
- `E_FAILED` 1 or 4: a local verb's action failed with a cause that has no name of its own (`detail`).
- `E_<code>` 1 or 4: a cause of the desktop's own (e.g. `E_DOOR_UNREAD`, `E_IN_FLIGHT`, `E_HOME_NOT_OPEN`, `E_BRIDGE_IN_FLIGHT`, `E_CLI_QUEUE_ONLY`, `E_IDENTITY_AMBIGUOUS`, `E_CONTRACT_CHECK`, `E_CLI_PATH_UNSUPPORTED`); `contract` lists all.

## 5 · Verbs

Each line: verb, what it does, what a call must give, the success keys. Flags per verb: `zikaron contract`.

Ledger verbs:

- `keygen`: a new key; `address`, `privkey`.
- `init`: genesis of a plain ledger; needs `--key`, `--ledger`; `entryId`, `ledger`, `seq`, `written`.
- `history`: record content, a file (`--file`, repeatable on a home), a folder (`--dir`) or a git repository (`--repo`); needs `--ledger`; `entryId`, `ledger`, `seq`, `written`; several on a home: `entries` (`entryId`, `seq`), `ledger`, `stopped?` (`index`, `file`).
- `grant`: issue a grant; needs `--ledger`; as `history`.
- `revoke`: revoke a grant; needs `--ledger`; as `history`, plus `notice`, `tx` for a grant with the revocation member.
- `annotate`: a note on an entry or the ledger; needs `--ledger`; as `history`.
- `retract`: delete a record; needs `--ledger`; as `history`.
- `migrate`: continue a `zikaron/1` plain ledger under `zikaron/2`; needs `--ledger`; `closing`, `continuing`, `entries`, `ledger`; on a home it walks the upgrade: `stage`, `queued`, `wait`; with `--estimate on`: `stage`, `txs`, `feeWei`.
- `anchor`: send an anchoring transaction (`--key` direct, `--ledger` a home's queue or a plain folder's batch, `--home` through the desktop); `blockNumber`, `tx`, `held?`, `owed?`. On a home, `held` names the entries that left the queue in this run because they were on chain already, and a refusal after that, or one of entries only some nodes hold, carries `owed`, those still to send.
- `scan`: read anchors on chain; needs any of `--ledger`, `--fixture`, `--endpoint`; `fragment`, `sources`, `singleSource`, `singleSourceChains`, `singleSourceHistory`, `unanswered`, `unproven`, `differed`, `book`, `bookUnread`.
- `audit`: audit a ledger; needs any of `--ledger`, `--input`; base answer; `--out` writes the audit input.
- `check-grant`: six checks of a grant; needs `--grant`; base answer, `gaps?`.
- `chain-check`: check a chain of grants (`--hop`, repeatable); base answer, `gaps?`.
- `badge`: encode or decode a badge; needs one of `--encode`, `--decode`; `payload` or `count`, `entries`; `state`.
- `kit-export`: export a record package; needs `--ledger`, `--out`; `dropped`, `entries`, `files`, `kitId`, `path`, `state`, `originals?`, `leftOut?`, `companion?`.
- `kit-verify`: verify a record package (a path, or an address through a home); needs `--kit`; `entries`, `kitId`, `records` (each `entryId`, `content`, `original`, `anchored`, `firstAt?`, `deleted?`), `taken?`, `path?`, `workFound?`, `fileFound?`, `fileDigest?`, `fileEntryId?`, `mismatches?`. Given one record file or a ledger folder: `entries`, `rejected` (each `path`, `why`), `records` (each `entryId`, `anchored`, `firstAt?`), `unanswered?`; exit 0 all anchored, 1 a file rejected, 3 otherwise; a single file that is a link is read where it points; `--originals-to` is misuse there.
- `grant-package`: export (`--out`) or verify (`--package`) a grant package; needs one of them; with `--out` `files`, `kitId`, `leftOut`, `originals`, `path`, `sealed`; with `--package` `check` (base answer), `package`, `gaps?`, `path?`, `taken?`.
- `clean`: list (`planned`) or, with `--yes yes`, remove (`removed`) this machine's plain exports; needs one of `--home`, `--ledger`; `kept`, `unlisted`; rows `kind`, `path`, `link?`, `why?`.
- `hand-over`: hand a plain ledger to another place; needs `--ledger`, `--out`; `entries`, `handoff`, `path`.
- `take-over`: take a handoff; needs `--ledger`, `--handoff`; `count`, `entries`, `handoff`, `ledger`.
- `show`: read one entry; needs one of `--path`, `--entry`; `author`, `entryId`, `entryType`, `prev`, `seq`, `value`.
- `vault-init`: build this machine's vault, as the desktop's first run does, or go on with a first run not finished (section 12b); needs `--passcode-file`, and where no vault is one of `--mnemonic-file`, `--mnemonic-out`; `id`, `address`, `role`, `label`, `path`, `network`, `state` (`rooted` with `entryId` when this run wrote it; `awaitsTailCheck`; `newerElsewhere`), `data`.
- `contract`: the contract; `exits`, `reasons`, `standsFor`, `verbs` (each `name`, `flags`, `homeFlags?`, `required`).
- `mcp`: the Model Context Protocol on stdin and stdout (section 13).
- `face-table`: read a root's face table; needs one of `--root`, `--ledger`, `--home`; `table`, `moment`, `omitted`.
- `face-home`, `face-account`, `face-key`, `face-name`, `face-release`, `face-reroot`, `face-origin`: write a face entry; need `--ledger`; as `history`.
- `face-joined`: whether two roots' face tables are joined; needs `--root`, `--to`; `joined`, `readTo`.

Local verbs (each needs `--data` or `--home`, besides what is listed):

- `auto-anchor`: automatic anchoring; needs `--auto on|off`; `state`.
- `audit-every`: self-audit interval; needs `--secs`; `secs`.
- `zone-set`: time zone shown; needs `--zone utc|system`; `state`.
- `proxy-set`: how nodes are reached; needs `--way system|none|<proxy>`; `way`.
- `endpoints-set`: the nodes of the chains named (`--endpoint <chain>=<url>`, repeatable; `<chain>=` clears); `count`.
- `cli-path`: read, or with `--open on|off` set, the command on the path; `state` (`on`, `off`, `taken`, `provided`, `unsupported`; installed by the Windows installer: `provided` where it put its folder on `PATH`, else `unsupported`, and `--open` refused `E_CLI_PATH_UNSUPPORTED`).
- `key-new`: a new identity, its words written to `--mnemonic-out`; `id`, `address`, `role`, `label`, `path`.
- `key-import`: import from `--mnemonic-file` or `--keystore` (with `--keystore-passphrase-file`, `--role`); `id`, `address`, `role`, `label`, `path`, `source` (`words`, `keystore`), `restored`.
- `key-list`: this machine's identities (`--role` narrows); `keys` (each `address`, `id`, `label`, `role`, `primary`, `current`).
- `key-label`: name an identity; needs `--id`; `id`, `label`.
- `identity-switch`: switch identity (`--id`: label, address or id); `id`, `role`, `kept`.
- `role-switch`: switch role; needs `--role`; `role`, `id`, `kept`.
- `key-export`: the current key as a keystore; needs `--keystore-passphrase-file`, `--dir`; with `--data` only; `address`, `id`, `role`, `path`.
- `key-delete`: delete an identity; needs `--id`; with `--data` only; `id`, `deleted`, `ledgerKept`.
- `key-words`, `key-primary`, `vault-reseal`: `E_ON_DESKTOP`.
- `vault-backup-peek`: what a machine backup holds; needs `--file`, `--backup-password-file`; `path`, `summary` (`created`, `identities`, `entries`, `records`, `held`).
- `vault-status`: the vault's state, unopened; with `--data` only; `locked`, `wrongCount`, `identities?`.
- `vault-backup`: a machine backup; needs `--backup-password-file`, `--dir`; with `--data` only; `path`, `summary`.
- `vault-reset`: delete a vault with no identity, and its credential; with `--data` only; no keys.
- `network-choose`: the network of a home with no ledger, or with a ledger but no writing chain yet; needs `--name` (a deployment name or `custom`); `mainnet` lays Ethereum mainnet writing with OP Mainnet and Base watched, a test row Sepolia writing with OP Sepolia and Base Sepolia watched; `network`, `filled`.
- `home-measure`: this home's size; `bytes`, `entries`, `records`.
- `home-cap`: size cap; needs `--bytes`; `bytes`.
- `take-writer`: make this machine the home's writer; `path`, `mode`. A home another machine wrote is then read-only (`LEDGER_NOT_FETCHED`) until its ledger is checked against the chain.
- `ledger-fetch`: fetch the ledger from a machine backup; needs `--file`, `--backup-password-file`; `--on-conflict aside` sets the local home aside; `entries`, `path`, `aside?`.
- `adopt`: adopt a plain ledger folder in place; needs `--dir`; `entries`, `linked`, `state`. If it added entries, the home is then read-only (`LEDGER_NOT_FETCHED`) until its ledger is checked against the chain.
- `mirror-export`: past the exit gate, the ledger mirror into `--out`; `path`, `entries`, `added`, `toppedUp`.
- `home-change`: change to another home; needs `--dir`; `path`, `mode`.
- `home-move`: move this home; needs `--dir`; `path`.
- `queue-entry`: queue an entry; needs `--entry`; `entryId`, `count`.
- `anchor-estimate`: the gas anchoring takes; `count`, `gas`.
- `anchor-resume`: wait on the batch in flight; as `anchor`.
- `anchor-bump`: resend a transaction in flight at a higher fee; needs `--tx`, `--cap`; as `anchor`.
- `reconcile`: check the ledger once on this machine, without reading the chain; `state`, `entries`.
- `tail-check`: each role's home against the chain's tail; `homes` (each `role`, `path`, `state` `pass` or `newerElsewhere`, `anchors`, `missing`; or `reason`, `detail`).
- `self-check`: a self-check; `faces`, `missing`, `sink`, `traceLines`, `marks`.
- `chain-list`: the home's chains; `chains` (each `chain`, `name`, `standing` `write`, `earlier` or `watch`, `registry`, `nodes`, `logIndexes` as `scheme://host:port`, `logIndexesIdle` those not used now: preset ones on a chain whose nodes are all on this machine or a private network).
- `chain-test`: check a chain's three contracts, nothing saved; needs `--preset` or `--chain` (with `--name`, `--from-block`, `--endpoint`, `--rest`, `--registry`, `--revocations`, `--book-address`); `chain`, `contracts` (each `contract`, `verdict`, `served?`).
- `chain-add`: add a chain to watch once its three contracts pass; as `chain-test`, plus `name` and `logIndexes` (the log index nodes the chain was given, as `scheme://host:port`; empty when none).
- `chain-remove`: remove a watched chain; needs `--chain`; `chain`.
- `chain-move`: make an added chain the writing chain; needs `--chain`; `chain`, `queued`.
- `chain-bridge`: deposit ETH from Ethereum Mainnet (Sepolia in test mode) to an L2 by its official bridge; needs `--amount` (`all`, or ETH with at most 18 decimals); `--to-chain`; `--estimate on` prices only: `amount`, `bridge`, `expectSecs`, `feeCap`, `fromChain`, `held`, `toChain`; sent: `id`, `tx`, `fromChain`, `toChain`, `amount` (wei); a route with a deposit not yet arrived `E_BRIDGE_IN_FLIGHT`.
- `chain-bridge-list`: the home's deposits in flight; `--scan on` takes them back from the chain, `--tx` with `--chain` by hash; `flows` (each `id`, `from`, `to`, `amount`, `key`, `state` `signing`, `sent`, `arriving`, `late`, `unfinished` or `failed`, `tx`, `arriveTx`, `began`, `expectAt`, `unread`), `scanned` (each `chain`, `to`, `fromBlock`, `toBlock`, `found`, `added`), `found?`, `unread?`; a row not read `E_UNCHECKED` 4.
- `rest-add`: a REST row on a chain (`--rest-key-file` its key; only Etherscan must have one); needs `--chain`, `--base`; `chain`, `base`, `added`.
- `rest-remove`: remove a REST row; needs `--chain`, `--base`; `chain`, `base`, `left`.
- `log-index-add`: a log index node on a chain, asked for logs alone; needs `--chain`, `--url`; `chain`, `url`, `added`.
- `log-index-remove`: remove a log index node; needs `--chain`, `--url`; `chain`, `left`.
- `rest-mode`: REST API mode; needs `--state on|off`; `state`.
- `log-asks`: most requests per node in one read of a range of blocks (1 to 1000); needs `--asks`; `asks`.
- `face-consent`: a consent signed with the role's key, printed, nothing written; needs `--identity`, `--role`; `consent`.
- `publish-set`: the published address; needs `--url`; `url`, `relinked`.
- `publish-check`: the published address against a local kit (`--kit`); `url`, `total`, `missing`, `differ`.
- `kit-copies`: this home's kit copies; `kits` (each `path`, `id`, `created`, `link`, `sealed`).
- `kit-link`: a kit copy's link; needs `--copy`, `--url`; `path`, `link`.
- `kit-drop`: drop a kit copy, with the proofs folder beside it when it holds anchor proofs alone; needs `--copy`; `path`, `id`, `removed`, `kept?` (a proofs folder left: `kind`, `path`, `why`).
- `repo-add`: register a git repository; needs `--dir`; `path`.
- `repo-check`: commits since the last record; `path`, `head`, `grew`.
- `recheck`: clear this machine's checked facts and send logs; `cleared`.
- `grants-migrate`: re-sign every grant that can move as its successor; `count`, `queued`.
- `held-import`: grant packages into the held vault; needs one of `--file`, `--dir`; `held`, `grant`, `renewed`; some refused: `held`, `renewed`, `refused` (each `file`, `reason`, `detail`).
- `held-list`: the held grants; `held` (each `grant`, `issuer`, `grantee`, `work`, `window`), `rejected`.
- `held-review`: review the held grants against the chain; `cards` (each `grant`, `issuer`, `verdict`, `failed`, `said`, `chainUnread`), `now`.
- `held-upstream`: a held grant's upstream folder (`--dir`; none clears); needs `--grant`; `grant`.
- `held-note`: notes on a held grant (`--note`) or its issuer (`--issuer-note`); needs `--grant`; `grant`.
- `review-every`: review interval; needs `--secs`; `secs`.
- `book-read`: another's ledger copy by address, audited against the chain (`--dir` a folder); needs `--address`; `address`, `from` (`level`, `place`), `files`, `misses`, `entries`, `label`, `audit`.
- `address-remember`, `address-forget`: the address book; need `--address`; `address`, `kept`.
- `diligence`: diligence on an address (`--dir`, `--work`, `--window-from`, `--window-to`; `--snapshot` a file); needs `--address`; as `book-read`, plus `snapshot?` (`path`, `bytes`).
- `face-reseat`: queue again or rewrite a face entry not seated; needs `--entry`; `entryId`, `from`, `rewritten`, `queued`.

## 6 · Label to exit

- Ledger label: `COMPLETE` 0, `GAPS` 3, `UNPROVEN` 3, `BROKEN_CHAIN` 1, `NO_LABEL` 1 (a `zikaron/1` core's `UNAVAILABLE` reads `UNPROVEN`).
- Kit verdict: `GREEN` 0, `PARTIAL` 3, `FAIL` 1.

## 7 · Answer keys

- `ok`: whether affirmed.
- `reason`: the refusal reason.
- `detail`: evidence, machine words.
- `token`: the refusing layer's code.
- `dropped`: platform junk left out of a package.
- `index`: a position in a list given.
- `state`: a status token (`KIT_OK`, `BADGE_OK`, a layout code, `on`/`off`, a ledger label).
- `entryId`, `entryType`, `seq`, `prev`, `author`, `value`: an entry's id, type, position, link, author, body.
- `address`, `privkey`: a key's address, a new private key.
- `ledger`: the ledger folder written.
- `entries`: a count of entries, or the entries decoded or written.
- `files`: the files a package carries, or a count of files.
- `kitId`: a package's id.
- `path`: a path written or named.
- `fragment`: the scan fragment.
- `sources`: the places a reading came from.
- `singleSource`, `singleSourceChains`, `singleSourceHistory`: facts asked of nodes (heads, code, receipts, transactions, blocks, balances, calls) that fewer than two places gave (now, by chain, among facts kept from before); a read of logs one place gave stands and is not counted.
- `unanswered`: nodes that did not answer, with why; a log index node not used is named `LOG_INDEX`.
- `unproven`, `differed`: readings not proved, readings that differed.
- `book`, `bookUnread`: succession book rows read (`root`, `key`), places not read.
- `unkept`: parts of the reading this machine could not keep.
- `gaps`: why a check is `UNKNOWN` (`n`, `token`, `hop?`, `gap`, `zh`, `en`).
- `root`, `key`: a root and its key in office.
- `tx`, `blockNumber`: a transaction and its block.
- `payload`: a badge payload.
- `count`: a count (entries waiting, entries written, seconds waited, nodes set, grants moved).
- `written`: whether the entry was newly written.
- `names`: names (hashes, findings, items).
- `records`: per record of a package, or a count of records.
- `content`, `original`, `anchored`, `firstAt`, `deleted`: a record's content, original match, anchoring (`anchored`, `notAnchored`, `unread`, `needsLedger` when a reading was given and the files hold no ledger-creation entry), first anchor time, deleting entry.
- `originals`, `leftOut`, `companion`: originals taken into a package; those not taken, each by the place this machine keeps for it or, with none, by its record's work digest; the package for 0.1.x written beside it.
- `held`, `owed`: entry ids: those that left the queue in this run as on chain already; those still to send.
- `workFound`, `mismatches`: whether the work given was found, and what did not match; a work not found is exit 1, `E_RECORDS`.
- `fileFound`, `fileDigest`, `fileEntryId`: `kit-verify --file`: whether the file given matches a record, its fingerprint computed as when signed, the matching record; `mismatches` holds `file absent` when it does not, and the answer is exit 1, `E_RECORDS`.
- `handoff`: a handoff's id.
- `taken`: originals taken out.
- `closing`, `continuing`: `migrate`'s closing succession and continuing genesis.
- `stage`, `queued`, `wait`, `txs`, `feeWei`: an upgrade's stage, entries queued, whether it waits on the chain, transactions and fee in wei (with the L1 data fee where the chain charges one).
- `removed`, `planned`, `kept`, `unlisted`: `clean`'s rows; `kept` elsewhere: whether nothing changed (a switch already in place, an address already listed).
- `kind`, `link`, `why`: a `clean` row's kind (`kit`, `grant`, `mirror`, `proofs`), publish address, reason kept.
- `sealed`: whether a grant package or a kit copy is sealed.
- `notice`: what reading a revocation's notice back found.
- `table`, `moment`, `omitted`: a face table, the moment read to, chains left out.
- `joined`, `readTo`: `face-joined`'s answer and the tables read.
- `secs`, `way`, `asks`, `bytes`, `network`, `filled`, `mode`: a local setting as stored; `filled` whether the network's cells were filled; `mode` how the home opened.
- `id`, `label`, `role`, `source`, `restored`, `keys`, `primary`, `current`, `ledgerKept`, `locked`, `wrongCount`, `identities`, `summary`: identities, keys and the vault.
- `linked`, `added`, `toppedUp`, `aside`, `gas`, `homes`, `anchors`, `missing`, `faces`, `sink`, `traceLines`, `marks`: the home, queue and check verbs' facts.
- `chains`, `chain`, `name`, `standing`, `registry`, `nodes`, `contracts`, `contract`, `verdict`, `served`, `base`, `left`: chains and REST rows.
- `consent`: a consent text.
- `url`, `relinked`, `total`, `differ`, `kits`, `created`, `head`, `grew`, `cleared`: the published address, kit copies, repository and `recheck`.
- `held`, `grant`, `renewed`, `refused`, `rejected`, `issuer`, `grantee`, `work`, `window`, `cards`, `failed`, `said`, `chainUnread`, `now`: the held vault.
- `from`, `level`, `place`, `misses`, `audit`, `snapshot`: another's ledger read (`from` where it came from), or a face entry reseated (`from` the entry given, `rewritten`).
- `stopped`: where a run over several files stopped (`index`, `file`).

## 8 · Flags

Each line: flag, value. `--key-file` stands for `--key`.

- `--ledger`: a ledger folder (plain, or a home's; a home's data folder names its `ledger` folder; relative from where the command runs); with `--data`, the home that must be open.
- `--key`: private key, 64 hex digits (`0x` allowed), typed on the command line and so visible in the machine's process list; `kit-verify`: the key that opens a sealed package.
- `--key-file`: a file holding the key (at most 4096 bytes).
- `--root`: hex20 root.
- `--seq`, `--prev`: the position and link, given together or not at all.
- `--statement`: genesis statement (`migrate`: of the closing succession and the genesis; `vault-init`: of the home's genesis).
- `--content`: hex32 content digest.
- `--mark`, `--toolchain`: a `history` mode (token, hex32).
- `--note`: prose; `held-note`: the note on a held grant.
- `--issuer-note`: `held-note`'s note on the issuer.
- `--grantee`, `--work`, `--terms`, `--history`, `--upstream`, `--supersedes`: grant members (hex20 grantee, hex32 the rest); `--work` also the work `kit-verify` and `diligence` look for.
- `--window-from`, `--window-to`: a grant window, whole numbers at most 9007199254740991.
- `--scope`: grant scope prose.
- `--exclusive`: `grant` exclusive (`on`, `off`).
- `--terms-file`: `grant`'s terms document.
- `--grant`: `revoke` the grant id; `check-grant` a grant file or package; `grant-package` the grant to export; `held-*` the held grant.
- `--case`: hex32 revocation case.
- `--to`: a root (`kit-export`, `grant-package` seal to its key in office; `face-reroot`, `face-joined`).
- `--effective`: `migrate`'s effective time.
- `--estimate`: `migrate` on a home, `on` estimates the fee only.
- `--subject`: the entry named (`annotate`, `retract`, `face-release`).
- `--endpoint`: `<chain id>=<url>`, repeatable.
- `--log-index`: `<chain id>=<url>`, repeatable; taken by every verb that reads the chain through the `--endpoint` nodes it is given. The logs are asked of it alone (with its head and chain id); the logs it gives are used as given. The blocks past its head, and the facts, come from `--endpoint`; when it fails they read as without it.
- `--form`: `registry`.
- `--registry`: hex20 registry address.
- `--hash`: hex32, repeatable.
- `--calldata`: hex bytes, instead of `--hash`.
- `--wait-secs`: seconds to wait for inclusion (default 90).
- `--proxy`: `system` (default), `none`, or `scheme://[user[:password]@]host:port` (`http`, `https`, `socks5`, `socks5h`, `socks4`). Without it, a verb reading through a home's own nodes uses this machine's proxy setting.
- `--rest-keys`: a file of `<service> <key>` lines.
- `--fixture`: a recording file, repeatable.
- `--basis`: a basis file.
- `--input`: an audit input file.
- `--fragment`: a scan fragment or reading file.
- `--book`: a `scan` reading with book rows, repeatable.
- `--notices`: a notice input file, repeatable.
- `--now`: the injected now, Unix seconds.
- `--hop`: `<grant file>` or `<grant file>=<audit input>`, repeatable.
- `--entry`: an entry id, repeatable for `kit-export`.
- `--path`: a file `show` reads.
- `--out`: the file or folder written (`mirror-export`: the folder the mirror goes into).
- `--file`: `history` a file recorded (repeatable on a home); `kit-export` `<path in kit>=<path on disk>`, repeatable; `vault-backup-peek`, `ledger-fetch` a machine backup; `held-import` a grant package; `kit-verify` (through a home) a file, folder or Git repository to find in the package.
- `--dir`: a folder (`history` recorded, `key-export` and `vault-backup` written into, `adopt`, `home-change`, `home-move`, `repo-add`, `held-import`, `held-upstream`, `book-read`, `diligence`).
- `--repo`: `history` a git repository.
- `--for-app`, `--for-identity`, `--for-ref`, `--for-seat`: `history`'s four "For" cells.
- `--since`, `--until`: `kit-export` entries anchored in a date range.
- `--companion`: `kit-export` the package for 0.1.x (`on` default, `off`).
- `--leave-out`: `kit-export` an entry whose originals stay out, repeatable.
- `--encode`, `--decode`: badge entry file (repeatable) or payload file.
- `--as`: `file` (default) or `folder`.
- `--kit`: a record package (`kit-verify` through a home: also an address); `publish-check` the local kit.
- `--originals`: `none` (`kit-export`), `all` (`grant-package`).
- `--originals-to`: an existing folder for originals taken out; a kit only (a single record file or a ledger folder: `E_ARGS`, exit 2).
- `--package`: a grant package to verify.
- `--yes`: the word `yes`.
- `--to-key`: a public key to seal a package to.
- `--handoff`: a handoff file.
- `--home`: the desktop's data folder (section 11).
- `--data`: this machine's folder whose vault the credential or the passcode file opens (section 12).
- `--passcode-file`: a file holding this machine's vault passcode (8 letters or digits), readable by its owner only, at most 4096 bytes, one line end taken off (section 12).
- `--chain`: a chain id (`face-home`, `chain-*`, `rest-*`).
- `--platform`, `--handle`: `face-account`.
- `--address`: `face-key` the address bound; `book-read`, `diligence`, `address-*` another's address.
- `--role`: `face-key`, `face-consent` the role in the consent; `key-new`, `key-import`, `key-list`, `role-switch` `author` or `grantee`.
- `--sig`: `face-key` the consent signature.
- `--name`: `face-name` the display name; `network-choose`, `vault-init` a deployment name or `custom` (`vault-init` without it: `mainnet`); `chain-test`, `chain-add` the chain's name.
- `--from`: `face-origin` the root the faces came from.
- `--auto`, `--open`, `--state`: `on` or `off` (`auto-anchor`, `cli-path`, `rest-mode`).
- `--secs`: an interval in seconds (`audit-every`, `review-every`).
- `--zone`: `utc` or `system`.
- `--way`: `system`, `none` or a proxy address.
- `--mnemonic-out`: the file `key-new` or `vault-init` writes the new words to (must not exist).
- `--mnemonic-file`, `--keystore`, `--keystore-passphrase-file`: `key-import`'s words, keystore and its passphrase; the passphrase file also `key-export`'s.
- `--label`: an identity's name.
- `--id`: an identity by label, address or id.
- `--backup-password-file`: a machine backup's password.
- `--bytes`: `home-cap` the cap.
- `--on-conflict`: `ledger-fetch` `aside`.
- `--tx`, `--cap`: `anchor-bump` the transaction and the fee cap.
- `--preset`: `chain-test`, `chain-add` a preset (`op-mainnet`, `base`); a home in test mode refuses it (`E_TEST_MODE_FIXED`).
- `--from-block`, `--rest`, `--revocations`, `--book-address`: a chain's start block, REST rows (repeatable), revocation contract and succession book. A start block earlier than a preset contract's deployment block is read from that block.
- `--base`, `--rest-key-file`: a REST row's Base URL and its key file.
- `--asks`: 1 to 1000.
- `--identity`: `face-consent` the identity the consent is for.
- `--url`: an `https://` address (`publish-set`, `kit-link`).
- `--copy`: a kit copy's path.
- `--snapshot`: `diligence` the snapshot file.

## 9 · Environment variables

- `ZKA_TIMEOUT_SECS`: one node exchange's deadline, seconds (default 30; 0 none).
- `ZKA_TIMEOUT_MS`: the same in milliseconds; overrides the seconds.
- `ZKA_MAX_ANSWER_BYTES`: largest node answer (default 67108864; 0 none).
- `ZIKARON_DATA`: a full folder path holding this machine's data (pointer and machine folder); unset or empty, the platform's default; any other path `E_ARGS` 2.
- `ZIKARON_TRACE`: a file to append trace marks to.
- `ZIKARON_ASKS_OUT`: a file to append one line to for each node exchange this process makes (a batch is one, a REST row's question is one); unset or empty, nothing is written. Stdout and exit are unchanged.
  - A line is canonical JSON (keys sorted) and a newline: `at` (ms since 1970 when asked), `pid`, `node`, `lane`, `method`, `from`, `to`, `ms`, `ended`, and by `ended` the members below.
  - `lane`: `index` (a log index node), `node` (a JSON-RPC node), `rest` (a REST row).
  - `node`: sha256 of where the node is, 64 lowercase hex digits. A JSON-RPC node: `scheme://host:port/path`, scheme and host in lowercase, the port always written (the scheme's default when none is given), the path as written with any query, `/` when none. A REST row: `rest://` and its service's host, `:port` only when not the default.
  - `method`: the JSON-RPC method; a batch `batch`, with `batch` (its count) and `methods` (its methods, sorted, each once); a REST row's question `<module>.<action>`.
  - `from`, `to`: the block range of `eth_getLogs` or a REST `logs.getLogs`, else null.
  - `ended`: `answered` (`logs`: the count of an array answer, else null; `bytes`: the answer's size), `rejected` (`words`: the node's error with its address taken out, control characters as `.`, at most 240 bytes), `deadline`, `closed`, `status` (`status`: the HTTP status), `broke` (`kind`: `name`, `connect`, `handshake`, `certificate`, `stream`, `oversize`, `proxy`, `proxy-credentials`, `not-json`, `not-an-answer`, `other`), `unserved`, `contradiction`.
  - No node address, host name or REST key is written, nor the request beyond `from` and `to`.
  - Through the desktop (`--home`) the window asks and writes to the file its own environment names; the command line passes it nothing.
  - The file is made owner-only if absent and only appended to, one write a line; past 8388608 bytes no more is written. Not opened or not written: the verb answers as without it, and stderr gets one line once, after the answer's own lines, in the language of `LC_ALL`/`LC_MESSAGES`/`LANG`/`LANGUAGE`: `The file ZIKARON_ASKS_OUT names can't be written: <path> (<reason>). Point it at a writable file.` (`无法写入 ZIKARON_ASKS_OUT 所指的文件:<path>(<reason>)。请改指一个可写的文件。`); `<reason>` is the system's error, or `8388608-byte cap reached` (`已达 8388608 字节上限`).
- `ZIKARON_CLI_PASS`: a program key (`zkp_` + 64 hex digits), read only when a sealed home is opened.
- `https_proxy`, `http_proxy`, `all_proxy`, `no_proxy`: followed under `--proxy system`; a home's road uses the machine's proxy setting.
- `LC_ALL`, `LC_MESSAGES`, `LANG`, `LANGUAGE`: the language of stderr lines.

## 10 · `contract`

- Takes no flags; answers exit 0: `ok`, `exits` (`code`, `name`), `reasons`, `standsFor` (`flag`, `for`), `verbs` (`name`, `flags`, `homeFlags?`, `required`: one array per cell).

## 11 · `--home`: through the desktop

- The running desktop does the verb in its data folder by its own action; the command line holds no key.
- Verbs: `init`, `history`, `grant`, `revoke`, `annotate`, `retract`, `anchor`, `kit-export`, `kit-verify`, `grant-package`, `clean`, `migrate`, the face verbs, and every local verb but `key-export`, `key-delete`, `key-words`, `key-primary`, `vault-status`, `vault-backup`, `vault-reset`, `vault-reseal` (those answer `E_ON_DESKTOP`); the rest take no `--home`.
- Each takes `--home` and its `homeFlags` only (`contract`); a local verb takes no `--data` with `--home`.
- A request lacking a flag its action needs: `E_DOOR_UNREAD` (`<verb> --<flag>`).
- No door for the folder (locked, not running, another role or identity): `E_DESKTOP` `NOT_OPEN`; "With a credential" on: `ALONE`; closed before the request was begun, or while it only read: `CLOSED`. Closed after it was begun: `E_OUTCOME_LOST`, exit 4. Another data folder opened meanwhile: what was begun is finished and answered first.
- Refusals carry the reason the command line gives the same cause; a cause of the desktop's own is `E_` + its code.

## 12 · With a credential

- Settings > Command line and AI control: "With a credential" on lets the command line open the homes the desktop keeps sealed, desktop open or not; "Through the desktop app" alone uses the door.
- The program brings its program key in `ZIKARON_CLI_PASS`; keys are added on the desktop, shown once, deleted one by one.
- Writes: `history`, `grant`, `revoke`, `annotate`, `retract` and the face writes with `--ledger <home>`; signed with the home's key in the desktop's vault; `--key` is misuse there. `history`, `grant`, `kit-export`, `kit-verify` and `migrate` with `--ledger <home>` take the flags they take through the desktop.
- Local verbs: `--data <machine folder>` (the folder holding the vault); the command line opens that vault and runs the desktop's action without a window; `--ledger <home>` names the home that must be open (`E_HOME_NOT_OPEN`).
- `init --ledger <home>`: `E_NOT_EMPTY` with entries, `E_ON_DESKTOP` without.
- Order of refusals: `E_CREDENTIAL_MISSING`, `E_CREDENTIAL_EXPIRED`, `E_CREDENTIAL_SHAPE`, `E_CREDENTIAL_PASS_MISSING`, `E_CREDENTIAL_PASS_UNKNOWN`; then `E_HOME_HELD`, `E_HOME_OTHER_MACHINE`; then the write gates: read-only mark, the ledger's last position (`E_TIP_FORKED`), a broken chain (`E_READ_ONLY`), handed off (`E_HANDED_OFF`).
- `anchor --ledger <home>` compares the queue with the ledger, then sends it by the home's setting (*Send automatically*, or `E_QUEUED` with the count, the queue's own when the chain does not read); nothing to send: a batch in flight is settled, else `E_SEND_REFUSED` `QUEUE_EMPTY`; when the ledger holds entries the queue does not know and the chain's records do not read, `E_SEND_REFUSED` with that read's own `token` (exit 4), not `QUEUE_EMPTY`.
- `face-consent` signs only while putting on chain from the command line is set to send (`E_CLI_QUEUE_ONLY` otherwise); a plain folder with a key has no such setting and is refused.
- `kit-export`, `grant-package --out`, `mirror-export` from a home pass the exit gate first, judged alike on every chain an entry may be anchored on: `E_UNREACHABLE` for a chain not read, `E_ENDPOINTS_DISAGREE` (`token` `DISAGREE`) for a chain whose nodes disagree; `E_SCAN`, `E_READ_ONLY` `NEWER_ELSEWHERE`.
- `hand-over`, `take-over` move a plain ledger between places; a plain folder the desktop adopted answers `E_ADOPTED`.

## 12b · With the passcode file

- A machine with no window builds its vault with `vault-init`, from the home folder alone (`HOME`, or `ZIKARON_DATA`): the passcode from `--passcode-file`, the 12 words from `--mnemonic-file`, or 12 new words written to `--mnemonic-out` (readable by its owner only, never printed), `--label`, `--name` (a deployment name, its test network for test mode, or `custom`), `--statement`. It sets the passcode, imports or makes the identity, opens its home on that network and writes the home's genesis, as the desktop's first run does (imported words: once the chain's tail is checked, as on the desktop); no credential and no program key. `data` is the machine folder for `--data`.
- Imported words whose chain tail cannot be checked yet (no chain, nodes not answering) leave the vault and the identity built and the home shut: `state` `awaitsTailCheck`. Run `vault-init --passcode-file` again (only `--statement` beside it; another flag `E_ARGS`) once a chain reads: it checks the tail and writes the genesis; `newerElsewhere` means the chain holds a newer ledger of this identity, fetched with `ledger-fetch`. A first run already finished answers `E_PIN_SET`.
- Refused before anything is written: a passcode not 8 letters or digits, or too plain, `E_PIN_SHAPE`; words that are not 12 `E_PHRASE_WORDS`, 12 words with one not on the English word list or a checksum that does not match `E_PHRASE_INVALID`; a secret file others can read or past 4096 bytes `E_KEY` 2.
- Afterwards every verb that opens the vault takes `--passcode-file` in place of the credential: the ledger verbs with `--ledger <home>/ledger`, the local verbs with `--data <machine folder>`, and `mcp`. The master key is derived from the passcode each time (about 256 MiB of memory).
- A wrong passcode answers `E_PIN_WRONG` (`detail` the tries left); five wrong in a row lock the vault, `E_LOCKED_OUT`, and only its words or a key file recover it, on the desktop. A service retrying with a wrong passcode file locks the vault. No vault here: `E_KEYBOX_MISSING`.
- Settings only the window changes have no verb here either; test mode is chosen once, by `vault-init --name`.

## 13 · `mcp`

- `zikaron mcp`: JSON-RPC 2.0 on stdin and stdout, one message a line; versions `2025-11-25`, `2025-06-18`; capability `tools`.
- Methods: `initialize`, `notifications/initialized`, `ping`, `tools/list`, `tools/call`, `notifications/cancelled`; others `-32601`; malformed `-32600`, not JSON `-32700`; unknown tool `-32602`.
- Flags: `--rest-keys`; the key road `--key-file` with `--endpoint` (repeatable) and `--proxy`; `--log-index` (repeatable), given to each call whose verb takes it; `--passcode-file`, given to each call that opens the vault (section 12b).
- Each call runs the verb as this program in its own process; the result's text is that stdout, `structuredContent` `{"answer":…,"exit":…}`; exit 2 and a refused parameter are `isError`.
- Tools: every verb but `mcp`, `keygen`, `vault-init` and the four done on the desktop (`init`, `key-words`, `key-primary`, `vault-reseal`); parameters are the verb's flags, plus `home` (so `kit-verify` takes `file`).
- A parameter's schema: `description` says what it is; `type` is `integer` for a whole number (its digits as text are taken too), else `string`, with `enum` for `on`/`off` or a closed set of words; a repeatable flag is an `array` of these. A moment is an `integer` in Unix seconds, its `description` saying what leaving it out means; any moment is taken as given. `required`, `oneOf`, `anyOf`: what a call is refused without, whether the command line or the entry itself asks it.
- `initialize` answers `instructions` too: the order the tools are used in.
- `home`: with the credential of the machine `home` lies in (this machine's, for a home under none) or `--passcode-file` a ledger verb gets `--ledger <home>/ledger` and a local verb `--data <this machine's folder> --ledger <home>/ledger`; else `--home <home>`; on the key road a plain folder as `--ledger <home>`: the entry writes and `anchor` with `--key-file` whatever `home` is; when `home` is a plain folder (not a desktop home) also `face-table` and `face-joined` with `--endpoint` and `--proxy`, and `vault-backup-peek`, which reads the backup file given.
- No tool takes a private key; a secret is a file path; a path parameter is an absolute path on this machine.
- Cancelling stops a read; a write runs to its end and is answered.
- Configuration from "Connect an AI app": `{"mcpServers":{"zikaron":{"args":["mcp"],"command":"<full path of zikaron>"}}}`, with `env` `ZIKARON_CLI_PASS` while the credential is on and `ZIKARON_DATA` when the window was started with it.
