use crate::mcp::Table;
use crate::out;

pub static TABLE: Table = Table {
    name: "zikaron",
    withheld: &WITHHELD,
    reads: &READS,
    writes_too: &WRITES_TOO,
    home_optional: &HOME_OPTIONAL,
    as_home: &AS_HOME,
    paths: &PATHS,
    joined: &JOINED,
    sends: &SENDS,
    door_reads: &DOOR_READS,
    alone_home: ALONE_HOME,
    alone_more: &[],
    told,
    says: crate::flagsays::says,
    guide,
};

const WITHHELD: [&str; 2] = ["keygen", crate::verbs_own::BUILD];

const READS: [(&str, &[&str]); 8] = [
    ("show", &[]),
    ("audit", &["out"]),
    ("scan", &["endpoint", crate::verbs_own::LOG_INDEX, "fixture", "basis", "proxy"]),
    ("check-grant", &["proxy", "rest-keys"]),
    ("chain-check", &["proxy", "rest-keys"]),
    ("badge", &["encode"]),
    ("kit-verify", &["ledger", "key"]),
    ("contract", &[]),
];

const DOOR_READS: [&str; 15] = [
    "face-table",
    "face-joined",
    "key-list",
    "vault-backup-peek",
    "vault-status",
    "home-measure",
    "anchor-estimate",
    "chain-list",
    "chain-test",
    "face-consent",
    "publish-check",
    "kit-copies",
    "repo-check",
    "held-list",
    "book-read",
];

const WRITES_TOO: [&str; 1] = ["kit-verify"];

const HOME_OPTIONAL: [&str; 1] = ["kit-verify"];

const AS_HOME: [(&str, &str); 3] = [("scan", "ledger"), ("hand-over", "ledger"), ("take-over", "ledger")];

const PATHS: [(&str, &str); 15] = [
    ("", "ledger"),
    ("", "input"),
    ("", "fragment"),
    ("", "book"),
    ("", "notices"),
    ("show", "path"),
    ("check-grant", "grant"),
    ("chain-check", "hop"),
    ("badge", "decode"),
    ("key-export", "keystore-passphrase-file"),
    ("key-export", "dir"),
    ("vault-backup", "backup-password-file"),
    ("vault-backup", "dir"),
    ("hand-over", "out"),
    ("take-over", "handoff"),
];

const JOINED: [&str; 1] = ["hop"];

const ALONE_HOME: (&str, &str) = ("ledger", zikaron_seal::envelope::LEDGER_DIR);

const SENDS: [&str; 2] = ["anchor", "chain-bridge"];

fn guide() -> &'static str {
    out::say(
        "home 是一个数据目录的路径,多数工具都要。key-list 列出本机身份。存证:history 记下作品,anchor 上链(会花 gas),scan 与 audit 读回核对,kit-export 导出给别人;别人给的用 kit-verify 核。授权:grant 签发,grant-package 导出给对方,revoke 撤销。写好的记录要等 anchor 才上链。",
        "home is the path of a data folder, and most tools need it. key-list lists this machine's identities. To record work: history writes it down, anchor puts it on chain (this spends gas), scan and audit read it back, kit-export hands it over; check what others give you with kit-verify. To license work: grant issues, grant-package exports it to the grantee, revoke takes it back. Nothing written is on chain until anchor.",
    )
}

fn told(tool: &str) -> &'static str {
    let (zh, en) = match tool {
        "history" => ("为文件、文件夹或 git 仓库在此数据目录账本里记存证", "Record files, a folder or a git repository in this home's ledger"),
        "grant" => ("签发一份授权", "Issue a grant"),
        "revoke" => ("撤销一份授权", "Revoke a grant"),
        "annotate" => ("给一条记录添加注记", "Annotate a record"),
        "retract" => ("删除一条记录(写一条撤回)", "Retract a record (write a retraction)"),
        "kit-export" => ("把记录包导出到给定位置;给了接收方即加密给它", "Export a record kit to the given place; given a recipient, encrypt it to them"),
        "anchor" => (
            "上链:发送此数据目录的待上链队列;自动发送时使用此身份的 gas",
            "Anchor: send this home's queue; with sending automatic it spends this identity's gas",
        ),
        "show" => ("读取一条记录", "Show one entry"),
        "audit" => ("核验一本账本", "Audit a ledger"),
        "scan" => ("按此数据目录的链设置读取链上的存证", "Read anchors on chain with this home's chain settings"),
        "check-grant" => ("核验一份授权", "Check a grant"),
        "chain-check" => ("核验一条转授权链", "Check a chain of grants"),
        "badge" => ("解读一份授权码", "Decode a grant code"),
        "kit-verify" => (
            "核验一份记录包、单个记录文件或账本文件夹,加密的经此数据目录打开;给了位置即把记录包的原件取到那里",
            "Verify a record kit, a single record file or a ledger folder, an encrypted one opened through this home; given a place, take a kit's originals out there",
        ),
        "contract" => ("读取命令行的契约:动词、选项与退出码", "Read the command line's contract: verbs, flags and exit codes"),
        "grant-package" => ("把一份授权导出为授权包;给了根地址即加密给它", "Export a grant as a grant package; given a root, encrypt it to its key"),
        "clean" => ("列出或清理本机未加密的导出件", "List or clear this machine's plain exports"),
        "face-table" => ("读取此数据目录身份的面表", "Read this home's face table"),
        "face-home" => ("立链或换世系链:写一条 home 面条目", "Open or move the home chain: write a home face entry"),
        "face-account" => ("关联一个平台账号", "Bind a platform account"),
        "face-key" => ("关联一个地址:同意由该地址的密钥签出并提供,或沿用账本中已有的", "Bind an address: its consent given as that address's key signed it, or the one the ledger holds"),
        "face-name" => ("设置或修改显示名", "Set or change the display name"),
        "face-release" => ("解除一条关联", "Release a binding"),
        "face-reroot" => ("换根:把面移到另一个根,不可撤回", "Move the faces to another root; it can't be undone"),
        "face-origin" => ("承根:写明面从哪个根移来", "Name the root the faces came from"),
        "face-joined" => ("读取 2 个根的面表是否相连", "Read whether 2 roots' face tables are joined"),
        "adopt" => ("把一个已有的明文账本目录原位收编进此数据目录", "Adopt an existing plain ledger folder into this home in place"),
        "mirror-export" => ("过出口闸后把此数据目录账本的镜像导出到给定的上层目录", "Past the exit gate, export this home's ledger mirror into the given folder"),
        "auto-anchor" => ("开启或关闭此数据目录的自动上链", "Turn this home's automatic anchoring on or off"),
        "audit-every" => ("设置自审的间隔秒数", "Set the self-audit interval in seconds"),
        "zone-set" => ("设置显示时间所用的时区", "Set the time zone times are shown in"),
        "proxy-set" => ("设置联网代理", "Set the proxy for reaching nodes"),
        "endpoints-set" => ("设置各条链的 RPC 节点(链号=地址)", "Set each chain's RPC nodes (chain=address)"),
        "cli-path" => ("读取或设置命令行是否在路径中", "Read or set the command line on the path"),
        "key-new" => ("新建一个身份,助记词写入给定的文件", "Make a new identity, its words written to the given file"),
        "key-import" => ("从助记词文件或 keystore 导入一个身份", "Import an identity from a words file or a keystore"),
        "key-list" => ("列出本机的身份", "List the identities on this machine"),
        "key-label" => ("为一个身份命名", "Name an identity"),
        "identity-switch" => ("切换当前身份", "Switch the current identity"),
        "role-switch" => ("切换当前席位", "Switch the current role"),
        "key-export" => ("把当前身份的钥导出为 keystore", "Export the current identity's key as a keystore"),
        "key-delete" => ("删除一个身份", "Delete an identity"),
        "vault-backup-peek" => ("看一份整机备份里有什么", "See what a machine backup holds"),
        "vault-status" => ("读取密钥库的状态", "Read the vault's state"),
        "vault-backup" => ("做一份整机备份", "Make a machine backup"),
        "vault-reset" => ("清空一个没有身份的金库", "Reset a vault that holds no identity"),
        "network-choose" => ("为尚未开账的数据目录选择网络", "Choose the network of a home with no ledger yet"),
        "home-measure" => ("计算此数据目录占用的磁盘空间", "Measure how much disk this home takes"),
        "home-cap" => ("设置此数据目录的容量上限", "Set this home's size cap"),
        "take-writer" => ("改由本机写入此数据目录", "Make this machine the one that writes this home"),
        "ledger-fetch" => ("从整机备份取回此数据目录的账本;遇到冲突时可移走本地的数据目录", "Fetch this home's ledger from a machine backup; on a conflict the local home can be set aside"),
        "home-change" => ("切换到另一个数据目录", "Change to another home"),
        "home-move" => ("把此数据目录移到其他位置", "Move this home elsewhere"),
        "queue-entry" => ("把一条记录排进待上链队列", "Queue an entry for anchoring"),
        "anchor-estimate" => ("估算上链要花的 gas", "Estimate the gas anchoring takes"),
        "anchor-resume" => ("接着等在途的上链", "Resume waiting on the anchoring in flight"),
        "anchor-bump" => ("加价重发一笔在途的上链交易", "Resend an anchoring transaction in flight at a higher fee"),
        "reconcile" => ("把此数据目录账本与链上对账", "Reconcile this home's ledger with the chain"),
        "tail-check" => ("将各角色的数据目录与链上的末尾对照", "Check each role's home against the chain's tail"),
        "self-check" => ("跑一次自检", "Run a self-check"),
        "hand-over" => ("把账本交接出去,写出交接件", "Hand the ledger over, writing a handoff file"),
        "take-over" => ("凭交接件接收一本账本", "Take over a ledger with a handoff file"),
        "chain-list" => ("列出此数据目录添加过的链", "List the chains this home has added"),
        "chain-test" => ("检测一条链上的 3 个合约,不保存", "Check a chain's 3 contracts without saving"),
        "chain-add" => ("添加一条链以查看;3 个合约都通过检测才保存", "Add a chain to watch; saved only when its 3 contracts pass"),
        "chain-remove" => ("移除一条添加来查看的链", "Remove a chain added to watch"),
        "chain-move" => ("把账本的写入换到一条已添加的链上", "Move the ledger's writing to a chain already added"),
        "chain-bridge" => ("经官方桥把 ETH 从一层链存入到已添的二层链;--estimate on 只试算", "Deposit ETH from layer 1 to an added layer-2 chain through its official bridge; --estimate on only prices it"),
        "chain-bridge-list" => ("读取此数据目录的跨链存入及其到账状态;--scan on 从链上找回,--tx 按哈希找回", "Read this home's bridge deposits and whether they arrived; --scan on finds them on chain, --tx finds one by hash"),
        "rest-add" => ("为一条链添加一行 REST API", "Add a REST API row to a chain"),
        "rest-remove" => ("删一条链的一行 REST API", "Remove a REST API row from a chain"),
        "log-index-add" => ("为一条链添加日志索引节点", "Add a log index node to a chain"),
        "log-index-remove" => ("移除一条链的日志索引节点", "Remove a log index node from a chain"),
        "rest-mode" => ("开或关 REST API 模式", "Turn REST API mode on or off"),
        "log-asks" => ("设置节点最大请求数", "Set the most requests per node"),
        "face-consent" => ("用本席的钥签一份同意书", "Sign a consent with this role's key"),
        "publish-set" => ("存发布地址", "Save the published address"),
        "publish-check" => ("将发布地址上的内容与本地记录包比对", "Compare what the published address serves with a local record kit"),
        "kit-copies" => ("列出此数据目录导出的记录包副本", "List this home's exported record kit copies"),
        "kit-link" => ("为一份记录包副本设置链接", "Set the link of a record kit copy"),
        "kit-drop" => ("删一份记录包副本", "Drop a record kit copy"),
        "repo-add" => ("登记一个 git 仓库", "Register a git repository"),
        "repo-check" => ("查看登记的仓库自上次记录以来新增的提交数", "Count the registered repository's commits since the last record"),
        "recheck" => ("清本机已核的事实与发送日志", "Clear this machine's checked facts and send logs"),
        "migrate" => ("把此数据目录的旧法账本升级到现行法:继续完成,或返回已到达的阶段;也可只估算费用", "Upgrade this home's old-law ledger to the law in force: carry on to the end, or return the stage reached; or only estimate the fee"),
        "grants-migrate" => ("把所有可迁的旧授权重签为替代授权,保留独占与条款文档", "Re-sign every grant that can move as its successor, keeping exclusivity and the terms document"),
        "held-import" => ("把授权包导入持有库(一个文件或整个目录)", "Import grant packages into the held vault (one file or a whole folder)"),
        "held-list" => ("列出持有库里的授权", "List the grants in the held vault"),
        "held-review" => ("对着链复审持有库里的授权", "Review the held grants against the chain"),
        "held-upstream" => ("为一份持有的授权设置上游账本目录;不给目录即清除", "Set a held grant's upstream ledger folder; with no folder, clear it"),
        "held-note" => ("给一份持有的授权或它的签发者写本机备注", "Write this machine's note on a held grant or its issuer"),
        "review-every" => ("设置复审的间隔秒数", "Set the review interval in seconds"),
        "book-read" => ("按地址在本机书架上查找他人账本的副本,读取并与链上对照审计", "Find another's ledger copy on this machine's shelf by address, read it and audit it against the chain"),
        "address-remember" => ("把一个地址记进地址簿", "Keep an address in the address book"),
        "address-forget" => ("从地址簿里删一个地址", "Remove an address from the address book"),
        "diligence" => ("对一个地址做尽职调查并与链上对照审计;给了位置即保存快照", "Run diligence on an address and audit it against the chain; given a place, save the snapshot"),
        "face-reseat" => ("把未生效的面条目重新加入队列或重写", "Queue again or rewrite a face entry not seated"),
        _ => ("", ""),
    };
    out::say(zh, en)
}
