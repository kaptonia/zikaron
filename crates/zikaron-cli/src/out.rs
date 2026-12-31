use crate::codes::{Exit, Key, Reason};
use std::io::Write;
use zikaron::json::{self, Value};

pub struct Answer {
    pub exit: Exit,
    pub value: Value,
    pub told: Option<String>,
}

impl Answer {
    pub fn telling(self, line: String) -> Answer {
        Answer { told: Some(line), ..self }
    }

    pub fn told_after(self, line: String) -> Answer {
        let told = match self.told {
            Some(t) if !t.is_empty() => format!("{t}\n{line}"),
            _ => line,
        };
        Answer { told: Some(told), ..self }
    }

    pub fn with(self, members: Vec<(Key, Value)>) -> Answer {
        let value = match self.value {
            Value::Obj(mut ms) => {
                ms.extend(members.into_iter().map(|(k, v)| (k.as_str().to_string(), v)));
                Value::Obj(ms)
            }
            other => other,
        };
        Answer { value, ..self }
    }
}

pub(crate) fn obj(members: Vec<(Key, Value)>) -> Value {
    Value::Obj(
        members
            .into_iter()
            .map(|(k, v)| (k.as_str().to_string(), v))
            .collect(),
    )
}

pub fn s(x: &str) -> Value {
    Value::Str(x.to_string())
}

pub fn shaped(exit: Exit, reason: Option<Reason>, members: Vec<(String, Value)>) -> Answer {
    let mut ms = vec![(Key::Ok.as_str().to_string(), Value::Bool(exit == Exit::Affirmed))];
    if let Some(r) = reason {
        ms.push((Key::Reason.as_str().to_string(), s(r.as_str())));
    }
    ms.extend(members.into_iter().filter(|(k, _)| k != Key::Ok.as_str() && k != Key::Reason.as_str()));
    Answer { exit, value: Value::Obj(ms), told: None }
}

fn named(members: Vec<(Key, Value)>) -> Vec<(String, Value)> {
    members.into_iter().map(|(k, v)| (k.as_str().to_string(), v)).collect()
}

pub fn affirmed(members: Vec<(Key, Value)>) -> Answer {
    shaped(Exit::Affirmed, None, named(members))
}

pub fn denied(reason: Reason, members: Vec<(Key, Value)>) -> Answer {
    at(Exit::Denied, reason, members)
}

pub fn partial(reason: Reason, members: Vec<(Key, Value)>) -> Answer {
    at(Exit::Partial, reason, members)
}

pub fn unanswered(reason: Reason, members: Vec<(Key, Value)>) -> Answer {
    let asked = members.iter().find_map(|(k, v)| match (k, v) {
        (Key::Detail, Value::Str(d)) => zikaron_anchor::rpc::proxy_credentials_of(d),
        _ => None,
    });
    match asked {
        Some(given) => {
            let (token, said) = if given { ("PROXY_CREDENTIALS_REFUSED", Said::ProxyCredentialsRefused) } else { ("PROXY_CREDENTIALS_MISSING", Said::ProxyCredentialsMissing) };
            let mut ms = members;
            if reason == Reason::Unreachable && !ms.iter().any(|(k, _)| *k == Key::Token) {
                ms.push((Key::Token, s(token)));
            }
            at(Exit::Unanswered, reason, ms).telling(said.text().to_string())
        }
        None => match zikaron_anchor::rpc::script_trouble_last().filter(|_| reason == Reason::Unreachable) {
            Some(x) => at(Exit::Unanswered, reason, members).telling(script_line(x)),
            None => at(Exit::Unanswered, reason, members),
        },
    }
}

pub fn over_asks_line() -> String {
    let (what, next) = (zikaron_glue::book::OVER_ASKS_WORDS, zikaron_glue::book::OVER_ASKS_NEXT_WORDS);
    format!("{} {}", say(what.0, what.1), say(next.0, next.1))
}

fn script_line(x: zikaron_anchor::rpc::PacTrouble) -> String {
    match x {
        zikaron_anchor::rpc::PacTrouble::RemoteHttp => Said::PacRemoteHttp.text().to_string(),
        zikaron_anchor::rpc::PacTrouble::Unfetched => Said::PacUnfetched.text().to_string(),
        other => Said::PacFailed.text().replace("{0}", other.code()),
    }
}

fn at(exit: Exit, reason: Reason, members: Vec<(Key, Value)>) -> Answer {
    shaped(exit, Some(reason), named(members))
}

pub fn verbatim(exit: Exit, value: Value) -> Answer {
    Answer { exit, value, told: None }
}

pub fn tell(said: Said) {
    eprintln!("{}", said.text());
}

static LATER: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

pub fn tell_later(line: &str) {
    LATER.lock().unwrap_or_else(|e| e.into_inner()).push(line.to_string());
}

fn told_after() {
    for line in std::mem::take(&mut *LATER.lock().unwrap_or_else(|e| e.into_inner())) {
        eprintln!("{line}");
    }
}

pub fn emit(a: Answer) -> ! {
    if let Some(line) = &a.told {
        eprintln!("{line}");
    }
    told_after();
    let code = a.exit.code();
    let bytes = json::canon_bytes(&a.value);
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(&bytes);
    let _ = out.flush();
    drop(out);
    std::process::exit(code as i32)
}

pub fn frame(v: &Value) {
    let mut bytes = json::canon_bytes(v);
    const ERROR_CODE: &[u8] = b"{\"error\":{\"code\":";
    if v.member("error").and_then(|e| e.member("code")).is_some() && bytes.starts_with(ERROR_CODE) {
        bytes.insert(ERROR_CODE.len(), b'-');
    }
    bytes.push(b'\n');
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(&bytes);
    let _ = out.flush();
}

pub fn finish() -> ! {
    told_after();
    let _ = std::io::stdout().lock().flush();
    std::process::exit(Exit::Affirmed.code() as i32)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Zh,
    En,
}

pub fn lang_of(var: impl Fn(&str) -> Option<String>) -> Lang {
    let set = ["LC_ALL", "LC_MESSAGES", "LANG", "LANGUAGE"].iter().find_map(|k| var(k).map(|v| v.trim().to_string()).filter(|v| !v.is_empty()));
    match set {
        Some(v) if v.split(':').next().unwrap_or("").to_ascii_lowercase().starts_with("zh") => Lang::Zh,
        _ => Lang::En,
    }
}

pub fn lang() -> Lang {
    static L: std::sync::OnceLock<Lang> = std::sync::OnceLock::new();
    *L.get_or_init(|| lang_of(|k| std::env::var(k).ok()))
}

pub fn pick(zh: String, en: String) -> String {
    match lang() {
        Lang::Zh => zh,
        Lang::En => en,
    }
}

pub fn say(zh: &'static str, en: &'static str) -> &'static str {
    match lang() {
        Lang::Zh => zh,
        Lang::En => en,
    }
}

pub fn address_said(url: &str) -> Said {
    match zikaron_anchor::rpc::read_address(url) {
        Err(zikaron_anchor::rpc::NotAnAddress::Port) => Said::EndpointPort,
        Err(zikaron_anchor::rpc::NotAnAddress::Scheme) | Ok(_) => Said::EndpointScheme,
        Err(_) => Said::EndpointAddress,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Subject {
    Program,
    Variable(&'static str),
    Flags(Vec<&'static str>),
    Placed { at: usize, bytes: usize },
    Endpoint { at: usize, chain: u64, bytes: usize },
    Unplaced { bytes: usize },
}

impl Subject {
    pub fn flag(name: &'static str) -> Subject {
        Subject::Flags(vec![name])
    }

    pub fn spelled(&self) -> String {
        match self {
            Subject::Program => "zikaron".to_string(),
            Subject::Variable(name) => (*name).to_string(),
            Subject::Flags(names) => names.iter().map(|n| format!("--{n}")).collect::<Vec<_>>().join(" "),
            Subject::Placed { at, bytes } => format!("#{at} ({bytes} bytes)"),
            Subject::Endpoint { at, chain, bytes } => format!("#{at} ({chain}= + {bytes} bytes)"),
            Subject::Unplaced { bytes } => format!("({bytes} bytes)"),
        }
    }
}

static ARGUMENTS: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

pub fn keep_arguments(args: Vec<String>) {
    *ARGUMENTS.lock().unwrap_or_else(|e| e.into_inner()) = args;
}

pub fn typed(word: &str) -> Subject {
    let kept = ARGUMENTS.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let args = kept.as_slice();
    if let Some(i) = args.iter().position(|a| a == word || a.split('=').any(|piece| piece == word)) {
        return Subject::Placed { at: i + 1, bytes: args[i].len() };
    }
    let sep = |b: u8| b == b'/' || b == b'\\';
    let under = |a: &String| {
        !a.is_empty() && word.len() > a.len() && word.starts_with(a.as_str()) && (a.bytes().last().is_some_and(sep) || sep(word.as_bytes()[a.len()]))
    };
    match args.iter().enumerate().filter(|(_, a)| under(a)).max_by_key(|(_, a)| a.len()) {
        Some((i, a)) => Subject::Placed { at: i + 1, bytes: a.len() },
        None => Subject::Unplaced { bytes: word.len() },
    }
}

pub fn unechoed_endpoint(at: usize, spec: &str) -> Subject {
    use zikaron_anchor::rpc::{endpoint_spec, NotAnEndpoint};
    let chain = match endpoint_spec(spec) {
        Ok((c, _)) => Some(c),
        Err(NotAnEndpoint::NoAddress) => spec.split_once('=').and_then(|(c, _)| c.trim().parse::<u64>().ok()),
        Err(_) => None,
    };
    match (chain, spec.split_once('=')) {
        (Some(chain), Some((_, address))) => Subject::Endpoint { at, chain, bytes: address.len() },
        _ => Subject::Placed { at, bytes: spec.len() },
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Said {
    Usage,
    NotAVerb,
    NotAFlag,
    NeedsValue,
    NotThisVerbsFlag,
    Repeated,
    Missing,
    OneOf,
    AnyOf,
    NotInt,
    KeyNotHex,
    KeyOutOfRange,
    Unreadable,
    NotJson,
    NotLawJson,
    NotUtf8,
    Sealed,
    EndpointShape,
    EndpointScheme,
    ProxyShape,
    NeedEndpoint,
    OneEndpoint,
    ChainIdNotInt,
    NotHex,
    Not32,
    Not20,
    RpcNotObject,
    FormWord,
    NeedHashOrCalldata,
    FileShape,
    EntryNotId,
    SeqPrevPair,
    OneChainNodes,
    NotWithFixture,
    EndpointPort,
    EndpointAddress,
    RestRowChain,
    RestRowBase,
    PastIntCeiling,
    KeyFileOpen,
    NotWithHome,
    FileOnDesktop,
    DesktopLocked,
    DoorAlone,
    DesktopClosed,
    DoorPathLong,
    DoorNotYou,
    DoorBroken,
    NoMachine,
    DataNotAbsolute,
    OnDesktop,
    Queued,
    SealedNoKey,
    CredentialExpired,
    CredentialMissing,
    CredentialShape,
    HomeHeld,
    HomeOtherMachine,
    Adopted,
    AsWord,
    OriginalsWord,
    PackageOriginalsWord,
    YesWord,
    OriginalsHomeOnly,
    NotAHome,
    HandedOff,
    HandoffFile,
    HandoffNotBack,
    HandoffAhead,
    HandoffNotOneLine,
    RecordsNotAll,
    NoRecords,
    WorkNotMatched,
    EntriesNotAll,
    EntriesNeedLedger,
    NoWriterLock,
    NoMachineKept,
    NotARecord,
    OnChain,
    ProxyCredentialsMissing,
    ProxyCredentialsRefused,
    PacRemoteHttp,
    PacUnfetched,
    PacFailed,
    AnchorFolderSays,
    HomeSettingsSay,
    SendRefused,
    OwedUnread,
    BroadcastRefused,
    ReadOnly,
    McpAbsolute,
    McpNotAParameter,
    McpNotText,
    McpNotTexts,
    McpNoProgram,
    McpNotThroughDesktop,
    AddressedBoth,
    AddressedFolder,
    AddressedKeyShape,
    OnlyWithTo,
    ChainNotDeployed,
    AddressedNeedsKey,
    AddressedElsewhere,
    AddressedGrantElsewhere,
    LedgerNotHome,
    NoticesUnread,
    AnchorsUnread,
    NoticesTwice,
    FaceRefused,
    FaceChains,
    CredentialPassMissing,
    CredentialPassUnknown,
    PinWrong,
    LockedOut,
    NoVault,
    BuildContinues,
    TailUnchecked,
    LedgerElsewhere,
    OnOff,
    ZoneWord,
    NotAMachine,
    NoDesk,
    SecretFileOpen,
    SecretTooLong,
    SecretExists,
    RoleWord,
    OnlyWithKeystore,
    NetworkWord,
    PresetWord,
    EndpointOtherChain,
    ConflictWord,
    FlagHomeOnly,
    NotWithHomeFlags,
    AddressThroughHome,
    AddressNoOriginals,
    LooseNoOriginals,
    DirIsRepo,
    DayShape,
    DaysBackwards,
    ForChar(char),
    NotRepo,
}

pub(crate) fn file_on_desktop(verb: &str, flag: &str) -> bool {
    verb == "kit-export" && flag == "file"
}

impl Said {
    pub const ALL: [Said; 141] = [
        Said::Usage,
        Said::NotAVerb,
        Said::NotAFlag,
        Said::NeedsValue,
        Said::NotThisVerbsFlag,
        Said::Repeated,
        Said::Missing,
        Said::OneOf,
        Said::AnyOf,
        Said::NotInt,
        Said::KeyNotHex,
        Said::KeyOutOfRange,
        Said::Unreadable,
        Said::NotJson,
        Said::NotLawJson,
        Said::NotUtf8,
        Said::Sealed,
        Said::EndpointShape,
        Said::EndpointScheme,
        Said::ProxyShape,
        Said::NeedEndpoint,
        Said::OneEndpoint,
        Said::ChainIdNotInt,
        Said::NotHex,
        Said::Not32,
        Said::Not20,
        Said::RpcNotObject,
        Said::FormWord,
        Said::NeedHashOrCalldata,
        Said::FileShape,
        Said::EntryNotId,
        Said::SeqPrevPair,
        Said::OneChainNodes,
        Said::NotWithFixture,
        Said::EndpointPort,
        Said::EndpointAddress,
        Said::RestRowChain,
        Said::RestRowBase,
        Said::PastIntCeiling,
        Said::KeyFileOpen,
        Said::NotWithHome,
        Said::FileOnDesktop,
        Said::DesktopLocked,
        Said::DoorAlone,
        Said::DesktopClosed,
        Said::DoorPathLong,
        Said::DoorNotYou,
        Said::DoorBroken,
        Said::NoMachine,
        Said::DataNotAbsolute,
        Said::OnDesktop,
        Said::Queued,
        Said::SealedNoKey,
        Said::CredentialExpired,
        Said::CredentialMissing,
        Said::CredentialShape,
        Said::HomeHeld,
        Said::HomeOtherMachine,
        Said::Adopted,
        Said::AsWord,
        Said::OriginalsWord,
        Said::PackageOriginalsWord,
        Said::YesWord,
        Said::OriginalsHomeOnly,
        Said::NotAHome,
        Said::HandedOff,
        Said::HandoffFile,
        Said::HandoffNotBack,
        Said::HandoffAhead,
        Said::HandoffNotOneLine,
        Said::RecordsNotAll,
        Said::NoRecords,
        Said::WorkNotMatched,
        Said::EntriesNotAll,
        Said::EntriesNeedLedger,
        Said::NoWriterLock,
        Said::NoMachineKept,
        Said::NotARecord,
        Said::OnChain,
        Said::ProxyCredentialsMissing,
        Said::ProxyCredentialsRefused,
        Said::PacRemoteHttp,
        Said::PacUnfetched,
        Said::PacFailed,
        Said::AnchorFolderSays,
        Said::HomeSettingsSay,
        Said::SendRefused,
        Said::OwedUnread,
        Said::BroadcastRefused,
        Said::ReadOnly,
        Said::McpAbsolute,
        Said::McpNotAParameter,
        Said::McpNotText,
        Said::McpNotTexts,
        Said::McpNoProgram,
        Said::McpNotThroughDesktop,
        Said::AddressedBoth,
        Said::AddressedFolder,
        Said::AddressedKeyShape,
        Said::OnlyWithTo,
        Said::ChainNotDeployed,
        Said::AddressedNeedsKey,
        Said::AddressedElsewhere,
        Said::AddressedGrantElsewhere,
        Said::LedgerNotHome,
        Said::NoticesUnread,
        Said::AnchorsUnread,
        Said::NoticesTwice,
        Said::FaceRefused,
        Said::FaceChains,
        Said::CredentialPassMissing,
        Said::CredentialPassUnknown,
        Said::PinWrong,
        Said::LockedOut,
        Said::NoVault,
        Said::BuildContinues,
        Said::TailUnchecked,
        Said::LedgerElsewhere,
        Said::OnOff,
        Said::ZoneWord,
        Said::NotAMachine,
        Said::NoDesk,
        Said::SecretFileOpen,
        Said::SecretTooLong,
        Said::SecretExists,
        Said::RoleWord,
        Said::OnlyWithKeystore,
        Said::NetworkWord,
        Said::PresetWord,
        Said::EndpointOtherChain,
        Said::ConflictWord,
        Said::FlagHomeOnly,
        Said::NotWithHomeFlags,
        Said::AddressThroughHome,
        Said::AddressNoOriginals,
        Said::LooseNoOriginals,
        Said::DirIsRepo,
        Said::DayShape,
        Said::DaysBackwards,
        Said::ForChar(' '),
        Said::NotRepo,
    ];

    pub fn words(self) -> (&'static str, &'static str) {
        match self {
            Said::Usage => (crate::args::usage(), crate::args::usage()),
            Said::NotAVerb => ("不是一个动词", "not a verb"),
            Said::NotAFlag => ("不是 --名字 的形", "not in the form --name"),
            Said::NeedsValue => ("此选项需要一个值", "this flag needs a value"),
            Said::NotThisVerbsFlag => ("不在此动词的选项列表中", "not among this verb's flags"),
            Said::Repeated => ("给了不止一次", "given more than once"),
            Said::Missing => ("缺少此选项", "this flag is missing"),
            Said::OneOf => ("这些选项中须恰好给出一个", "exactly one of these flags is wanted"),
            Said::AnyOf => ("这些选项中须至少给出一个", "at least one of these flags is wanted"),
            Said::NotInt => ("不是一个整数", "not an integer"),
            Said::KeyNotHex => ("不是 64 位十六进制", "not 64 hex digits"),
            Said::KeyOutOfRange => ("不在曲线的范围里", "not within the curve's range"),
            Said::Unreadable => ("无法读取", "cannot be read"),
            Said::NotJson => ("不是 JSON", "not JSON"),
            Said::NotLawJson => ("不是法 §3.5 收的 JSON", "not JSON the law takes (§3.5)"),
            Said::NotUtf8 => ("参数不是合法 UTF-8", "an argument is not valid UTF-8"),
            Said::Sealed => ("已锁定:这是 Zikaron 加密保存的本机数据;命令行只能凭凭据读取桌面所管数据目录的账本", "Locked: this is local data Zikaron keeps sealed; the command line reads it only as the ledger of a home the desktop keeps, with the credential"),
            Said::EndpointShape => ("--endpoint 的形是 <链号>=<url>", "--endpoint is <chain id>=<url>"),
            Said::EndpointScheme => ("端点只认 http:// 或 https:// 地址", "an endpoint is an http:// or https:// address"),
            Said::ProxyShape => ("--proxy 取 system、none 或代理地址", "--proxy takes system, none or a proxy address"),
            Said::NeedEndpoint => ("至少需要一个 --endpoint <链号>=<url>", "at least one --endpoint <chain id>=<url> is wanted"),
            Said::OneEndpoint => ("anchor 只向一条链发送,各 --endpoint 须为同一链号", "anchor sends to one chain: every --endpoint names the same chain"),
            Said::ChainIdNotInt => ("链号不是十进制整数", "the chain id is not a decimal integer"),
            Said::NotHex => ("不是十六进制", "not hex"),
            Said::Not32 => ("不是 32 字节", "not 32 bytes"),
            Said::Not20 => ("不是 20 字节", "not 20 bytes"),
            Said::RpcNotObject => ("录制的 rpc 不是对象", "the recording's rpc is not an object"),
            Said::FormWord => ("--form 只认 registry", "--form takes registry"),
            Said::NeedHashOrCalldata => ("至少需要一个 --hash,或一段 --calldata", "at least one --hash, or a --calldata, is wanted"),
            Said::FileShape => ("--file 的形是 <包内路径>=<盘上的路>", "--file is <path in the bundle>=<path on disk>"),
            Said::EntryNotId => ("不是 64 位小写十六进制", "not 64 lowercase hex digits"),
            Said::SeqPrevPair => ("--seq 与 --prev 须同时给出或同时不给", "--seq and --prev go together or not at all"),
            Said::OneChainNodes => ("所给节点须属于同一条链", "the nodes given must all serve one chain"),
            Said::NotWithFixture => ("读取录制时不接受此选项", "a run over recordings does not take this flag"),
            Said::EndpointPort => ("端点地址的端口须为 0 至 65535 之间的整数", "an endpoint's port must be a whole number from 0 to 65535"),
            Said::EndpointAddress => ("不是一处端点地址(主机缺、方括号里不是 IPv6 地址，或带了用户名或空白)", "not an endpoint address (no host, a bracket that is not an IPv6 address, or a user name or white space in it)"),
            Said::RestRowChain => ("REST 行 #rest= 后的链号与 <链号>= 不同", "a REST row's chain after #rest= is not the <chain id>= it is given for"),
            Said::RestRowBase => ("REST 行的 Base URL 只认 https://，不带查询与片段", "a REST row's Base URL is https:// with no query or fragment"),
            Said::PastIntCeiling => ("过了整数上界 9007199254740991", "past the whole-number ceiling 9007199254740991"),
            Said::KeyFileOpen => ("该密钥文件可被其他账户读取(只允许本人可读)", "other accounts can read this key file (it must be readable by its owner only)"),
            Said::FileOnDesktop => ("经桌面导出时,其他附件在桌面导出页的「附件」中添加", "through the desktop, add other files under Attachments on its export page"),
            Said::NotWithHome => ("与 --home 同用时不接受此选项(桌面使用它自己的身份与账本)", "not taken together with --home (the desktop uses its own identity and ledger)"),
            Said::DesktopLocked => ("桌面已锁定、未运行,或打开的不是此数据目录(处于另一个角色或身份);请在桌面上切换到它所属的身份与角色,或把 --home 改为设置 › 本机数据中的数据目录", "The desktop is locked, not running, or has another data folder open (another role or identity); switch to this folder's identity and role on the desktop, or give --home the data folder in Settings › Local data"),
            Said::DoorAlone => ("纯命令行写入已开启,桌面不接受 --home;请去掉 --home 直接写入", "Writing alone is on, so the desktop takes no --home; write without --home"),
            Said::DesktopClosed => ("桌面在响应之前已锁定、关闭此数据目录或退出", "The desktop locked, closed this data folder or quit before it responded"),
            Said::DoorPathLong => ("本机数据所在文件夹的路径太长,无法连接桌面", "The path of this machine's data folder is too long to reach the desktop"),
            Said::DoorNotYou => ("桌面一端不是本机当前用户", "The desktop at the other end is another user's"),
            Said::DoorBroken => ("桌面响应中途中断,或响应格式无法被此版本读取", "The desktop broke off, or responded in a form this version cannot read"),
            Said::NoMachine => ("未找到本机数据所在的文件夹", "This machine's data folder cannot be found"),
            Said::DataNotAbsolute => ("此环境变量须为完整的文件夹路径,本次未执行任何操作", "this environment variable must be a full folder path; nothing was done"),
            Said::OnDesktop => ("此动作须在桌面上做", "This action must be done on the desktop"),
            Said::Queued => ("已在队列,待用户在桌面上发", "Queued; waiting for the user to send it from the desktop"),
            Said::SealedNoKey => ("封存数据不收 --key 或 --key-file", "sealed data does not take --key or --key-file"),
            Said::CredentialExpired => ("命令行凭据已过期;请在桌面重新打开纯命令行写入", "The command-line credential has expired; turn writing alone on again on the desktop"),
            Said::CredentialMissing => ("本机没有命令行凭据;请在桌面打开纯命令行写入", "This machine has no command-line credential; turn writing alone on in the desktop"),
            Said::CredentialShape => ("命令行凭据无效;请在桌面重新打开纯命令行写入并添加程序钥", "The command-line credential is not valid; turn writing alone on again on the desktop and add a program key"),
            Said::HomeHeld => ("桌面正在写入,未写入;请稍后重试", "The desktop is writing; nothing was written. Try again shortly"),
            Said::HomeOtherMachine => ("此数据由另一台设备写入,未写入", "Another machine writes this data; nothing was written"),
            Said::Adopted => ("此账本已被 Zikaron 收编,原目录不再写入", "Zikaron has adopted this ledger; its folder is no longer written"),
            Said::AsWord => ("--as 只认 file 或 folder", "--as takes file or folder"),
            Said::OriginalsWord => ("--originals 只认 none", "--originals takes none"),
            Said::PackageOriginalsWord => ("--originals 只认 all 或 none", "--originals takes all or none"),
            Said::YesWord => ("--yes 只认 yes", "--yes takes yes"),
            Said::OriginalsHomeOnly => ("--originals 只对桌面所管的数据目录生效;普通账本文件夹的原件请用 --file 逐个给出", "--originals applies only to a home the desktop keeps; give a plain ledger folder's originals one by one with --file"),
            Said::NotAHome => ("这不是桌面所管数据目录的账本,没有账本设置;请给出 --basis", "this is not the ledger of a home the desktop keeps and has no basis settings; give --basis"),
            Said::HandedOff => ("此账本已移交到其他位置;收下交回的交接件之前不能在此写入", "This ledger was handed off to another place; it is not written here until its handoff comes back"),
            Said::HandoffFile => ("无法从该文件读取交接件,未写入", "This file does not read as a handoff; nothing was written"),
            Said::HandoffNotBack => ("此处已交出该账本,该交接件不是交回的交接件,未写入", "This place handed the ledger off, and this handoff is not the one coming back; nothing was written"),
            Said::HandoffAhead => ("此处有交接件中没有的条目,收下会丢失或分叉该条目,未写入", "This place holds an entry the handoff lacks; taking it would lose or fork that entry; nothing was written"),
            Said::HandoffNotOneLine => ("交接件中的账本不是一条线,未写入", "The handoff's ledger is not one line; nothing was written"),
            Said::ProxyCredentialsMissing => (
                "代理需要用户名与密码:请在 --proxy 中写成 协议://用户名:密码@主机:端口(其中的 @、: 写成 %40、%3A)",
                "The proxy asks for a user name and password: write them in --proxy as scheme://user:password@host:port (an @ or : in them as %40, %3A)",
            ),
            Said::ProxyCredentialsRefused => (
                "代理拒绝了所给的用户名与密码:请核对 --proxy 里写的(其中的 @、: 写成 %40、%3A)",
                "The proxy refused the user name and password given: check the ones written in --proxy (an @ or : in them as %40, %3A)",
            ),
            Said::PacRemoteHttp => ("代理脚本位于远程 http 地址,未使用:请用 --proxy 指定代理", "Proxy script is on remote http, not used: give a proxy with --proxy"),
            Said::PacUnfetched => ("无法获取代理脚本:请开启代理软件,或用 --proxy 指定代理", "Can't fetch the proxy script: start your proxy app, or give a proxy with --proxy"),
            Said::PacFailed => ("代理脚本出错({0}):请用 --proxy 指定代理", "Proxy script failed ({0}): give a proxy with --proxy"),
            Said::OnChain => ("链上已有该条目(已在其他设备上链),未重复发送", "The chain already holds this anchor (put on chain elsewhere); nothing was sent"),
            Said::RecordsNotAll => ("并非每条记录都成立:请查看各条的 original 与 anchored", "Not every record holds: see each one's original and anchored"),
            Said::NoRecords => ("包里没有存证条目,没有可核验的内容。核验授权文件请用 check-grant。", "The package holds no record of a work, so there is nothing to verify. To verify a grant file, use check-grant."),
            Said::WorkNotMatched => ("给出的原件在记录包中没有对应的记录:请查看 fileFound、workFound 与 mismatches", "The original given has no matching record in the package: see fileFound, workFound and mismatches"),
            Said::EntriesNotAll => ("部分条目核验未通过或尚未确认上链,请查看 rejected 与各条的 anchored", "Some entries failed verification or are not confirmed on chain; see rejected and each entry's anchored"),
            Said::EntriesNeedLedger => ("所给记录文件中没有创建账本的条目,无法单独判定是否已上链。请提供整个账本文件夹或记录包。", "The record files given hold no ledger-creation entry, so whether they are on chain cannot be judged from them alone. Provide the whole ledger folder or the record kit."),
            Said::NoWriterLock => ("无法在账本文件夹旁创建写入锁,本次写入未加锁。请确保没有其他进程同时写入该账本。", "A write lock could not be created beside the ledger folder; this write is not locked. Make sure no other process writes to this ledger at the same time."),
            Said::NoMachineKept => ("未找到本机数据所在的文件夹,本次从链上读到的记录不留存", "This machine's data folder cannot be found; what this read gets from the chain is not kept"),
            Said::NotARecord => ("这不是记录包或记录文件", "This is not a record kit or a record file"),
            Said::AnchorFolderSays => ("明文账本文件夹发送的内容与所经合约由其条目与已知部署表决定,不接受此选项", "a plain ledger folder's entries and the known deployments table say what it sends and through which contract; this flag is not taken"),
            Said::HomeSettingsSay => ("此数据目录的链、合约、节点与代理由设置决定,不接受此选项", "this home's chain, registry, nodes and proxy come from its settings; this flag is not taken"),
            Said::SendRefused => ("未发送任何内容:请查看 token 与 detail", "Nothing was sent: see token and detail"),
            Said::OwedUnread => ("账本中有尚未上链的条目,但链上记录无法读取,无法确认哪些需要上链,未发送任何内容。请稍后重试,或查看 token 与 detail 中节点的原话", "The ledger holds entries not yet on chain, but the chain's records could not be read to tell which still need sending; nothing was sent. Try again later, or check the nodes' words in token and detail"),
            Said::BroadcastRefused => ("所有节点都拒绝了这笔交易,交易未发出。请查看 detail 中各节点的原话后重试", "Every node refused this transaction; it was not sent. Check each node's words in detail, then try again"),
            Said::ReadOnly => ("此数据目录只读,未写入:请查看 token 与 detail", "This home is read-only; nothing was written: see token and detail"),
            Said::McpAbsolute => ("需要完整路径(从根目录开始)", "a full path is needed (from the root)"),
            Said::McpNotAParameter => ("不是此工具的参数", "not a parameter of this tool"),
            Said::McpNotText => ("需要一段文字", "text is needed"),
            Said::McpNotTexts => ("需要一列文字", "a list of texts is needed"),
            Said::McpNoProgram => ("无法启动命令行程序", "the command line program could not be started"),
            Said::McpNotThroughDesktop => ("经由桌面时不接受此参数", "the way through the desktop does not take this parameter"),
            Said::AddressedBoth => zikaron_seal::addressed::words::BOTH,
            Said::AddressedFolder => zikaron_seal::addressed::words::FOLDER,
            Said::AddressedKeyShape => zikaron_seal::addressed::words::RECIPIENT,
            Said::OnlyWithTo => ("只与 --to 同给", "taken only with --to"),
            Said::ChainNotDeployed => ("该链不在已知部署表中", "this chain is not in the known deployments table"),
            Said::AddressedNeedsKey => ("这是加密记录包:请用 --key-file、--ledger 或 --home 打开", "This is an encrypted record package: open it with --key-file, --ledger or --home"),
            Said::AddressedElsewhere => ("这是加密记录包,请用 kit-verify 打开", "This is an encrypted record package; open it with kit-verify"),
            Said::AddressedGrantElsewhere => ("这是加密记录包,授权包请用 grant-package --package 打开并核验", "This is an encrypted package; a grant package is opened and checked with grant-package --package"),
            Said::NoticesUnread => ("告示输入未读取,第 3、4、6 项未定:链", "notice input not read, checks 3, 4 and 6 undecided: chain"),
            Said::AnchorsUnread => ("上链记录未读取:链", "on-chain records not read: chain"),
            Said::NoticesTwice => ("同一链与撤销合约给了 2 份告示输入", "2 notice inputs given for one chain and revocation contract"),
            Said::LedgerNotHome => ("--ledger 须为桌面所管数据目录的账本", "--ledger takes the ledger of a home the desktop keeps"),
            Said::FaceRefused => ("未写入:请查看 token 与 detail", "Nothing was written: see token and detail"),
            Said::FaceChains => ("须给出 --endpoint,其链须在部署表中", "--endpoint is wanted, of chains the deployments table names"),
            Said::CredentialPassMissing => ("未提供程序钥:请把程序钥放入 ZIKARON_CLI_PASS", "No program key brought: put it in ZIKARON_CLI_PASS"),
            Said::CredentialPassUnknown => ("该程序钥无法打开凭据:请在桌面添加新的程序钥", "This program key opens nothing: add a new one on the desktop"),
            Said::PinWrong => ("口令错误;请核对口令文件,连续错误 5 次后密钥库将锁定", "Wrong passcode; check the passcode file. Five wrong in a row lock the vault"),
            Said::LockedOut => ("口令连续错误次数已满,密钥库已锁定;请在桌面用助记词或密钥文件恢复", "Too many wrong passcodes in a row; the vault is locked. Recover it with the recovery phrase or a key file on the desktop"),
            Said::NoVault => ("本机尚无密钥库;请先用 vault-init 建库", "This machine has no vault yet; build one with vault-init first"),
            Said::BuildContinues => ("本机已有密钥库,续做只收 --passcode-file 与 --statement", "This machine already has a vault; continuing it takes only --passcode-file and --statement"),
            Said::TailUnchecked => ("密钥库与身份已建好,账本尚未核过链上的末尾,暂不能写入;请添一条读得到的链后再跑 vault-init --passcode-file", "The vault and the identity are built, but the ledger's tail on chain is not checked yet, so nothing can be written; add a chain that reads, then run vault-init --passcode-file again"),
            Said::LedgerElsewhere => ("链上有这个身份更新的账本;请用 ledger-fetch 从整机备份取回", "The chain holds a newer ledger of this identity; fetch it from a machine backup with ledger-fetch"),
            Said::OnOff => ("只认 on 或 off", "takes on or off"),
            Said::ZoneWord => ("--zone 只认 utc 或 system", "--zone takes utc or system"),
            Said::NotAMachine => ("这不是本机数据所在的文件夹(其中没有密钥库)", "this is not a machine's data folder (no vault in it)"),
            Said::NoDesk => ("此命令行未接入桌面的操作", "this command line is not joined to the desktop's actions"),
            Said::SecretFileOpen => ("该文件可被其他账户读取(只允许本人可读)", "other accounts can read this file (it must be readable by its owner only)"),
            Said::SecretTooLong => ("该文件太长", "this file is too long"),
            Said::SecretExists => ("该文件已存在,未写入", "this file is already there; nothing was written"),
            Said::RoleWord => ("--role 只认 author 或 grantee", "--role takes author or grantee"),
            Said::OnlyWithKeystore => ("只与 --keystore 同给", "taken only with --keystore"),
            Said::NetworkWord => ("--name 只认部署表里的网络名或 custom", "--name takes a network the deployments table names, or custom"),
            Said::PresetWord => ("--preset 不是预置网络的名字", "--preset is not the name of a preset network"),
            Said::EndpointOtherChain => ("节点前缀的链号不是该链", "the node's chain prefix is not this chain"),
            Said::ConflictWord => ("--on-conflict 只认 aside", "--on-conflict takes aside"),
            Said::FlagHomeOnly => ("此选项只对桌面所管的数据目录生效(--home,或 --ledger 指向数据目录)", "this flag applies only to a home the desktop keeps (--home, or --ledger at a home)"),
            Said::NotWithHomeFlags => ("--ledger 指向数据目录时由桌面的操作执行,不接受此选项", "with --ledger at a home the desktop's own action does it and takes no such flag"),
            Said::AddressThroughHome => ("网址上的记录包须经由桌面(--home)或数据目录(--ledger 指向数据目录)获取", "a kit at an address is fetched through the desktop (--home) or a home (--ledger at a home)"),
            Said::AddressNoOriginals => ("无法从网址上的记录包取出原件", "originals can't be taken from a kit at an address"),
            Said::LooseNoOriginals => ("单个记录文件或账本文件夹不含原件,请从记录包取出原件", "a single record file or a ledger folder holds no originals; take them from a kit"),
            Said::DirIsRepo => ("该文件夹是 git 仓库,请用 --repo 存证", "this folder is a git repository; record it with --repo"),
            Said::DayShape => ("日期写成 YYYY-MM-DD", "write the date as YYYY-MM-DD"),
            Said::DaysBackwards => ("--since 晚于 --until", "--since is later than --until"),
            Said::ForChar(_) => ("此栏只能使用英文字母、数字与常见符号", "this cell takes English letters, digits and common symbols only"),
            Said::NotRepo => ("该文件夹不是 git 仓库", "this folder is not a git repository"),
        }
    }

    pub fn line(self) -> String {
        match self {
            Said::ForChar(c) => {
                let shown = |space: &str| match c {
                    ' ' => space.to_string(),
                    c if c.is_control() || c.is_whitespace() => format!("U+{:04X}", c as u32),
                    c => c.to_string(),
                };
                pick(format!("此栏里不能有「{}」:只能使用英文字母、数字与常见符号。请改掉这个字后重试。", shown("空格")), format!("This cell can't contain “{}”: use English letters, digits and common symbols only. Change that character and try again.", shown("space")))
            }
            other => other.text().to_string(),
        }
    }

    pub fn text(self) -> &'static str {
        let (zh, en) = self.words();
        match lang() {
            Lang::Zh => zh,
            Lang::En => en,
        }
    }
}

pub fn body_line(member: &str, (zh, en): (&str, &str)) -> String {
    match lang() {
        Lang::Zh => format!("{member}: 缺少或格式无效,请用 {zh} 给出"),
        Lang::En => format!("{member}: missing or malformed; given by {en}"),
    }
}

pub fn misuse(reason: Reason, subject: Subject, said: Said) -> ! {
    eprintln!("{} {}", reason.as_str(), subject.spelled());
    eprintln!("{}", said.line());
    told_after();
    std::process::exit(Exit::Misuse.code() as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shell_answer_says_ok_from_its_exit_and_nothing_given_overrides_it() {
        for exit in Exit::ALL {
            for reason in [None, Some(Reason::Records)] {
                let given = vec![("ok".to_string(), Value::Bool(exit != Exit::Affirmed)), ("reason".to_string(), s("E_OTHER")), ("check".to_string(), Value::Obj(Vec::new()))];
                let a = shaped(exit, reason, given);
                assert_eq!(a.exit, exit);
                assert_eq!(a.value.member("ok"), Some(&Value::Bool(exit == Exit::Affirmed)), "{exit:?}: ok is the exit's");
                assert_eq!(a.value.member("reason").and_then(Value::as_str), reason.map(|r| r.as_str()), "{exit:?}: reason only as given to the shape");
                assert_eq!(a.value.member("check"), Some(&Value::Obj(Vec::new())), "{exit:?}: the members stand under it as they were");
            }
        }
    }
}
