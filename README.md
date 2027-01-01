# Zikaron

中文 | [English](README.en.md)

版本 0.2.6

最新预览版 [0.2.6.1](https://github.com/kaptonia/zikaron/releases/tag/v0.2.6.1)（未锚定）

去中心化法权基础设施：<https://kaptonia.github.io/>

`main` 分支是开发中的版本，稳定版在 [`stable`](https://github.com/kaptonia/zikaron/tree/stable) 分支与[发布页](https://github.com/kaptonia/zikaron/releases)。

一个基于 zikaron/2 账本法的应用，有电脑版与安卓手机版。它可以创建一个唯一身份标识，平台账号、链上地址与显示名由身份自己签进账本，任何人只凭链就能读出并核对；在这个身份之下，它保管一本签名的、只增不改的内容哈希账本，把账本锚定到以太坊链上，为已记录的证据和作品签发、核验授权，并核验别人交来的东西。一个应用服务两种角色：记录者，创建身份、记录证据和作品，并授予权利；使用方，持有授权并核验收到的文件。

电脑版的命令行 `zikaron` 提供与窗口相同的账本操作，以及身份与金库、数据目录与网络、上链队列和设置的本机动词，一个动作一个动词。它读写普通的账本文件夹，以及应用导出的账本镜像和记录包；应用加封保存的本机数据，命令行只在应用的「设置 > 命令行与 AI 控制」里打开「经凭据操作」时，带上在那里为它添的程序钥去读写。带 `--home` 时，写入与上链交给正在运行的桌面应用在它自己的数据目录里去做，条目随即出现在窗口里。`zikaron mcp` 让 AI 应用经模型上下文协议（MCP）调用命令行经凭据做得成的每个动词，不交出私钥，须在桌面亲手做的不在内；走的是同样两条路，不另开权限；接入配置在「设置 > 命令行与 AI 控制」的「接入 AI 应用」复制。

## 下载

0.2.6 的安装包（[发布页](https://github.com/kaptonia/zikaron/releases/tag/v0.2.6)）：

| 平台 | 下载 |
|---|---|
| macOS（Apple 芯片，macOS 11 起） | [`ZIKARON-0.2.6-macos-arm64.dmg`](https://github.com/kaptonia/zikaron/releases/download/v0.2.6/ZIKARON-0.2.6-macos-arm64.dmg) · [`.pkg` 安装包](https://github.com/kaptonia/zikaron/releases/download/v0.2.6/ZIKARON-0.2.6-macos-arm64.pkg) |
| Windows 10 / 11（x86_64） | [`ZIKARON-0.2.6-windows-x86_64.msi`](https://github.com/kaptonia/zikaron/releases/download/v0.2.6/ZIKARON-0.2.6-windows-x86_64.msi) · [`zip`](https://github.com/kaptonia/zikaron/releases/download/v0.2.6/ZIKARON-0.2.6-windows-x86_64.zip) |
| Linux（x86_64，glibc 2.31 起） | [`zikaron-desk_0.2.6_amd64.deb`](https://github.com/kaptonia/zikaron/releases/download/v0.2.6/zikaron-desk_0.2.6_amd64.deb) · [`AppImage`](https://github.com/kaptonia/zikaron/releases/download/v0.2.6/ZIKARON-0.2.6-x86_64.AppImage) |
| 安卓（安卓 11 起，64 位 ARM） | [`ZIKARON-0.2.6-android-arm64.apk`](https://github.com/kaptonia/zikaron/releases/download/v0.2.6/ZIKARON-0.2.6-android-arm64.apk) |
| Linux 服务器（只有命令行，静态链接） | [`zikaron-0.2.6-linux-x86_64-musl.tar.gz`](https://github.com/kaptonia/zikaron/releases/download/v0.2.6/zikaron-0.2.6-linux-x86_64-musl.tar.gz) · [`aarch64`](https://github.com/kaptonia/zikaron/releases/download/v0.2.6/zikaron-0.2.6-linux-aarch64-musl.tar.gz) · [`SHA256SUMS-server-linux.txt`](https://github.com/kaptonia/zikaron/releases/download/v0.2.6/SHA256SUMS-server-linux.txt) |
| 源码 | [`zikaron-0.2.6-src.tar.gz`](https://github.com/kaptonia/zikaron/releases/download/v0.2.6/zikaron-0.2.6-src.tar.gz) |

下载后先用 [`SHA256SUMS.txt`](https://github.com/kaptonia/zikaron/releases/download/v0.2.6/SHA256SUMS.txt) 核对 SHA-256，再按下文「安装」一节安装。

## 平台

- Apple 芯片的 macOS（提供安装包）
- x86_64 的 Linux（提供 `.deb` 与 AppImage 安装包）
- x86_64 的 Windows 10 与 11（提供 `.msi` 安装包与 zip 包）
- 安卓 11 起、64 位 ARM 的手机（提供 APK；32 位 ARM 与 x86_64 的安卓机装不上）。目前只在安卓 15 的模拟器（arm64-v8a）上走过，还没有上过真手机

每次推到 `main` 或 `stable` 和每个合并请求，都在 macOS、Linux 与 Windows 上构建并跑 `cargo test --workspace`（`.github/workflows/test.yml`）；在 Windows 实机上走过之前，Windows 一格还不要求通过。安卓版另由 `.github/workflows/android.yml` 编译、打出未签名的发布包并跑单元测试，只在出手机包时手动起。

## 网络

应用内置登记合约的已知部署（`base/zikaron-core/contracts`，一份钉定的构建，运行时 codeHash `0xfa97a1d9b22fab2b52f4e27c9a965b32734c40001b565ab365d05c887118f57d`）：

| 网络 | 链号 | 登记合约 | 起始区块 |
|---|---|---|---|
| 以太坊主网（向导第一项，写入链） | 1 | `0x36Ea8A857a5FE813429d4D9947000C644A88809A` | 26087229 |
| OP Mainnet（向导第一项，添来看） | 10 | `0x36Ea8A857a5FE813429d4D9947000C644A88809A` | 157735914 |
| Base（向导第一项，添来看） | 8453 | `0x36Ea8A857a5FE813429d4D9947000C644A88809A` | 52140621 |
| Sepolia 测试网（测试模式） | 11155111 | `0xC29410B882c4C3b77e33659d2f06ac563e7B08a3` | 11715660 |
| OP Sepolia 测试网（测试模式） | 11155420 | `0x36Ea8A857a5FE813429d4D9947000C644A88809A` | 52436763 |
| Base Sepolia 测试网（测试模式） | 84532 | `0x36Ea8A857a5FE813429d4D9947000C644A88809A` | 74004532 |

在主网、OP Mainnet 与 Base 上锚定要花真实的 ETH 付 gas。每个数据目录有自己的一组链：一条写入链，换过链的还有先前的写入链，另可添几条来看的链，只读不写。首次启动向导与新建、导入身份的「网络」只列「以太坊主网/OP Mainnet/Base」与「自定义」，选第一项即以太坊主网为写入链、OP Mainnet 与 Base 添来看；自定义的链要填链号、节点与三枚合约（登记合约、撤销合约、换钥簿）的地址，逐枚检测通过才存；下面一行「测试模式」开关打开即用 Sepolia、OP Sepolia 与 Base Sepolia 三条测试网，这样建出的数据目录不换链，可以照自定义添自己的链来看；Sepolia 当自定义链填，照别的链用。「设置 > 网络」每条链一组：「添加网络」添 OP Mainnet、Base 或自定义的链，「设为写入链」一键换链，换过去也可换回。Arbitrum One 不预置，照自定义填它即可；从前选过它的数据目录照旧读写。

## 安装

0.2.6 提供 macOS、Linux 与 Windows 的安装包、Windows 的 zip 包、安卓的 APK 和 Linux 服务器用的命令行包，每个包都附带第三方组件许可。

**macOS。** 从 `.dmg` 安装 `Zikaron.app`（拖进「应用程序」），或用 `.pkg` 安装包安装。应用用自签证书（Kaptonia）签名，未经公证。从浏览器下载的文件带有 macOS 的隔离标记，系统会拒绝打开；在较新的 macOS 上，「系统设置 > 隐私与安全性」里的「仍要打开」也不一定有效。先用 `shasum -a 256 <文件>` 核对 SHA-256，再在「终端」里去掉隔离标记：

- 用 dmg：打开 dmg 之前先运行下面这条，再打开 dmg，把 `Zikaron.app` 拖进「应用程序」：

  ```
  xattr -d com.apple.quarantine ~/Downloads/ZIKARON-0.2.6-macos-arm64.dmg
  ```

  如果已经拖进去了，改为运行：

  ```
  xattr -dr com.apple.quarantine /Applications/Zikaron.app
  ```

- 用 pkg：先运行下面这条，再双击安装：

  ```
  xattr -d com.apple.quarantine ~/Downloads/ZIKARON-0.2.6-macos-arm64.pkg
  ```

命令里的路径按你实际下载的位置改。

要求 macOS 11 或更新。命令行在 `Zikaron.app/Contents/MacOS/zikaron`；用 pkg 安装时，另装一份到 `/usr/local/bin/zikaron`；用 dmg 安装时，先把应用拖进「应用程序」，再在应用的「设置 > 命令行与 AI 控制」里打开「启用 zikaron 命令」（它在 `/usr/local/bin` 放一个链接，需要时弹出系统的管理员口令框），即可在终端里直接敲 `zikaron`。

**Linux。** x86_64 用 `.deb`（`sudo apt install ./zikaron-desk_0.2.6_amd64.deb`，把窗口程序 `zikaron-desk` 与命令行 `zikaron` 装进 `/usr/bin`）或 AppImage（`chmod +x` 后直接运行，只启动窗口程序，命令行在包内但不直接暴露，「启用 zikaron 命令」与「接入 AI 应用」在 AppImage 里也不可用；系统没有 FUSE 时加 `--appimage-extract-and-run`）。两者都要求 glibc 2.31 或更新，包没有签名，先用 `sha256sum <文件>` 核对。在 aarch64 的 Linux 上，`packaging/linux/build.sh` 只打得出 `.deb`（AppImage 只为 x86_64 钉定了运行时）；其他架构只能按下文从源码构建。系统文件对话框经由桌面门户，所以要装 `xdg-desktop-portal` 和一个后端，如 `xdg-desktop-portal-gtk`。

**Linux 服务器。** `zikaron-0.2.6-linux-<架构>-musl.tar.gz` 只有命令行 `zikaron`，静态链接，不带窗口、不依赖系统库，x86_64 与 aarch64 各一个；先用 `sha256sum -c SHA256SUMS-server-linux.txt` 核对，解开即用。在这类没有窗口的机器上用 `zikaron vault-init` 建密钥库、以 `--passcode-file` 给口令（见手册「没有窗口的机器」一段）。

**Windows。** x86_64 的 Windows 10 或 11 用安装包 `ZIKARON-0.2.6-windows-x86_64.msi` 或 `ZIKARON-0.2.6-windows-x86_64.zip`，先在 PowerShell 里用 `Get-FileHash <文件> -Algorithm SHA256` 核对 SHA-256。zip 包：解压到任意文件夹，双击 `zikaron-desk.exe` 即开，命令行是同一文件夹里的 `zikaron.exe`（要在终端里运行，双击它会一闪而过）。不用安装，也不需另装运行库。程序没有签名，首次打开时 Windows 会提示「Windows 已保护你的电脑」，按「更多信息」再按「仍要运行」。Windows 11 开着「智能应用控制」时，未签名的程序会被直接拦下、不能单独放行，要先在「Windows 安全中心 › 应用和浏览器控制 › 智能应用控制设置」里关掉它。机器数据默认在 `%LOCALAPPDATA%\ZIKARON\`，删掉解压的文件夹不会删掉它。要在任何终端里直接敲 `zikaron`，在应用的「设置 > 命令行与 AI 控制」里打开「启用 zikaron 命令」，它把命令行所在的文件夹加进本用户的 `PATH`。安装包：双击安装，可为所有用户或只为自己装，开始菜单添「Zikaron」，默认把安装目录加进 `PATH`（「启用 zikaron 命令」随之显示「已由安装包提供」；没勾这一项的，它显示命令没有加入 PATH、重新运行安装包可添加）；同样没有签名，提示与放行同上，开着「智能应用控制」时装不上。升级直接装新版（窗口开着时安装程序会请你先关掉它），在「设置 › 应用」里卸载，机器数据留着。

**安卓。** 只发 APK，不上应用商店。先用 `sha256sum <文件>` 核对 SHA-256，再用 Android SDK 的 `apksigner verify --print-certs <文件>` 核对签名证书的 SHA-256 与发布页写的相同。用浏览器或文件管理器打开 APK 安装，系统会要你允许这个来源安装应用。Google 对未经身份核验的开发者的应用收紧了安装：受管的机器上头一次装要先打开开发者模式、等一天，再用生物识别或锁屏口令确认，只做一次。调试签的包与发布签的包互相覆盖不了，换用另一种之前先卸载；卸载会删掉应用里的全部数据，先在「设置 › 本机数据」导出整机备份与签入的原件。与电脑版的不同见手册第 13 章。

用户手册在 [`docs/manual/`](docs/manual/)（[中文](docs/manual/MANUAL-zh.md)、[English](docs/manual/MANUAL-en.md)）。

各版本的更新见 [`CHANGELOG.md`](CHANGELOG.md)。

命令行的输出形状、退出码和参数见 [`CLI-SCHEMA.md`](CLI-SCHEMA.md)。

## 从源码构建

Rust 1.97.1（由 `rust-toolchain.toml` 钉定，rustup 会自动取用），2024 edition。

在 Linux 上先装构建依赖（Debian / Ubuntu）：

    sudo apt install build-essential pkg-config libxkbcommon-dev libxkbcommon-x11-0 \
      libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev libgl1-mesa-dev \
      xdg-desktop-portal xdg-desktop-portal-gtk

然后构建：

    cargo build --release

会产出两个程序：

| 程序 | 是什么 |
|---|---|
| `target/release/app` | 桌面窗口（在 macOS 上打包为 `Zikaron.app`，在 Linux 上为 `zikaron-desk`，在 Windows 上为 `zikaron-desk.exe`） |
| `target/release/zikaron` | 命令行 |

构建还会产出几个小程序：一致性测试与测试驱动用的 `zk1`、`zkk`、`zka`、`zkg`、`zks`，以及打包工具 `zikaron-pack`。

要让源码版与装好的正式版各用各的数据，启动前把环境变量 `ZIKARON_DATA` 设成一个文件夹的完整路径，窗口与命令行设同一个值。

### 安卓

要 JDK 17、Android SDK（平台 35、build-tools 35.0.1）、NDK r27c 与 Rust 的 `aarch64-linux-android` 目标（`rustup target add aarch64-linux-android`）。设好 `JAVA_HOME`、`ANDROID_HOME` 与 `ANDROID_NDK_HOME` 后：

    cd android
    ./gradlew --no-daemon assembleRelease

出未签名的 `android/target/gradle/app/outputs/apk/release/app-release-unsigned.apk`；`assembleDebug` 出用本机调试钥签的包。手机库在 `mobile/`（自带工作区与锁档），Kotlin 宿主在 `android/app/`。

## 测试

    cargo test --workspace

安卓的单元测试在 `android/` 下跑 `./gradlew testDebugUnitTest`；要在真手机上走的，见 [`docs/android-checklist.md`](docs/android-checklist.md)。

## 打包

| 脚本 | 产出 |
|---|---|
| `packaging/macos/build.sh [--identity NAME]` | 装在 `.dmg` 里的 `Zikaron.app` 和一个 `.pkg`（macOS） |
| `packaging/linux/build.sh` | 在 Linux 上本机构建：x86_64 出 `.deb` 和 AppImage；aarch64 只出 `.deb`（AppImage 一步报错停下） |
| `packaging/linux/cross-build.sh` | 在别的主机上用 zig 和 `cargo-zigbuild` 交叉打出同样的 Linux x86_64 包 |
| `cargo run --release --locked -p zikaron-pack -- windows --out dist` | Windows x86_64 包的文件夹：窗口程序、命令行、许可，以及由这个文件夹做出的安装包 `.msi`（在 Windows 上用 MSVC 工具链构建；做安装包要 WiX 5.0.2 与它的 UI 扩展，不装可加 `--no-msi` 只排文件夹；`.github/workflows/package-windows.yml` 即调这一条） |
| `cargo run --release --locked -p zikaron-pack -- windows-check --dist dist --out check` | 在这台 Windows 上装、重装、升级、拒降级、卸载安装包，分为整机与单用户两种，所见写进 `check/windows-check.json`（会改这台机器，打包工作流在一次性的机器上跑它） |

macOS 与 Linux 的包落在 `dist/`，各附一份 `SHA256SUMS-<系统>-<架构>.txt`；Windows 那一条命令排出文件夹 `dist/ZIKARON-<版本>-windows-x86_64/` 并由它做出 `dist/ZIKARON-<版本>-windows-x86_64.msi`，不打 zip，也不出校验和文件（发布页上的 zip 由这个文件夹压成）。每个包都带第三方许可声明（`THIRD-PARTY-LICENSES.txt`，按目标平台从 `Cargo.lock` 现生），不带构建机的用户名、属主、主机或系统版本。

## 目录

| 路径 | 内容 |
|---|---|
| `crates/zikaron` | zikaron/1 与 zikaron/2 两核：规范字节、条目、签名、审计 |
| `crates/zikaron-kit` | zikaron.kit/1 与 zikaron.kit/2 两层：文书、载荷、记录包、授权包、授权核验 |
| `crates/zikaron-face` | zikaron.face/1 的核：名字、五形、钥之同意、带原文的锚、面输入与面表 |
| `crates/zikaron-store` | 账本的盘上存储（只用标准库） |
| `crates/zikaron-net` | 传输：到节点、REST API 与远端档的一趟 HTTP/HTTPS 问答（TLS 配置只此一处），设了代理时经代理，以及系统的代理配置脚本 |
| `crates/zikaron-anchor` | 链访问：一问同时问多个节点并比对各家的答、链头与区块时刻、日志、证明、扫描锚，JSON-RPC 与 REST API（Etherscan、Blockscout）译成同一套问答，发送锚定交易 |
| `crates/zikaron-webread` | 网页里用的读链：判法与 `zikaron-anchor` 相同，自己不联网、不看钟、不读写文件；页面把各台节点的回答交给它，它比对、重问、给结论。用哪几台日志索引由页面随节点表给：一台公共节点都没有时不要给预置的索引，这一条由页面自己守 |
| `crates/zikaron-cli` | 命令行 `zikaron` 的动词、答与 MCP（库；可执行件由 `crates/app` 编出） |
| `crates/zikaron-glue` | 披露包与授权文件的读写、账本镜像，以及应用与命令行共用的约定 |
| `crates/zikaron-seal` | 应用与命令行共用的封存层：每个本机文件的加封、密钥库、数据目录里加封的账本、命令行的凭据 |
| `crates/zikaron-send` | 发件：出口闸、待上链队列的锁与各步、签发一批并等回执、凭地址在链上找记录包接收方的公钥（应用与命令行共用） |
| `crates/zikaron-together` | 各链同时读：每条链在自己的线程上读、各有时限，读完一条交回一条（只用标准库） |
| `crates/zikaron-os` | 随操作系统而异的几样：系统随机数、只本人可读写的文件、落盘同步、替换式改名、系统代理设置、机器目录的位置、「启用 zikaron 命令」、应用与命令行之间的本机通道 |
| `crates/zikaron-pack` | 打包件：第三方许可声明生成器、让包里不带构建机信息的几步、Windows 包的构建与排布、Windows 安装包与它的安装自检、AppImage 运行时的核对 |
| `crates/zikaron-ui` | 组件库与外观 |
| `crates/app` | 桌面应用，连同命令行可执行件 `zikaron` |
| `mobile/` | 手机库：安卓版调用的那一层，自带工作区与锁档 |
| `android/` | 安卓版的 Kotlin 宿主 `android/app/` 与打包 |
| `base/` | 法文本、其参考实现、一致性语料和登记合约 |
| `contracts/` | 锚定路径测试用的登记合约变体 |
| `packaging/` | macOS 与 Linux 的打包脚本与图标 |
| `docs/manual/` | 用户手册，中英两份 |
| `docs/android-checklist.md` | 安卓版在真手机上要走的清单（英文） |
| `CLI-SCHEMA.md` | 命令行的输出形状、退出码、拒因和参数 |

没有任何 crate 按路径依赖 `base/`。

## 法

产品遵循的规则在 `base/docs/zikaron-v2.md`（账本法）和 `base/docs/zikaron-kit-v2.md`（kit 法）；旧法已退场存档（sha256 `6fd0cff2…`、`7a44c4b3…`）；读 0.1.x 账段的 v1 核由 `zikaron/2` §12.6 所嵌摘要 `0xbecf…` 钉，读 0.1.x 文书的 kit/1 核照 `zikaron.kit/2` §10.3 留在产品里。

## 许可

`base/` 下的规范文本、标准合约、一致性语料与参考实现，凡版权属 Kaptonia 的，由版权人 Kaptonia 以 CC0 1.0 放弃全部著作权及相关权利，归入公有领域，见 [`LICENSE-CC0`](LICENSE-CC0)；各档内若另有许可标注，此项放弃仍然适用。其中的第三方材料不在此列，保留其原有许可：`base/contracts/lib/forge-std`（Foundry 测试库）。`base/` 之外的代码与文档以 MIT 许可，见 [`LICENSE`](LICENSE)。

随附的字体保留各自的许可（`crates/zikaron-ui/fonts/OFL-*.txt`）。
