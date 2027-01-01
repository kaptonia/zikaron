# Zikaron

[中文](README.md) | English

Version 0.2.6

Latest preview: [0.2.6.1](https://github.com/kaptonia/zikaron/releases/tag/v0.2.6.1) (not anchored)

Decentralized Infrastructure of Right: <https://kaptonia.github.io/>

The `main` branch is in development; the stable version is on the [`stable`](https://github.com/kaptonia/zikaron/tree/stable) branch and the
[release page](https://github.com/kaptonia/zikaron/releases).

An app built on the zikaron/2 ledger law, for the desktop and for Android phones. It can create one unique identity; the platform accounts,
on-chain addresses and display name are signed into the ledger by the identity itself, and anyone can read and
check them from the chain alone. Under that identity it keeps a signed, append-only ledger of content hashes,
anchors the ledger on an Ethereum chain, issues and checks grants on recorded evidence and works, and verifies
what others hand over. One app serves two roles: the recorder, who creates an identity, records evidence and
works, and grants rights; and the user, who holds grants and checks the files they receive.

The desktop app's command line `zikaron` offers the same ledger actions as the window, and local verbs for identities and the
vault, data folders and networks, the anchoring queue and settings, one verb per action. It works on plain
ledger folders and on the ledger mirrors and record kits the app exports; the local data the app keeps sealed it
reads and writes only while "With a credential" is on in the app's Settings > Command line and AI control, bringing a
program key added there. With `--home`, writing and putting on chain are done by the running desktop app in its own data folder,
and the entries show in its window at once. `zikaron mcp` lets AI apps call every verb the command line can do with a credential
through the Model Context Protocol (MCP), never handing over a private key nor doing what is done on the desktop by hand, by the
same two ways and with no right of its own; the configuration is copied with "Connect an AI app" in
Settings > Command line and AI control.

## Download

The 0.2.6 packages ([release page](https://github.com/kaptonia/zikaron/releases/tag/v0.2.6)):

| Platform | Download |
|---|---|
| macOS (Apple silicon, macOS 11 or later) | [`ZIKARON-0.2.6-macos-arm64.dmg`](https://github.com/kaptonia/zikaron/releases/download/v0.2.6/ZIKARON-0.2.6-macos-arm64.dmg) · [`.pkg` installer](https://github.com/kaptonia/zikaron/releases/download/v0.2.6/ZIKARON-0.2.6-macos-arm64.pkg) |
| Windows 10 / 11 (x86_64) | [`ZIKARON-0.2.6-windows-x86_64.msi`](https://github.com/kaptonia/zikaron/releases/download/v0.2.6/ZIKARON-0.2.6-windows-x86_64.msi) · [`zip`](https://github.com/kaptonia/zikaron/releases/download/v0.2.6/ZIKARON-0.2.6-windows-x86_64.zip) |
| Linux (x86_64, glibc 2.31 or later) | [`zikaron-desk_0.2.6_amd64.deb`](https://github.com/kaptonia/zikaron/releases/download/v0.2.6/zikaron-desk_0.2.6_amd64.deb) · [`AppImage`](https://github.com/kaptonia/zikaron/releases/download/v0.2.6/ZIKARON-0.2.6-x86_64.AppImage) |
| Android (Android 11 or later, 64-bit ARM) | [`ZIKARON-0.2.6-android-arm64.apk`](https://github.com/kaptonia/zikaron/releases/download/v0.2.6/ZIKARON-0.2.6-android-arm64.apk) |
| Linux server (command line only, statically linked) | [`zikaron-0.2.6-linux-x86_64-musl.tar.gz`](https://github.com/kaptonia/zikaron/releases/download/v0.2.6/zikaron-0.2.6-linux-x86_64-musl.tar.gz) · [`aarch64`](https://github.com/kaptonia/zikaron/releases/download/v0.2.6/zikaron-0.2.6-linux-aarch64-musl.tar.gz) · [`SHA256SUMS-server-linux.txt`](https://github.com/kaptonia/zikaron/releases/download/v0.2.6/SHA256SUMS-server-linux.txt) |
| Source | [`zikaron-0.2.6-src.tar.gz`](https://github.com/kaptonia/zikaron/releases/download/v0.2.6/zikaron-0.2.6-src.tar.gz) |

Check the SHA-256 against [`SHA256SUMS.txt`](https://github.com/kaptonia/zikaron/releases/download/v0.2.6/SHA256SUMS.txt) first, then install as described under "Install" below.

## Platforms

- macOS on Apple silicon (release packages)
- Linux x86_64 (`.deb` and AppImage release packages)
- Windows 10 and 11 on x86_64 (an `.msi` installer and a zip package)
- Phones with Android 11 or later on 64-bit ARM (an APK; 32-bit ARM and x86_64 Android devices cannot install it). So far it has been walked through on an Android 15 emulator (arm64-v8a) only, not on a real phone

Every push to `main` or `stable` and every pull request builds and runs `cargo test --workspace` on macOS, Linux and Windows (`.github/workflows/test.yml`); until it has been run on a Windows machine, the Windows cell is not yet required to pass. The Android app is compiled, packed as an unsigned release package and unit-tested by `.github/workflows/android.yml`, started by hand when a phone package is to be made.

## Networks

The app ships with known deployments of the registry contract (`base/zikaron-core/contracts`, one
pinned build, runtime codeHash `0xfa97a1d9b22fab2b52f4e27c9a965b32734c40001b565ab365d05c887118f57d`):

| Network | Chain id | Registry contract | From block |
|---|---|---|---|
| Ethereum mainnet (the wizard's first row, writing) | 1 | `0x36Ea8A857a5FE813429d4D9947000C644A88809A` | 26087229 |
| OP Mainnet (the wizard's first row, watched) | 10 | `0x36Ea8A857a5FE813429d4D9947000C644A88809A` | 157735914 |
| Base (the wizard's first row, watched) | 8453 | `0x36Ea8A857a5FE813429d4D9947000C644A88809A` | 52140621 |
| Sepolia testnet (test mode) | 11155111 | `0xC29410B882c4C3b77e33659d2f06ac563e7B08a3` | 11715660 |
| OP Sepolia testnet (test mode) | 11155420 | `0x36Ea8A857a5FE813429d4D9947000C644A88809A` | 52436763 |
| Base Sepolia testnet (test mode) | 84532 | `0x36Ea8A857a5FE813429d4D9947000C644A88809A` | 74004532 |

Anchoring on mainnet, OP Mainnet and Base spends real ETH for gas. Each data folder has its own set of chains: one
writing chain, the earlier writing chains of one that has moved chain, and any chains added to watch, read and
never written. The first-run wizard and new or imported identities list only "Ethereum mainnet/OP Mainnet/Base" and "Custom"
under Network, the first writing to Ethereum mainnet and watching OP Mainnet and Base; a custom chain takes its chain id, nodes and the addresses of its three contracts (registry, revocations,
succession book), saved once each passes its check. The "Test mode" switch below them uses the three testnets Sepolia, OP Sepolia and Base Sepolia;
a data folder made with it on does not move and adds only a chain of its own to watch, while Sepolia entered as a custom chain is a chain like any other. Settings > Network shows one group a chain: "Add
network" adds OP Mainnet, Base or a custom chain, and "Make it the writing chain" moves chain at a press, there and
back. Arbitrum One is not a preset: fill it in as a custom chain; a data folder that chose it before reads and
writes as it did.

## Install

The 0.2.6 release provides macOS, Linux and Windows installers, a Windows zip, an Android APK and a command-line package for Linux servers; each carries the third-party licences.

**macOS.** Install `Zikaron.app` from the `.dmg` (drag it into Applications) or with the `.pkg`
installer. The app is signed with a self-signed certificate (Kaptonia) and is not notarized. Files downloaded in a browser carry macOS's quarantine flag, and macOS refuses to open them; on recent macOS, "Open Anyway" in System Settings > Privacy & Security does not always work either. Check the SHA-256 with `shasum -a 256 <file>` first, then remove the quarantine flag in Terminal:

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

macOS 11 or later is required. The command line is `Zikaron.app/Contents/MacOS/zikaron`; the pkg also installs a
copy at `/usr/local/bin/zikaron`. After installing from the dmg, drag the app into Applications first, then turn on "Enable the zikaron command" in the app's Settings > Command line and AI control (it places a link in `/usr/local/bin`, with the system's administrator password dialog when needed) to type
`zikaron` in a terminal.

**Linux.** On x86_64, use the `.deb` (`sudo apt install ./zikaron-desk_0.2.6_amd64.deb`, which installs the window
program `zikaron-desk` and the command line `zikaron` in `/usr/bin`) or the AppImage (make it executable with `chmod +x` and run it;
it launches the window program only, the command line being inside but not exposed, and neither "Enable the zikaron command" nor "Connect an AI app" is available in it; without FUSE, run it with
`--appimage-extract-and-run`). Both need glibc 2.31 or later; the packages are not signed, so check them with
`sha256sum <file>` first. On aarch64 Linux, `packaging/linux/build.sh` makes only the `.deb` (an AppImage runtime is pinned for x86_64 only); other architectures
build from source only, as described below.
The system file dialog goes through the desktop portal, so `xdg-desktop-portal` and a backend such as `xdg-desktop-portal-gtk`
should be installed.

**Linux servers.** `zikaron-0.2.6-linux-<arch>-musl.tar.gz` holds the command line `zikaron` only, statically linked, with no window and no system library to load, one for x86_64 and one for aarch64; check it with `sha256sum -c SHA256SUMS-server-linux.txt`, then unpack and run it. On such a machine with no window, build the vault with `zikaron vault-init` and give the passcode with `--passcode-file` (see "A machine with no window" in the manual).

**Windows.** On Windows 10 or 11 (x86_64) use the installer `ZIKARON-0.2.6-windows-x86_64.msi` or `ZIKARON-0.2.6-windows-x86_64.zip`, checking the SHA-256 first in PowerShell with `Get-FileHash <file> -Algorithm SHA256`. The zip: unpack it into any folder and double-click `zikaron-desk.exe`; the command line is `zikaron.exe` in the same folder (run it in a terminal; double-clicked, it flashes and closes). Nothing is installed and no runtime is needed. The programs are not signed: on first start Windows says "Windows protected your PC"; click "More info", then "Run anyway". On Windows 11 with Smart App Control on, unsigned programs are blocked outright and cannot be allowed one by one; turn it off first in Windows Security › App & browser control › Smart App Control settings. Machine data lives in `%LOCALAPPDATA%\ZIKARON\` by default; deleting the unpacked folder does not delete it. To type `zikaron` in any terminal, turn on "Enable the zikaron command" in the app's Settings > Command line and AI control, which adds the command line's folder to this user's `PATH`. The installer: double-click it and install for all users or for yourself; it adds "Zikaron" to the Start menu and, by default, its folder to `PATH` ("Enable the zikaron command" then shows "Provided by the installed package"; left unchosen, it says the command is not on PATH and that running the installer again adds it). It is unsigned too, with the same prompts, and Smart App Control blocks it. To upgrade, install the new version (with the window open, the installer asks you to close it); uninstall it in Settings › Apps, which keeps the machine data.

**Android.** The app comes as an APK only, not from an app store. Check the SHA-256 with `sha256sum <file>` first, then check with `apksigner verify --print-certs <file>` from the Android SDK that the signing certificate's SHA-256 is the one the release page gives. Open the APK from a browser or a file manager to install it; the system asks you to allow installs from that source. Google has tightened installs of apps from developers whose identity it has not verified: on a managed device the first install needs developer mode, a day's wait, and a biometric or screen-lock confirmation, once only. A debug-signed package and a release-signed one do not install over each other, so uninstall before changing between them; uninstalling deletes everything the app holds, so first export a whole-machine backup and the kept originals under "Settings › Local data". Chapter 13 of the manual covers what differs from the desktop app.

The user manual is in [`docs/manual/`](docs/manual/) ([English](docs/manual/MANUAL-en.md),
[中文](docs/manual/MANUAL-zh.md)).

What changed in each version is in [`CHANGELOG.en.md`](CHANGELOG.en.md).

The command line's output shapes, exit codes and flags are in [`CLI-SCHEMA.md`](CLI-SCHEMA.md).

## Build from source

Rust 1.97.1 (pinned by `rust-toolchain.toml`; rustup picks it up by itself), 2024 edition.

On Linux, install the build dependencies first (Debian / Ubuntu):

    sudo apt install build-essential pkg-config libxkbcommon-dev libxkbcommon-x11-0 \
      libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev libgl1-mesa-dev \
      xdg-desktop-portal xdg-desktop-portal-gtk

Then build:

    cargo build --release

This produces two binaries:

| Binary | What it is |
|---|---|
| `target/release/app` | The desktop window (packaged as `Zikaron.app` on macOS, as `zikaron-desk` on Linux and as `zikaron-desk.exe` on Windows) |
| `target/release/zikaron` | The command line |

The build also produces a few small programs: `zk1`, `zkk`, `zka`, `zkg` and `zks` for conformance tests and test
drivers, and the packaging tool `zikaron-pack`.

To keep a build from source apart from an installed release, set the environment variable `ZIKARON_DATA` to a folder's
full path before starting it, the same value for the window and the command line.

### Android

You need JDK 17, the Android SDK (platform 35, build-tools 35.0.1), NDK r27c and the Rust target `aarch64-linux-android` (`rustup target add aarch64-linux-android`). With `JAVA_HOME`, `ANDROID_HOME` and `ANDROID_NDK_HOME` set:

    cd android
    ./gradlew --no-daemon assembleRelease

This makes the unsigned `android/target/gradle/app/outputs/apk/release/app-release-unsigned.apk`; `assembleDebug` makes one signed with this machine's debug key. The phone library is in `mobile/` (its own workspace and lock file), the Kotlin host in `android/app/`.

## Test

    cargo test --workspace

The Android unit tests run with `./gradlew testDebugUnitTest` in `android/`; what to walk through on a real phone is in [`docs/android-checklist.md`](docs/android-checklist.md).

## Packaging

| Script | Output |
|---|---|
| `packaging/macos/build.sh [--identity NAME]` | `Zikaron.app` in a `.dmg` and a `.pkg` (macOS) |
| `packaging/linux/build.sh` | Built natively on Linux: `.deb` and AppImage on x86_64; only the `.deb` on aarch64 (the AppImage step stops with an error) |
| `packaging/linux/cross-build.sh` | The same Linux x86_64 packages from another host, with zig and `cargo-zigbuild` |
| `cargo run --release --locked -p zikaron-pack -- windows --out dist` | The Windows x86_64 package folder: window binary, command line, licences, and the installer (`.msi`) made from that folder (built on Windows with the MSVC toolchain; the installer needs WiX 5.0.2 and its UI extension, and `--no-msi` lays out the folder only; `.github/workflows/package-windows.yml` runs exactly this) |
| `cargo run --release --locked -p zikaron-pack -- windows-check --dist dist --out check` | Installs, reinstalls, upgrades, refuses a downgrade of and removes the installer on this Windows machine, for the whole machine and for one user, and writes what it found to `check/windows-check.json` (it changes the machine; the packaging workflow runs it on a throwaway one) |

The macOS and Linux packages land in `dist/`, each with a `SHA256SUMS-<os>-<arch>.txt`; the Windows command lays out
the folder `dist/ZIKARON-<version>-windows-x86_64/` and makes `dist/ZIKARON-<version>-windows-x86_64.msi` from it, with no zip and no checksum file (the zip on the release page is made from that folder). Every package carries the third-party notices (`THIRD-PARTY-LICENSES.txt`, made from `Cargo.lock` for the target) and nothing of the building machine's user name, owners, host or system version.

## Layout

| Path | Contents |
|---|---|
| `crates/zikaron` | The zikaron/1 and zikaron/2 cores: canonical bytes, entries, signatures, audit |
| `crates/zikaron-kit` | The zikaron.kit/1 and zikaron.kit/2 layers: documents, payloads, record kits, grant packages, grant checks |
| `crates/zikaron-face` | The zikaron.face/1 core: names, the five shapes, a key's consent, entries carried with their anchors, the face input and table |
| `crates/zikaron-store` | Ledger storage on disk (standard library only) |
| `crates/zikaron-net` | Transport: one HTTP or HTTPS exchange with a node, a REST API or a remote file (TLS set up in one place), through a proxy when one is set, and the system's proxy configuration script |
| `crates/zikaron-anchor` | Chain access: one question put to several nodes at once and their answers compared, heads and block times, logs, proofs, scanning anchors; JSON-RPC and REST APIs (Etherscan, Blockscout) read as the same questions; sending anchoring transactions |
| `crates/zikaron-webread` | Chain reading for a web page: it judges as `zikaron-anchor` does and itself opens no connection, reads no clock and touches no file; the page hands it what each node answered, and it compares, asks again and gives the answer. The page gives the log indexes along with its nodes: where none of the nodes is a public one, it must not give a preset index, a rule the page keeps itself |
| `crates/zikaron-cli` | The verbs, answers and MCP of the `zikaron` command line (a library; `crates/app` builds the program) |
| `crates/zikaron-glue` | Reading and writing disclosure kits and grant files, ledger mirrors, and conventions the app and the command line share |
| `crates/zikaron-seal` | The sealed layer the app and the command line share: the envelope every local file is sealed in, the key vault, a data folder's sealed ledger, the command line's credential |
| `crates/zikaron-send` | The sender: the exit gate, the queue's lock and steps, signing a batch and waiting for its receipt, finding a record package recipient's key from an address on chain (shared by the app and the command line) |
| `crates/zikaron-together` | Reading every chain at once: each chain read on its own thread within its own time, each handed back as it is read (standard library only) |
| `crates/zikaron-os` | What differs by operating system: system randomness, owner-only files, syncing to disk, a rename that replaces, system proxy settings, where the machine directory is, "Enable the zikaron command", the local channel between the app and the command line |
| `crates/zikaron-pack` | Packaging pieces: the third-party notices generator, the steps that keep the building machine out of a package, building and laying out the Windows package, the Windows installer and its install check, checking the AppImage runtime |
| `crates/zikaron-ui` | The widget library and skin |
| `crates/app` | The desktop app, and the `zikaron` command line program |
| `mobile/` | The phone library: the layer the Android app calls, with its own workspace and lock file |
| `android/` | The Android app's Kotlin host in `android/app/`, and its packaging |
| `base/` | The law texts, their reference implementations, conformance corpora and the registry contract |
| `contracts/` | Registry variants used by tests of the anchoring path |
| `packaging/` | Packaging scripts for macOS and Linux, and the icons |
| `docs/manual/` | The user manual, in English and Chinese |
| `docs/android-checklist.md` | What to walk through on a real phone |
| `CLI-SCHEMA.md` | Output shapes, exit codes, refusals and flags of the command line |

No crate depends on `base/` by path.

## The law

The rules the product follows are in `base/docs/zikaron-v2.md` (the ledger law) and
`base/docs/zikaron-kit-v2.md` (the kit law). The old laws are retired and archived (sha256 `6fd0cff2…`, `7a44c4b3…`);
the v1 core that reads 0.1.x ledger segments is pinned by the digest `0xbecf…` that `zikaron/2` §12.6 embeds, and the
kit/1 core that reads 0.1.x documents stays in the product by `zikaron.kit/2` §10.3.

## License

The specification texts, standard contracts, conformance corpora and
reference implementations under `base/`, wherever the copyright in them
belongs to Kaptonia, are dedicated to the public domain: the copyright
holder, Kaptonia, waives all copyright and related rights in them under
CC0 1.0, see [`LICENSE-CC0`](LICENSE-CC0). The waiver applies whatever
license line a file there carries. Third-party material there is not
covered and keeps its own license: `base/contracts/lib/forge-std` (the
Foundry test library). Code and documents outside `base/` are under the
MIT license, see [`LICENSE`](LICENSE).

The bundled fonts keep their own license
(`crates/zikaron-ui/fonts/OFL-*.txt`).
