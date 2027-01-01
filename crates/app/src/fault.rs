#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Known {
    FontMissing,
    FileMissing,
    Denied,
    NotAFolder,
    KeychainMissing,
    Entropy,
    KeyMalformed,
    SignFailed,
    KeystoreParams,
    KeystoreShape,
    BadPassword,
    Ledger,
    NoHomeDir,
    SettingsShape,
    AddressShape,
    AddressMismatch,
    Occupied,
    CopyMismatch,
    Landing,
    ReadOnly,
    MirrorShape,
    MirrorEntry,
    MirrorOther,
    Locked,
    LockedOut,
    PinWrong,
    PinShape,
    PinSet,
    KeyboxMissing,
    KeyboxShape,
    KeyboxSlot,
    KeyboxNotEmpty,
    KeyboxLocked,
    KdfBelowFloor,
    MachineShape,
    InsufficientFunds,
    NonceUsed,
    NonceGap,
    AlreadyPending,
    Underpriced,
    GasTooLow,
    ContractRefused,
    RateLimited,
    MethodMissing,
    NodeAuth,
    ServiceUnserved,
    ServiceKeyMissing,
    WrongChain,
    NodeRefused,
    NodeTls,
    ProxyUnreachable,
    ProxyCredentialsMissing,
    ProxyCredentialsRefused,
    NodeTimeout,
    AnswerTooLong,
    AnswerNotJson,
    SeatUnseated,
    SeatDomain,
    BackupNotLanded,
    RecoveryNoMatch,
    PathRelative,
    NoEndpoint,
    Unreachable,
    Disagree,
    ChainShape,
    LedgerNotFetched,
    NewerElsewhere,
    EntryRefused,
    NoGenesis,
    ForkedRoot,
    AuditInput,
    NotAdoptable,
    AlreadyRooted,
    RestorePartial,
    CannotLay,
    NotAHome,
    NoHome,
    KeyNotStored,
    GitShape,
    NotARepo,
    RefMissing,
    ObjectMissing,
    Broken,
    WouldBreak,
    ContentShape,
    QueueShape,
    QueueEmpty,
    NoRegistry,
    NoChainId,
    GasRefused,
    GasNotShown,
    SendFailed,
    NotAudited,
    CleanWord,
    SeatUnhomed,
    AuditBehind,
    SubjectMissing,
    DirEmpty,
    ScanRefused,
    FieldMissing,
    KitRefused,
    Conflict,
    HandedOver,
    NoBytes,
    NotARecord,
    WorkerPanicked,
    OutcomeLost,
    NotHisBook,
    BookNotWhole,
    NotThisLedger,
    NotAGrant,
    AlreadyHeld,
    GrantNotHeld,
    GrantDirEmpty,
    AlreadyAnchored,
    PayloadRefused,
    ChainIncomplete,
    IdentityExists,
    IdentityHereAs,
    IdentityNameTaken,
    PlaceOneLine,
    NoIdentity,
    PhraseWords,
    PhraseInvalid,
    PhraseConfirm,
    NoWords,
    DeleteUnbacked,
    PasswordsDiffer,
    PasswordShort,
    PasswordLong,
    IdentitiesShape,
    PublishNoKit,
    TermsMismatch,
    GrantFileKit,
    GrantFileBad,
    KitFileBad,
    KitFormWord,
    KitOriginalsWord,
    ExtractKit,
    ExtractPath,
    ExtractNothing,
    ExtractClash,
    ExtractName,
    ExtractNotFolder,
    ExtractExists,
    ExtractLink,
    ExtractChanged,
    ExtractLanding,
    AddressedNotRecipient,
    AddressedBroken,
    AddressedHead,
    AddressedElsewhere,
    AddressedKeyShape,
    AddressedBoth,
    AddressedFolder,
    AddressNotAnchored,
    AddressChainUnread,
    AddressKeyUnproven,
    RemoteKit,
    RemoteStatus,
    RemoteRedirect,
    RemoteTooLarge,
    RemoteTimeout,
    RemoteUnreachable,
    RemoteCert,
    RemoteNotHttps,
    NotAnOriginal,
    TraceFull,
    LocalSeal,
    RecoveryNotPrimary,
    PrimaryDelete,
    PrimaryNoKeyFile,
    PrimaryAlready,
    BackupPassword,
    BackupNotOurs,
    BackupTooNew,
    BackupShape,
    Rekeying,
    BackupNoIdentity,
    HomeUnreachable,
    BusyForRekey,
    DialogUnavailable,
    LocalSetAside,
    EntriesUnreadable,
    NetworkListed,
    InsideHome,
    DoorShut,
    DoorUnread,
    InFlight,
    CliPathTaken,
    CliPathCancelled,
    CliPathNotAllowed,
    CliPathUnsupported,
    BatchVoided,
    CredentialExpired,
    CredentialMissing,
    CredentialShape,
    HomeHeld,
    MachineHeld,
    CliAloneOn,
    CliAloneDropped,
    HomeOtherMachine,
    CliWriting,
    ReadsUnkept,
    HandedOff,
    OnChain,
    TooEarly,
    UpgradeHanded,
    NotMoved,
    NotATarget,
    NotIncluded,
    BookCode,
    RotateOwed,
    RotateBookless,
    OfficeNotInWords,
    ChainInBasis,
    NoNoticeVenue,
    NoticeContract,
    RootNotInBook,
    NotAcceded,
    OfficeElsewhere,
    OfficeIsContract,
    RootKeyAbsent,
    FaceUnread,
    FaceNoHome,
    FaceRotating,
    FaceUnwritable,
    ConsentRefused,
    FaceRow,
    FaceHomeChain,
    RegistryCode,
    RotateUnseated,
    RotateUnentered,
    BookClosed,
    CredentialPassMissing,
    CredentialPassUnknown,
    CredentialNote,
    CredentialFull,
    CredentialRowGone,
    CredentialReclaimed,
    FaceSealed,
    IdentityAmbiguous,
    WordsUnwritten,
    NetworkOtherChain,
    ChainNotAdded,
    NotInList,
    TestModeFixed,
    TestModeWatching,
    ChainKept,
    ContractCheck,
    CliQueueOnly,
    ForCell,
    NothingInRange,
    NoCopy,
    FetchConflict,
    HomeNotOpen,
    AlreadyQueued,
    NothingOut,
    TxNotOut,
    CapBelow,
    PriceNotAbove,
    PriceUnread,
    ResendsSpent,
    NothingToFetch,
    BridgeNoLane,
    BridgeNotHome,
    BridgeNoBridge,
    BridgeInFlight,
    BridgeUnread,
    BridgeUnsaved,
    BridgeShort,
    BridgeAllUnsettled,
    BridgeZero,
    BridgeAmount,
    BridgeFindPending,
    BridgeFindOther,
    BridgeFindKind,
    BridgeReverted,
}

impl Known {
    pub fn of_str(code: &str) -> Option<Known> {
        Known::ALL.iter().copied().find(|k| k.as_str() == code)
    }

    pub const NETWORK: [Known; 19] = [
        Known::Unreachable,
        Known::NoEndpoint,
        Known::Disagree,
        Known::ScanRefused,
        Known::ChainShape,
        Known::NodeTls,
        Known::ProxyUnreachable,
        Known::ProxyCredentialsMissing,
        Known::ProxyCredentialsRefused,
        Known::NodeTimeout,
        Known::AnswerTooLong,
        Known::AnswerNotJson,
        Known::RateLimited,
        Known::MethodMissing,
        Known::NodeAuth,
        Known::ServiceUnserved,
        Known::ServiceKeyMissing,
        Known::WrongChain,
        Known::NodeRefused,
    ];

    pub fn unanswered(self) -> bool {
        Known::NETWORK.contains(&self) || self.addressed().is_some_and(zikaron_seal::addressed::Why::unanswered)
    }

    pub fn addressed(self) -> Option<zikaron_seal::addressed::Why> {
        use zikaron_seal::addressed::Why;
        Some(match self {
            Known::AddressedNotRecipient => Why::NotRecipient,
            Known::AddressedBroken => Why::Broken,
            Known::AddressedHead => Why::Head,
            Known::AddressedElsewhere => Why::Elsewhere,
            Known::AddressedKeyShape => Why::KeyShape,
            Known::AddressedBoth => Why::Both,
            Known::AddressedFolder => Why::Folder,
            Known::AddressNotAnchored => Why::NotAnchored,
            Known::AddressChainUnread => Why::ChainUnread,
            Known::AddressKeyUnproven => Why::Unproven,
            _ => return None,
        })
    }

    pub fn of_addressed(why: zikaron_seal::addressed::Why) -> Known {
        use zikaron_seal::addressed::Why;
        match why {
            Why::NotRecipient => Known::AddressedNotRecipient,
            Why::Broken => Known::AddressedBroken,
            Why::Head => Known::AddressedHead,
            Why::Elsewhere => Known::AddressedElsewhere,
            Why::KeyShape => Known::AddressedKeyShape,
            Why::Both => Known::AddressedBoth,
            Why::Folder => Known::AddressedFolder,
            Why::NotAnchored => Known::AddressNotAnchored,
            Why::ChainUnread => Known::AddressChainUnread,
            Why::Unproven => Known::AddressKeyUnproven,
        }
    }

    pub const ALL: [Known; 278] = [
        Known::FontMissing,
        Known::FileMissing,
        Known::Denied,
        Known::NotAFolder,
        Known::KeychainMissing,
        Known::Entropy,
        Known::KeyMalformed,
        Known::SignFailed,
        Known::KeystoreParams,
        Known::KeystoreShape,
        Known::BadPassword,
        Known::Ledger,
        Known::NoHomeDir,
        Known::SettingsShape,
        Known::AddressShape,
        Known::AddressMismatch,
        Known::Occupied,
        Known::CopyMismatch,
        Known::Landing,
        Known::ReadOnly,
        Known::MirrorShape,
        Known::MirrorEntry,
        Known::MirrorOther,
        Known::Locked,
        Known::LockedOut,
        Known::PinWrong,
        Known::PinShape,
        Known::PinSet,
        Known::KeyboxMissing,
        Known::KeyboxShape,
        Known::KeyboxSlot,
        Known::KeyboxNotEmpty,
        Known::KeyboxLocked,
        Known::KdfBelowFloor,
        Known::MachineShape,
        Known::InsufficientFunds,
        Known::NonceUsed,
        Known::NonceGap,
        Known::AlreadyPending,
        Known::Underpriced,
        Known::GasTooLow,
        Known::ContractRefused,
        Known::RateLimited,
        Known::MethodMissing,
        Known::NodeAuth,
        Known::ServiceUnserved,
        Known::ServiceKeyMissing,
        Known::WrongChain,
        Known::NodeRefused,
        Known::NodeTls,
        Known::ProxyUnreachable,
        Known::ProxyCredentialsMissing,
        Known::ProxyCredentialsRefused,
        Known::NodeTimeout,
        Known::AnswerTooLong,
        Known::AnswerNotJson,
        Known::SeatUnseated,
        Known::SeatDomain,
        Known::BackupNotLanded,
        Known::RecoveryNoMatch,
        Known::PathRelative,
        Known::NoEndpoint,
        Known::Unreachable,
        Known::Disagree,
        Known::ChainShape,
        Known::LedgerNotFetched,
        Known::NewerElsewhere,
        Known::EntryRefused,
        Known::NoGenesis,
        Known::ForkedRoot,
        Known::AuditInput,
        Known::NotAdoptable,
        Known::AlreadyRooted,
        Known::RestorePartial,
        Known::CannotLay,
        Known::NotAHome,
        Known::NoHome,
        Known::KeyNotStored,
        Known::GitShape,
        Known::NotARepo,
        Known::RefMissing,
        Known::ObjectMissing,
        Known::Broken,
        Known::WouldBreak,
        Known::ContentShape,
        Known::QueueShape,
        Known::QueueEmpty,
        Known::NoRegistry,
        Known::NoChainId,
        Known::GasRefused,
        Known::GasNotShown,
        Known::SendFailed,
        Known::NotAudited,
        Known::CleanWord,
        Known::SeatUnhomed,
        Known::AuditBehind,
        Known::SubjectMissing,
        Known::DirEmpty,
        Known::ScanRefused,
        Known::FieldMissing,
        Known::KitRefused,
        Known::Conflict,
        Known::HandedOver,
        Known::NoBytes,
        Known::NotARecord,
        Known::WorkerPanicked,
        Known::OutcomeLost,
        Known::NotHisBook,
        Known::BookNotWhole,
        Known::NotThisLedger,
        Known::NotAGrant,
        Known::AlreadyHeld,
        Known::GrantNotHeld,
        Known::GrantDirEmpty,
        Known::AlreadyAnchored,
        Known::PayloadRefused,
        Known::ChainIncomplete,
        Known::IdentityExists,
        Known::IdentityHereAs,
        Known::IdentityNameTaken,
        Known::PlaceOneLine,
        Known::NoIdentity,
        Known::PhraseWords,
        Known::PhraseInvalid,
        Known::PhraseConfirm,
        Known::NoWords,
        Known::DeleteUnbacked,
        Known::PasswordsDiffer,
        Known::PasswordShort,
        Known::PasswordLong,
        Known::IdentitiesShape,
        Known::PublishNoKit,
        Known::TermsMismatch,
        Known::GrantFileKit,
        Known::GrantFileBad,
        Known::KitFileBad,
        Known::KitFormWord,
        Known::KitOriginalsWord,
        Known::ExtractKit,
        Known::ExtractPath,
        Known::ExtractNothing,
        Known::ExtractClash,
        Known::ExtractName,
        Known::ExtractNotFolder,
        Known::ExtractExists,
        Known::ExtractLink,
        Known::ExtractChanged,
        Known::ExtractLanding,
        Known::AddressedNotRecipient,
        Known::AddressedBroken,
        Known::AddressedHead,
        Known::AddressedElsewhere,
        Known::AddressedKeyShape,
        Known::AddressedBoth,
        Known::AddressedFolder,
        Known::AddressNotAnchored,
        Known::AddressChainUnread,
        Known::AddressKeyUnproven,
        Known::RemoteKit,
        Known::RemoteStatus,
        Known::RemoteRedirect,
        Known::RemoteTooLarge,
        Known::RemoteTimeout,
        Known::RemoteUnreachable,
        Known::RemoteCert,
        Known::RemoteNotHttps,
        Known::NotAnOriginal,
        Known::TraceFull,
        Known::LocalSeal,
        Known::RecoveryNotPrimary,
        Known::PrimaryDelete,
        Known::PrimaryNoKeyFile,
        Known::PrimaryAlready,
        Known::BackupPassword,
        Known::BackupNotOurs,
        Known::BackupTooNew,
        Known::BackupShape,
        Known::Rekeying,
        Known::BackupNoIdentity,
        Known::HomeUnreachable,
        Known::BusyForRekey,
        Known::DialogUnavailable,
        Known::LocalSetAside,
        Known::EntriesUnreadable,
        Known::NetworkListed,
        Known::InsideHome,
        Known::DoorShut,
        Known::DoorUnread,
        Known::InFlight,
        Known::CliPathTaken,
        Known::CliPathCancelled,
        Known::CliPathNotAllowed,
        Known::CliPathUnsupported,
        Known::BatchVoided,
        Known::CredentialExpired,
        Known::CredentialMissing,
        Known::CredentialShape,
        Known::HomeHeld,
        Known::MachineHeld,
        Known::CliAloneOn,
        Known::CliAloneDropped,
        Known::HomeOtherMachine,
        Known::CliWriting,
        Known::ReadsUnkept,
        Known::HandedOff,
        Known::OnChain,
        Known::TooEarly,
        Known::UpgradeHanded,
        Known::NotMoved,
        Known::NotATarget,
        Known::NotIncluded,
        Known::BookCode,
        Known::RotateOwed,
        Known::RotateBookless,
        Known::OfficeNotInWords,
        Known::ChainInBasis,
        Known::NoNoticeVenue,
        Known::NoticeContract,
        Known::RootNotInBook,
        Known::NotAcceded,
        Known::OfficeElsewhere,
        Known::OfficeIsContract,
        Known::RootKeyAbsent,
        Known::FaceUnread,
        Known::FaceNoHome,
        Known::FaceRotating,
        Known::FaceUnwritable,
        Known::ConsentRefused,
        Known::FaceRow,
        Known::FaceHomeChain,
        Known::RegistryCode,
        Known::RotateUnseated,
        Known::RotateUnentered,
        Known::BookClosed,
        Known::CredentialPassMissing,
        Known::CredentialPassUnknown,
        Known::CredentialNote,
        Known::CredentialFull,
        Known::CredentialRowGone,
        Known::CredentialReclaimed,
        Known::FaceSealed,
        Known::IdentityAmbiguous,
        Known::WordsUnwritten,
        Known::NetworkOtherChain,
        Known::ChainNotAdded,
        Known::NotInList,
        Known::TestModeFixed,
        Known::TestModeWatching,
        Known::ChainKept,
        Known::ContractCheck,
        Known::CliQueueOnly,
        Known::ForCell,
        Known::NothingInRange,
        Known::NoCopy,
        Known::FetchConflict,
        Known::HomeNotOpen,
        Known::AlreadyQueued,
        Known::NothingOut,
        Known::TxNotOut,
        Known::CapBelow,
        Known::PriceNotAbove,
        Known::PriceUnread,
        Known::ResendsSpent,
        Known::NothingToFetch,
        Known::BridgeNoLane,
        Known::BridgeNotHome,
        Known::BridgeNoBridge,
        Known::BridgeInFlight,
        Known::BridgeUnread,
        Known::BridgeUnsaved,
        Known::BridgeShort,
        Known::BridgeAllUnsettled,
        Known::BridgeZero,
        Known::BridgeAmount,
        Known::BridgeFindPending,
        Known::BridgeFindOther,
        Known::BridgeFindKind,
        Known::BridgeReverted,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Known::FontMissing => "FONT_MISSING",
            Known::FileMissing => "FILE_MISSING",
            Known::Denied => "DENIED",
            Known::NotAFolder => "NOT_A_FOLDER",
            Known::KeychainMissing => "KEYCHAIN_MISSING",
            Known::Entropy => "ENTROPY",
            Known::KeyMalformed => "KEY_MALFORMED",
            Known::SignFailed => "SIGN_FAILED",
            Known::KeystoreParams => "KEYSTORE_PARAMS",
            Known::KeystoreShape => "KEYSTORE_SHAPE",
            Known::BadPassword => "BAD_PASSWORD",
            Known::Ledger => "LEDGER",
            Known::NoHomeDir => "NO_HOME_DIR",
            Known::SettingsShape => "SETTINGS_SHAPE",
            Known::AddressShape => "ADDRESS_SHAPE",
            Known::AddressMismatch => "ADDRESS_MISMATCH",
            Known::Occupied => "OCCUPIED",
            Known::CopyMismatch => "COPY_MISMATCH",
            Known::Landing => "LANDING",
            Known::ReadOnly => "READ_ONLY",
            Known::MirrorShape => "MIRROR_SHAPE",
            Known::MirrorEntry => "MIRROR_ENTRY",
            Known::MirrorOther => "MIRROR_OTHER",
            Known::Locked => "LOCKED",
            Known::LockedOut => "LOCKED_OUT",
            Known::PinWrong => "PIN_WRONG",
            Known::PinShape => "PIN_SHAPE",
            Known::PinSet => "PIN_SET",
            Known::KeyboxMissing => "KEYBOX_MISSING",
            Known::KeyboxShape => "KEYBOX_SHAPE",
            Known::KeyboxSlot => "KEYBOX_SLOT",
            Known::KeyboxNotEmpty => "KEYBOX_NOT_EMPTY",
            Known::KeyboxLocked => "KEYBOX_LOCKED",
            Known::KdfBelowFloor => "KDF_BELOW_FLOOR",
            Known::MachineShape => "MACHINE_SHAPE",
            Known::InsufficientFunds => "INSUFFICIENT_FUNDS",
            Known::NonceUsed => "NONCE_USED",
            Known::NonceGap => "NONCE_GAP",
            Known::AlreadyPending => "ALREADY_PENDING",
            Known::Underpriced => "UNDERPRICED",
            Known::GasTooLow => "GAS_TOO_LOW",
            Known::ContractRefused => "CONTRACT_REFUSED",
            Known::RateLimited => "RATE_LIMITED",
            Known::MethodMissing => "METHOD_MISSING",
            Known::NodeAuth => "NODE_AUTH",
            Known::ServiceUnserved => "SERVICE_UNSERVED",
            Known::ServiceKeyMissing => "SERVICE_KEY_MISSING",
            Known::WrongChain => "WRONG_CHAIN",
            Known::NodeRefused => "NODE_REFUSED",
            Known::NodeTls => "NODE_TLS",
            Known::ProxyUnreachable => "PROXY_UNREACHABLE",
            Known::ProxyCredentialsMissing => "PROXY_CREDENTIALS_MISSING",
            Known::ProxyCredentialsRefused => "PROXY_CREDENTIALS_REFUSED",
            Known::NodeTimeout => "NODE_TIMEOUT",
            Known::AnswerTooLong => "ANSWER_TOO_LONG",
            Known::AnswerNotJson => "ANSWER_NOT_JSON",
            Known::SeatUnseated => "SEAT_UNSEATED",
            Known::SeatDomain => "SEAT_DOMAIN",
            Known::BackupNotLanded => "BACKUP_NOT_LANDED",
            Known::RecoveryNoMatch => "RECOVERY_NO_MATCH",
            Known::PathRelative => "PATH_RELATIVE",
            Known::NoEndpoint => "NO_ENDPOINT",
            Known::Unreachable => "UNREACHABLE",
            Known::Disagree => "DISAGREE",
            Known::ChainShape => "CHAIN_SHAPE",
            Known::LedgerNotFetched => "LEDGER_NOT_FETCHED",
            Known::NewerElsewhere => "NEWER_ELSEWHERE",
            Known::EntryRefused => "ENTRY_REFUSED",
            Known::NoGenesis => "NO_GENESIS",
            Known::ForkedRoot => "FORKED_ROOT",
            Known::AuditInput => "AUDIT_INPUT",
            Known::NotAdoptable => "NOT_ADOPTABLE",
            Known::AlreadyRooted => "ALREADY_ROOTED",
            Known::RestorePartial => "RESTORE_PARTIAL",
            Known::CannotLay => "CANNOT_LAY",
            Known::NotAHome => "NOT_A_HOME",
            Known::NoHome => "NO_HOME",
            Known::KeyNotStored => "KEY_NOT_STORED",
            Known::GitShape => "GIT_SHAPE",
            Known::NotARepo => "NOT_A_REPO",
            Known::RefMissing => "REF_MISSING",
            Known::ObjectMissing => "OBJECT_MISSING",
            Known::Broken => "BROKEN",
            Known::WouldBreak => "WOULD_BREAK",
            Known::ContentShape => "CONTENT_SHAPE",
            Known::QueueShape => "QUEUE_SHAPE",
            Known::QueueEmpty => "QUEUE_EMPTY",
            Known::NoRegistry => "NO_REGISTRY",
            Known::NoChainId => "NO_CHAIN_ID",
            Known::GasRefused => "GAS_REFUSED",
            Known::GasNotShown => "GAS_NOT_ESTIMATED",
            Known::SendFailed => "SEND_FAILED",
            Known::NotAudited => "NOT_AUDITED",
            Known::CleanWord => "CLEAN_WORD",
            Known::SeatUnhomed => "SEAT_UNHOMED",
            Known::AuditBehind => "AUDIT_BEHIND",
            Known::SubjectMissing => "SUBJECT_MISSING",
            Known::DirEmpty => "DIR_EMPTY",
            Known::ScanRefused => "SCAN_REFUSED",
            Known::FieldMissing => "FIELD_MISSING",
            Known::KitRefused => "KIT_REFUSED",
            Known::Conflict => "CONFLICT",
            Known::HandedOver => "HANDED_OVER",
            Known::NoBytes => "NO_BYTES",
            Known::NotARecord => "NOT_A_RECORD",
            Known::WorkerPanicked => "WORKER_PANICKED",
            Known::OutcomeLost => "OUTCOME_LOST",
            Known::NotHisBook => "NOT_HIS_BOOK",
            Known::BookNotWhole => "BOOK_NOT_WHOLE",
            Known::NotThisLedger => "NOT_THIS_LEDGER",
            Known::NotAGrant => "ONLY_GRANTS_HELD",
            Known::AlreadyHeld => "ALREADY_HELD",
            Known::GrantNotHeld => "GRANT_NOT_HELD",
            Known::GrantDirEmpty => "GRANT_DIR_EMPTY",
            Known::AlreadyAnchored => "ALREADY_ANCHORED",
            Known::PayloadRefused => "PAYLOAD_REFUSED",
            Known::ChainIncomplete => "CHAIN_UNREACHED",
            Known::IdentityExists => "IDENTITY_EXISTS",
            Known::IdentityHereAs => "IDENTITY_HERE_AS",
            Known::IdentityNameTaken => "IDENTITY_NAME_TAKEN",
            Known::PlaceOneLine => "PLACE_ONE_LINE",
            Known::NoIdentity => "NO_IDENTITY",
            Known::PhraseWords => "PHRASE_WORDS",
            Known::PhraseInvalid => "PHRASE_INVALID",
            Known::PhraseConfirm => "PHRASE_CONFIRM",
            Known::NoWords => "NO_WORDS",
            Known::DeleteUnbacked => "DELETE_UNBACKED",
            Known::PasswordsDiffer => "PASSWORDS_DIFFER",
            Known::PasswordShort => "PASSWORD_SHORT",
            Known::PasswordLong => "PASSWORD_LONG",
            Known::IdentitiesShape => "IDENTITIES_SHAPE",
            Known::PublishNoKit => "PUBLISH_NO_KIT",
            Known::TermsMismatch => "TERMS_MISMATCH",
            Known::GrantFileKit => "GRANT_FILE_KIT",
            Known::GrantFileBad => "GRANT_FILE",
            Known::KitFileBad => "KIT_FILE",
            Known::KitFormWord => "KIT_FORM",
            Known::KitOriginalsWord => "KIT_ORIGINALS",
            Known::ExtractKit => "EXTRACT_KIT",
            Known::ExtractPath => "EXTRACT_PATH",
            Known::ExtractNothing => "EXTRACT_NOTHING",
            Known::ExtractClash => "EXTRACT_CLASH",
            Known::ExtractName => "EXTRACT_NAME",
            Known::ExtractNotFolder => "EXTRACT_NOT_A_FOLDER",
            Known::ExtractExists => "EXTRACT_EXISTS",
            Known::ExtractLink => "EXTRACT_LINK",
            Known::ExtractChanged => "EXTRACT_CHANGED",
            Known::ExtractLanding => "EXTRACT_LANDING",
            Known::AddressedNotRecipient
            | Known::AddressedBroken
            | Known::AddressedHead
            | Known::AddressedElsewhere
            | Known::AddressedKeyShape
            | Known::AddressedBoth
            | Known::AddressedFolder
            | Known::AddressNotAnchored
            | Known::AddressChainUnread
            | Known::AddressKeyUnproven => self.addressed().map(zikaron_seal::addressed::Why::code).unwrap_or_default(),
            Known::RemoteKit => "REMOTE_KIT",
            Known::RemoteStatus => "REMOTE_STATUS",
            Known::RemoteRedirect => "REMOTE_REDIRECT",
            Known::RemoteTooLarge => "REMOTE_TOO_LARGE",
            Known::RemoteTimeout => "REMOTE_TIMEOUT",
            Known::RemoteUnreachable => "REMOTE_UNREACHABLE",
            Known::RemoteCert => "REMOTE_CERT",
            Known::RemoteNotHttps => "REMOTE_NOT_HTTPS",
            Known::NotAnOriginal => "NOT_AN_ORIGINAL",
            Known::TraceFull => "TRACE_FULL",
            Known::LocalSeal => "LOCAL_SEAL",
            Known::RecoveryNotPrimary => "RECOVERY_NOT_PRIMARY",
            Known::PrimaryDelete => "PRIMARY_DELETE",
            Known::PrimaryNoKeyFile => "PRIMARY_NO_KEYFILE",
            Known::PrimaryAlready => "PRIMARY_ALREADY",
            Known::BackupPassword => "BACKUP_PASSWORD",
            Known::BackupNotOurs => "BACKUP_NOT_OURS",
            Known::BackupTooNew => "BACKUP_TOO_NEW",
            Known::BackupShape => "BACKUP_SHAPE",
            Known::Rekeying => "REKEYING",
            Known::BackupNoIdentity => "BACKUP_NO_IDENTITY",
            Known::HomeUnreachable => "HOME_UNREACHABLE",
            Known::BusyForRekey => "BUSY_FOR_REKEY",
            Known::DialogUnavailable => "DIALOG_UNAVAILABLE",
            Known::LocalSetAside => "LOCAL_SET_ASIDE",
            Known::EntriesUnreadable => "ENTRIES_UNREADABLE",
            Known::NetworkListed => "NETWORK_LISTED",
            Known::InsideHome => "INSIDE_HOME",
            Known::DoorShut => "DOOR_SHUT",
            Known::DoorUnread => "DOOR_UNREAD",
            Known::InFlight => "IN_FLIGHT",
            Known::CliPathTaken => "CLI_PATH_TAKEN",
            Known::CliPathCancelled => "CLI_PATH_CANCELLED",
            Known::CliPathNotAllowed => "CLI_PATH_NOT_ALLOWED",
            Known::CliPathUnsupported => "CLI_PATH_UNSUPPORTED",
            Known::BatchVoided => "BATCH_VOIDED",
            Known::CredentialExpired => "CREDENTIAL_EXPIRED",
            Known::CredentialMissing => "CREDENTIAL_MISSING",
            Known::CredentialShape => "CREDENTIAL_SHAPE",
            Known::HomeHeld => "HOME_HELD",
            Known::MachineHeld => "MACHINE_HELD",
            Known::CliAloneOn => "CLI_ALONE_ON",
            Known::CliAloneDropped => "CLI_ALONE_DROPPED",
            Known::HomeOtherMachine => "HOME_OTHER_MACHINE",
            Known::CliWriting => "CLI_WRITING",
            Known::ReadsUnkept => "READS_UNKEPT",
            Known::HandedOff => "HANDED_OFF",
            Known::OnChain => "ON_CHAIN",
            Known::TooEarly => "TOO_EARLY",
            Known::UpgradeHanded => "UPGRADE_HANDED",
            Known::NotMoved => "NOT_MOVED",
            Known::NotATarget => "NOT_A_TARGET",
            Known::ChainInBasis => "CHAIN_IN_BASIS",
            Known::OfficeNotInWords => "OFFICE_NOT_IN_WORDS",
            Known::RotateOwed => "ROTATE_OWED",
            Known::RotateBookless => "ROTATE_BOOKLESS",
            Known::BookCode => "BOOK_CODE",
            Known::NotIncluded => "NOT_INCLUDED",
            Known::NoNoticeVenue => "NO_REVOCATION_CONTRACT",
            Known::NoticeContract => "REVOCATION_CODE",
            Known::RootNotInBook => "ROOT_NOT_IN_BOOK",
            Known::NotAcceded => "NOT_ACCEDED",
            Known::OfficeElsewhere => "BOOK_OFFICE_OTHER",
            Known::OfficeIsContract => "OFFICE_IS_CONTRACT",
            Known::RootKeyAbsent => "ROOT_KEY_ABSENT",
            Known::FaceUnread => "FACE_UNREAD",
            Known::FaceNoHome => "FACE_NO_HOME",
            Known::FaceRotating => "FACE_ROTATING",
            Known::FaceUnwritable => "FACE_UNWRITABLE",
            Known::ConsentRefused => "CONSENT_REFUSED",
            Known::FaceRow => "FACE_ROW",
            Known::FaceHomeChain => "FACE_HOME_CHAIN",
            Known::RegistryCode => "REGISTRY_CODE",
            Known::RotateUnseated => "ROTATE_UNSEATED",
            Known::RotateUnentered => "ROTATE_UNENTERED",
            Known::BookClosed => "BOOK_CLOSED",
            Known::CredentialPassMissing => "CREDENTIAL_PASS_MISSING",
            Known::CredentialPassUnknown => "CREDENTIAL_PASS_UNKNOWN",
            Known::CredentialNote => "CREDENTIAL_NOTE",
            Known::CredentialFull => "CREDENTIAL_FULL",
            Known::CredentialRowGone => "CREDENTIAL_ROW_GONE",
            Known::CredentialReclaimed => "CREDENTIAL_RECLAIMED",
            Known::FaceSealed => "FACE_SEALED",
            Known::IdentityAmbiguous => "IDENTITY_AMBIGUOUS",
            Known::WordsUnwritten => "WORDS_UNWRITTEN",
            Known::NetworkOtherChain => "NETWORK_OTHER_CHAIN",
            Known::ChainNotAdded => "CHAIN_NOT_ADDED",
            Known::NotInList => "NOT_IN_LIST",
            Known::TestModeFixed => "TEST_MODE_FIXED",
            Known::TestModeWatching => "TEST_MODE_WATCHING",
            Known::ChainKept => "CHAIN_KEPT",
            Known::ContractCheck => "CONTRACT_CHECK",
            Known::CliQueueOnly => "CLI_QUEUE_ONLY",
            Known::ForCell => "FOR_CELL",
            Known::NothingInRange => "NOTHING_IN_RANGE",
            Known::NoCopy => "NO_COPY",
            Known::FetchConflict => "FETCH_CONFLICT",
            Known::HomeNotOpen => "HOME_NOT_OPEN",
            Known::AlreadyQueued => "ALREADY_QUEUED",
            Known::NothingOut => "NOTHING_OUT",
            Known::TxNotOut => "TX_NOT_OUT",
            Known::CapBelow => "CAP_BELOW",
            Known::PriceNotAbove => "PRICE_NOT_ABOVE",
            Known::PriceUnread => "PRICE_UNREAD",
            Known::ResendsSpent => "RESENDS_SPENT",
            Known::NothingToFetch => "NOTHING_TO_FETCH",
            Known::BridgeNoLane => "BRIDGE_NO_LANE",
            Known::BridgeNotHome => "BRIDGE_NOT_HOME",
            Known::BridgeNoBridge => "BRIDGE_NO_BRIDGE",
            Known::BridgeInFlight => "BRIDGE_IN_FLIGHT",
            Known::BridgeUnread => "BRIDGE_UNREAD",
            Known::BridgeUnsaved => "BRIDGE_UNSAVED",
            Known::BridgeShort => "BRIDGE_SHORT",
            Known::BridgeAllUnsettled => "BRIDGE_ALL_UNSETTLED",
            Known::BridgeZero => "BRIDGE_ZERO",
            Known::BridgeAmount => "BRIDGE_AMOUNT",
            Known::BridgeFindPending => "BRIDGE_FIND_PENDING",
            Known::BridgeFindOther => "BRIDGE_FIND_OTHER",
            Known::BridgeFindKind => "BRIDGE_FIND_KIND",
            Known::BridgeReverted => "BRIDGE_REVERTED",
        }
    }
}

impl Known {
    pub fn what(self) -> crate::lang::Key {
        use crate::lang::Key as L;
        match self {
            Known::FontMissing => L::FaultWhatFontMissing,
            Known::FileMissing => L::FaultWhatFileMissing,
            Known::Denied => L::FaultWhatDenied,
            Known::NotAFolder => L::FaultWhatNotAFolder,
            Known::KeychainMissing => L::FaultWhatKeychainMissing,
            Known::Entropy => L::FaultWhatEntropy,
            Known::KeyMalformed => L::FaultWhatKeyMalformed,
            Known::SignFailed => L::FaultWhatSignFailed,
            Known::KeystoreParams => L::FaultWhatKeystoreParams,
            Known::KeystoreShape => L::FaultWhatKeystoreShape,
            Known::BadPassword => L::FaultWhatBadPassword,
            Known::Ledger => L::FaultWhatLedger,
            Known::NoHomeDir => L::FaultWhatNoHomeDir,
            Known::SettingsShape => L::FaultWhatSettingsShape,
            Known::AddressShape => L::FaultWhatAddressShape,
            Known::AddressMismatch => L::FaultWhatAddressMismatch,
            Known::Occupied => L::FaultWhatOccupied,
            Known::CopyMismatch => L::FaultWhatCopyMismatch,
            Known::Landing => L::FaultWhatLanding,
            Known::ReadOnly => L::FaultWhatReadOnly,
            Known::MirrorShape => L::FaultWhatMirrorShape,
            Known::MirrorEntry => L::FaultWhatMirrorEntry,
            Known::MirrorOther => L::FaultWhatMirrorOther,
            Known::Locked => L::FaultWhatLocked,
            Known::LockedOut => L::FaultWhatLockedOut,
            Known::PinWrong => L::FaultWhatPinWrong,
            Known::PinShape => L::FaultWhatPinShape,
            Known::PinSet => L::FaultWhatPinSet,
            Known::KeyboxMissing => L::FaultWhatKeyboxMissing,
            Known::KeyboxShape => L::FaultWhatKeyboxShape,
            Known::KeyboxSlot => L::FaultWhatKeyboxSlot,
            Known::KeyboxNotEmpty => L::FaultWhatKeyboxNotEmpty,
            Known::KeyboxLocked => L::FaultWhatKeyboxLocked,
            Known::KdfBelowFloor => L::FaultWhatKdfBelowFloor,
            Known::MachineShape => L::FaultWhatMachineShape,
            Known::InsufficientFunds => L::FaultWhatInsufficientFunds,
            Known::NonceUsed => L::FaultWhatNonceUsed,
            Known::NonceGap => L::FaultWhatNonceGap,
            Known::AlreadyPending => L::FaultWhatAlreadyPending,
            Known::Underpriced => L::FaultWhatUnderpriced,
            Known::GasTooLow => L::FaultWhatGasTooLow,
            Known::ContractRefused => L::FaultWhatContractRefused,
            Known::RateLimited => L::FaultWhatRateLimited,
            Known::MethodMissing => L::FaultWhatMethodMissing,
            Known::NodeAuth => L::FaultWhatNodeAuth,
            Known::ServiceUnserved => L::FaultWhatServiceUnserved,
            Known::ServiceKeyMissing => L::FaultWhatServiceKeyMissing,
            Known::WrongChain => L::FaultWhatWrongChain,
            Known::NodeRefused => L::FaultWhatNodeRefused,
            Known::NodeTls => L::FaultWhatNodeTls,
            Known::ProxyUnreachable => L::FaultWhatProxyUnreachable,
            Known::ProxyCredentialsMissing => L::FaultWhatProxyCredentialsMissing,
            Known::ProxyCredentialsRefused => L::FaultWhatProxyCredentialsRefused,
            Known::NodeTimeout => L::FaultWhatNodeTimeout,
            Known::AnswerTooLong => L::FaultWhatAnswerTooLong,
            Known::AnswerNotJson => L::FaultWhatAnswerNotJson,
            Known::SeatUnseated => L::FaultWhatSeatUnseated,
            Known::SeatDomain => L::FaultWhatSeatDomain,
            Known::BackupNotLanded => L::FaultWhatBackupNotLanded,
            Known::RecoveryNoMatch => L::FaultWhatRecoveryNoMatch,
            Known::PathRelative => L::FaultWhatPathRelative,
            Known::NoEndpoint => L::FaultWhatNoEndpoint,
            Known::Unreachable => L::FaultWhatUnreachable,
            Known::Disagree => L::FaultWhatDisagree,
            Known::ChainShape => L::FaultWhatChainShape,
            Known::LedgerNotFetched => L::FaultWhatLedgerNotFetched,
            Known::NewerElsewhere => L::FaultWhatNewerElsewhere,
            Known::EntryRefused => L::FaultWhatEntryRefused,
            Known::NoGenesis => L::FaultWhatNoGenesis,
            Known::ForkedRoot => L::FaultWhatForkedRoot,
            Known::AuditInput => L::FaultWhatAuditInput,
            Known::NotAdoptable => L::FaultWhatNotAdoptable,
            Known::AlreadyRooted => L::FaultWhatAlreadyRooted,
            Known::RestorePartial => L::FaultWhatRestorePartial,
            Known::CannotLay => L::FaultWhatCannotLay,
            Known::NotAHome => L::FaultWhatNotAHome,
            Known::NoHome => L::FaultWhatNoHome,
            Known::KeyNotStored => L::FaultWhatKeyNotStored,
            Known::GitShape => L::FaultWhatGitShape,
            Known::NotARepo => L::FaultWhatNotARepo,
            Known::RefMissing => L::FaultWhatRefMissing,
            Known::ObjectMissing => L::FaultWhatObjectMissing,
            Known::Broken => L::FaultWhatBroken,
            Known::WouldBreak => L::FaultWhatWouldBreak,
            Known::ContentShape => L::FaultWhatContentShape,
            Known::QueueShape => L::FaultWhatQueueShape,
            Known::QueueEmpty => L::FaultWhatQueueEmpty,
            Known::NoRegistry => L::FaultWhatNoRegistry,
            Known::NoChainId => L::FaultWhatNoChainId,
            Known::GasRefused => L::FaultWhatGasRefused,
            Known::GasNotShown => L::FaultWhatGasNotShown,
            Known::SendFailed => L::FaultWhatSendFailed,
            Known::NotAudited => L::FaultWhatNotAudited,
            Known::CleanWord => L::FaultWhatCleanWord,
            Known::SeatUnhomed => L::FaultWhatSeatUnhomed,
            Known::AuditBehind => L::FaultWhatAuditBehind,
            Known::SubjectMissing => L::FaultWhatSubjectMissing,
            Known::DirEmpty => L::FaultWhatDirEmpty,
            Known::ScanRefused => L::FaultWhatScanRefused,
            Known::FieldMissing => L::FaultWhatFieldMissing,
            Known::KitRefused => L::FaultWhatKitRefused,
            Known::Conflict => L::FaultWhatConflict,
            Known::HandedOver => L::FaultWhatHandedOver,
            Known::NoBytes => L::FaultWhatNoBytes,
            Known::NotARecord => L::FaultWhatNotARecord,
            Known::WorkerPanicked => L::FaultWhatWorkerPanicked,
            Known::OutcomeLost => L::FaultWhatOutcomeLost,
            Known::NotHisBook => L::FaultWhatNotHisBook,
            Known::BookNotWhole => L::FaultWhatBookNotWhole,
            Known::NotThisLedger => L::FaultWhatNotThisLedger,
            Known::NotAGrant => L::FaultWhatNotAGrant,
            Known::AlreadyHeld => L::FaultWhatAlreadyHeld,
            Known::GrantNotHeld => L::FaultWhatGrantNotHeld,
            Known::GrantDirEmpty => L::FaultWhatGrantDirEmpty,
            Known::AlreadyAnchored => L::FaultWhatAlreadyAnchored,
            Known::PayloadRefused => L::FaultWhatPayloadRefused,
            Known::ChainIncomplete => L::FaultWhatChainIncomplete,
            Known::IdentityExists => L::FaultWhatIdentityExists,
            Known::IdentityHereAs => L::FaultWhatIdentityHereAs,
            Known::IdentityNameTaken => L::FaultWhatIdentityNameTaken,
            Known::PlaceOneLine => L::FaultWhatPlaceOneLine,
            Known::NoIdentity => L::FaultWhatNoIdentity,
            Known::PhraseWords => L::FaultWhatPhraseWords,
            Known::PhraseInvalid => L::FaultWhatPhraseInvalid,
            Known::PhraseConfirm => L::FaultWhatPhraseConfirm,
            Known::NoWords => L::FaultWhatNoWords,
            Known::DeleteUnbacked => L::FaultWhatDeleteUnbacked,
            Known::PasswordsDiffer => L::FaultWhatPasswordsDiffer,
            Known::PasswordShort => L::FaultWhatPasswordShort,
            Known::PasswordLong => L::FaultWhatPasswordLong,
            Known::IdentitiesShape => L::FaultWhatIdentitiesShape,
            Known::PublishNoKit => L::FaultWhatPublishNoKit,
            Known::TermsMismatch => L::FaultWhatTermsMismatch,
            Known::GrantFileKit => L::FaultWhatGrantFileKit,
            Known::GrantFileBad => L::FaultWhatGrantFileBad,
            Known::KitFileBad => L::FaultWhatKitFileBad,
            Known::KitFormWord => L::FaultWhatKitFormWord,
            Known::KitOriginalsWord => L::FaultWhatKitOriginalsWord,
            Known::ExtractKit => L::FaultWhatExtractKit,
            Known::ExtractPath => L::FaultWhatExtractPath,
            Known::ExtractNothing => L::FaultWhatExtractNothing,
            Known::ExtractClash => L::FaultWhatExtractClash,
            Known::ExtractName => L::FaultWhatExtractName,
            Known::ExtractNotFolder => L::FaultWhatExtractNotFolder,
            Known::ExtractExists => L::FaultWhatExtractExists,
            Known::ExtractLink => L::FaultWhatExtractLink,
            Known::ExtractChanged => L::FaultWhatExtractChanged,
            Known::ExtractLanding => L::FaultWhatExtractLanding,
            Known::AddressedNotRecipient => L::FaultWhatAddressedNotRecipient,
            Known::AddressedBroken => L::FaultWhatAddressedBroken,
            Known::AddressedHead => L::FaultWhatAddressedHead,
            Known::AddressedElsewhere => L::FaultWhatAddressedElsewhere,
            Known::AddressedKeyShape => L::FaultWhatAddressedKeyShape,
            Known::AddressedBoth => L::FaultWhatAddressedBoth,
            Known::AddressedFolder => L::FaultWhatAddressedFolder,
            Known::AddressNotAnchored => L::FaultWhatAddressNotAnchored,
            Known::AddressChainUnread => L::FaultWhatAddressChainUnread,
            Known::AddressKeyUnproven => L::FaultWhatAddressKeyUnproven,
            Known::RemoteKit => L::FaultWhatRemoteKit,
            Known::RemoteStatus => L::FaultWhatRemoteStatus,
            Known::RemoteRedirect => L::FaultWhatRemoteRedirect,
            Known::RemoteTooLarge => L::FaultWhatRemoteTooLarge,
            Known::RemoteTimeout => L::FaultWhatRemoteTimeout,
            Known::RemoteUnreachable => L::FaultWhatRemoteUnreachable,
            Known::RemoteCert => L::FaultWhatRemoteCert,
            Known::RemoteNotHttps => L::FaultWhatRemoteNotHttps,
            Known::NotAnOriginal => L::FaultWhatNotAnOriginal,
            Known::TraceFull => L::FaultWhatTraceFull,
            Known::LocalSeal => L::FaultWhatLocalSeal,
            Known::RecoveryNotPrimary => L::FaultWhatRecoveryNotPrimary,
            Known::PrimaryDelete => L::FaultWhatPrimaryDelete,
            Known::PrimaryNoKeyFile => L::FaultWhatPrimaryNoKeyFile,
            Known::PrimaryAlready => L::FaultWhatPrimaryAlready,
            Known::BackupPassword => L::FaultWhatBackupPassword,
            Known::BackupNotOurs => L::FaultWhatBackupNotOurs,
            Known::BackupTooNew => L::FaultWhatBackupTooNew,
            Known::BackupShape => L::FaultWhatBackupShape,
            Known::Rekeying => L::FaultWhatRekeying,
            Known::BackupNoIdentity => L::FaultWhatBackupNoIdentity,
            Known::HomeUnreachable => L::FaultWhatHomeUnreachable,
            Known::BusyForRekey => L::FaultWhatBusyForRekey,
            Known::DialogUnavailable => L::FaultWhatDialogUnavailable,
            Known::LocalSetAside => L::FaultWhatLocalSetAside,
            Known::EntriesUnreadable => L::FaultWhatEntriesUnreadable,
            Known::NetworkListed => L::FaultWhatNetworkListed,
            Known::InsideHome => L::FaultWhatInsideHome,
            Known::DoorShut => L::FaultWhatDoorShut,
            Known::DoorUnread => L::FaultWhatDoorUnread,
            Known::InFlight => L::FaultWhatInFlight,
            Known::CliPathTaken => L::FaultWhatCliPathTaken,
            Known::CliPathCancelled => L::FaultWhatCliPathCancelled,
            Known::CliPathNotAllowed => L::FaultWhatCliPathNotAllowed,
            Known::CliPathUnsupported => L::FaultWhatCliPathUnsupported,
            Known::BatchVoided => L::FaultWhatBatchVoided,
            Known::CredentialExpired => L::FaultWhatCredentialExpired,
            Known::CredentialMissing => L::FaultWhatCredentialMissing,
            Known::CredentialShape => L::FaultWhatCredentialShape,
            Known::HomeHeld => L::FaultWhatHomeHeld,
            Known::MachineHeld => L::FaultWhatMachineHeld,
            Known::CliAloneOn => L::SetCliDesktopGrey,
            Known::CliAloneDropped => L::FaultWhatCliAloneDropped,
            Known::HomeOtherMachine => L::FaultWhatHomeOtherMachine,
            Known::CliWriting => L::FaultWhatCliWriting,
            Known::ReadsUnkept => L::FaultWhatReadsUnkept,
            Known::HandedOff => L::FaultWhatHandedOff,
            Known::OnChain => L::FaultWhatOnChain,
            Known::TooEarly => L::FaultWhatTooEarly,
            Known::UpgradeHanded => L::FaultWhatUpgradeHanded,
            Known::NotMoved => L::FaultWhatNotMoved,
            Known::NotATarget => L::FaultWhatNotATarget,
            Known::ChainInBasis => L::FaultWhatChainInBasis,
            Known::OfficeNotInWords => L::FaultWhatOfficeNotInWords,
            Known::RotateOwed => L::FaultWhatRotateOwed,
            Known::RotateBookless => L::FaultWhatRotateBookless,
            Known::BookCode => L::FaultWhatBookCode,
            Known::NotIncluded => L::FaultWhatNotIncluded,
            Known::NoNoticeVenue => L::FaultWhatNoNoticeVenue,
            Known::NoticeContract => L::FaultWhatNoticeContract,
            Known::RootNotInBook => L::FaultWhatRootNotInBook,
            Known::NotAcceded => L::FaultWhatNotAcceded,
            Known::OfficeElsewhere => L::FaultWhatOfficeElsewhere,
            Known::OfficeIsContract => L::FaultWhatOfficeIsContract,
            Known::RootKeyAbsent => L::FaultWhatRootKeyAbsent,
            Known::FaceUnread => L::FaultWhatFaceUnread,
            Known::FaceNoHome => L::FaultWhatFaceNoHome,
            Known::FaceRotating => L::FaultWhatFaceRotating,
            Known::FaceUnwritable => L::FaultWhatFaceUnwritable,
            Known::ConsentRefused => L::FaultWhatConsentRefused,
            Known::FaceRow => L::FaultWhatFaceRow,
            Known::FaceHomeChain => L::FaultWhatFaceHomeChain,
            Known::RegistryCode => L::FaultWhatRegistryCode,
            Known::RotateUnseated => L::FaultWhatRotateUnseated,
            Known::RotateUnentered => L::FaultWhatRotateUnentered,
            Known::BookClosed => L::FaultWhatBookClosed,
            Known::CredentialPassMissing => L::FaultWhatCredentialPassMissing,
            Known::CredentialPassUnknown => L::FaultWhatCredentialPassUnknown,
            Known::CredentialNote => L::FaultWhatCredentialNote,
            Known::CredentialFull => L::FaultWhatCredentialFull,
            Known::CredentialRowGone => L::FaultWhatCredentialRowGone,
            Known::CredentialReclaimed => L::FaultWhatCredentialReclaimed,
            Known::FaceSealed => L::FaultWhatFaceSealed,
            Known::IdentityAmbiguous => L::FaultWhatIdentityAmbiguous,
            Known::WordsUnwritten => L::FaultWhatWordsUnwritten,
            Known::NetworkOtherChain => L::FaultWhatNetworkOtherChain,
            Known::ChainNotAdded => L::FaultWhatChainNotAdded,
            Known::NotInList => L::FaultWhatNotInList,
            Known::TestModeFixed => L::FaultWhatTestModeFixed,
            Known::TestModeWatching => L::FaultWhatTestModeWatching,
            Known::ChainKept => L::FaultWhatChainKept,
            Known::ContractCheck => L::FaultWhatContractCheck,
            Known::CliQueueOnly => L::FaultWhatCliQueueOnly,
            Known::ForCell => L::FaultWhatForCell,
            Known::NothingInRange => L::FaultWhatNothingInRange,
            Known::NoCopy => L::FaultWhatNoCopy,
            Known::FetchConflict => L::FaultWhatFetchConflict,
            Known::HomeNotOpen => L::FaultWhatHomeNotOpen,
            Known::AlreadyQueued => L::FaultWhatAlreadyQueued,
            Known::NothingOut => L::FaultWhatNothingOut,
            Known::TxNotOut => L::FaultWhatTxNotOut,
            Known::CapBelow => L::FaultWhatCapBelow,
            Known::PriceNotAbove => L::FaultWhatPriceNotAbove,
            Known::PriceUnread => L::FaultWhatPriceUnread,
            Known::ResendsSpent => L::FaultWhatResendsSpent,
            Known::NothingToFetch => L::FaultWhatNothingToFetch,
            Known::BridgeNoLane => L::FaultWhatBridgeNoLane,
            Known::BridgeNotHome => L::FaultWhatBridgeNotHome,
            Known::BridgeNoBridge => L::FaultWhatBridgeNoBridge,
            Known::BridgeInFlight => L::FaultWhatBridgeInFlight,
            Known::BridgeUnread => L::FaultWhatBridgeUnread,
            Known::BridgeUnsaved => L::FaultWhatBridgeUnsaved,
            Known::BridgeShort => L::FaultWhatBridgeShort,
            Known::BridgeAllUnsettled => L::FaultWhatBridgeAllUnsettled,
            Known::BridgeZero => L::FaultWhatBridgeZero,
            Known::BridgeAmount => L::FaultWhatBridgeAmount,
            Known::BridgeFindPending => L::FaultWhatBridgeFindPending,
            Known::BridgeFindOther => L::FaultWhatBridgeFindOther,
            Known::BridgeFindKind => L::FaultWhatBridgeFindKind,
            Known::BridgeReverted => L::FaultWhatBridgeReverted,
        }
    }

    pub fn next(self) -> Option<crate::lang::Key> {
        use crate::lang::Key as L;
        match self {
            Known::FontMissing => Some(L::FaultNextFontMissing),
            Known::FileMissing => Some(L::FaultNextFileMissing),
            Known::Denied => Some(L::FaultNextDenied),
            Known::NotAFolder => Some(L::FaultNextNotAFolder),
            Known::KeychainMissing => Some(L::FaultNextKeychainMissing),
            Known::Entropy => Some(L::FaultNextEntropy),
            Known::KeyMalformed => Some(L::FaultNextKeyMalformed),
            Known::SignFailed => Some(L::FaultNextSignFailed),
            Known::KeystoreParams => Some(L::FaultNextKeystoreParams),
            Known::KeystoreShape => Some(L::FaultNextKeystoreShape),
            Known::BadPassword => Some(L::FaultNextBadPassword),
            Known::Ledger => Some(L::FaultNextLedger),
            Known::NoHomeDir => Some(L::FaultNextNoHomeDir),
            Known::SettingsShape => Some(L::FaultNextSettingsShape),
            Known::AddressShape => Some(L::FaultNextAddressShape),
            Known::AddressMismatch => Some(L::FaultNextAddressMismatch),
            Known::Occupied => Some(L::FaultNextOccupied),
            Known::CopyMismatch => Some(L::FaultNextCopyMismatch),
            Known::Landing => Some(L::FaultNextLanding),
            Known::ReadOnly => Some(L::FaultNextReadOnly),
            Known::MirrorShape => Some(L::FaultNextMirrorShape),
            Known::MirrorEntry => Some(L::FaultNextMirrorEntry),
            Known::MirrorOther => Some(L::FaultNextMirrorOther),
            Known::Locked => Some(L::FaultNextLocked),
            Known::LockedOut => Some(L::FaultNextLockedOut),
            Known::PinWrong => Some(L::FaultNextPinWrong),
            Known::PinShape => Some(L::FaultNextPinShape),
            Known::PinSet => Some(L::FaultNextPinSet),
            Known::KeyboxMissing => Some(L::FaultNextKeyboxMissing),
            Known::KeyboxShape => Some(L::FaultNextKeyboxShape),
            Known::KeyboxSlot => Some(L::FaultNextKeyboxSlot),
            Known::KeyboxNotEmpty => Some(L::FaultNextKeyboxNotEmpty),
            Known::KeyboxLocked => Some(L::FaultNextKeyboxLocked),
            Known::KdfBelowFloor => Some(L::FaultNextKdfBelowFloor),
            Known::MachineShape => Some(L::FaultNextMachineShape),
            Known::InsufficientFunds => Some(L::FaultNextInsufficientFunds),
            Known::NonceUsed => Some(L::FaultNextNonceUsed),
            Known::NonceGap => Some(L::FaultNextNonceGap),
            Known::AlreadyPending => Some(L::FaultNextAlreadyPending),
            Known::Underpriced => Some(L::FaultNextUnderpriced),
            Known::GasTooLow => Some(L::FaultNextGasTooLow),
            Known::ContractRefused => Some(L::FaultNextContractRefused),
            Known::RateLimited => Some(L::FaultNextRateLimited),
            Known::MethodMissing => Some(L::FaultNextMethodMissing),
            Known::NodeAuth => Some(L::FaultNextNodeAuth),
            Known::ServiceUnserved => Some(L::FaultNextServiceUnserved),
            Known::ServiceKeyMissing => Some(L::FaultNextServiceKeyMissing),
            Known::WrongChain => Some(L::FaultNextWrongChain),
            Known::NodeRefused => Some(L::FaultNextNodeRefused),
            Known::NodeTls => Some(L::FaultNextNodeTls),
            Known::ProxyUnreachable => Some(L::FaultNextProxyUnreachable),
            Known::ProxyCredentialsMissing => Some(L::FaultNextProxyCredentialsMissing),
            Known::ProxyCredentialsRefused => Some(L::FaultNextProxyCredentialsRefused),
            Known::NodeTimeout => Some(L::FaultNextNodeTimeout),
            Known::AnswerTooLong => Some(L::FaultNextAnswerTooLong),
            Known::AnswerNotJson => Some(L::FaultNextAnswerNotJson),
            Known::SeatUnseated => Some(L::FaultNextSeatUnseated),
            Known::SeatDomain => Some(L::FaultNextSeatDomain),
            Known::BackupNotLanded => Some(L::FaultNextBackupNotLanded),
            Known::RecoveryNoMatch => Some(L::FaultNextRecoveryNoMatch),
            Known::PathRelative => Some(L::FaultNextPathRelative),
            Known::NoEndpoint => Some(L::FaultNextNoEndpoint),
            Known::Unreachable => Some(L::FaultNextUnreachable),
            Known::Disagree => Some(L::FaultNextDisagree),
            Known::ChainShape => Some(L::FaultNextChainShape),
            Known::LedgerNotFetched => Some(L::FaultNextLedgerNotFetched),
            Known::NewerElsewhere => Some(L::FaultNextNewerElsewhere),
            Known::EntryRefused => Some(L::FaultNextEntryRefused),
            Known::NoGenesis => Some(L::FaultNextNoGenesis),
            Known::ForkedRoot => Some(L::FaultNextForkedRoot),
            Known::AuditInput => Some(L::FaultNextAuditInput),
            Known::NotAdoptable => Some(L::FaultNextNotAdoptable),
            Known::AlreadyRooted => Some(L::FaultNextAlreadyRooted),
            Known::RestorePartial => Some(L::FaultNextRestorePartial),
            Known::CannotLay => Some(L::FaultNextCannotLay),
            Known::NotAHome => Some(L::FaultNextNotAHome),
            Known::NoHome => Some(L::FaultNextNoHome),
            Known::KeyNotStored => Some(L::FaultNextKeyNotStored),
            Known::GitShape => Some(L::FaultNextGitShape),
            Known::NotARepo => Some(L::FaultNextNotARepo),
            Known::RefMissing => Some(L::FaultNextRefMissing),
            Known::ObjectMissing => Some(L::FaultNextObjectMissing),
            Known::Broken => Some(L::FaultNextBroken),
            Known::WouldBreak => Some(L::FaultNextWouldBreak),
            Known::ContentShape => Some(L::FaultNextContentShape),
            Known::QueueShape => Some(L::FaultNextQueueShape),
            Known::QueueEmpty => Some(L::FaultNextQueueEmpty),
            Known::NoRegistry => Some(L::FaultNextNoRegistry),
            Known::NoChainId => Some(L::FaultNextNoChainId),
            Known::GasRefused => Some(L::FaultNextGasRefused),
            Known::GasNotShown => Some(L::FaultNextGasNotShown),
            Known::SendFailed => Some(L::FaultNextSendFailed),
            Known::NotAudited => Some(L::FaultNextNotAudited),
            Known::CleanWord => Some(L::FaultNextCleanWord),
            Known::SeatUnhomed => Some(L::FaultNextSeatUnhomed),
            Known::AuditBehind => Some(L::FaultNextAuditBehind),
            Known::SubjectMissing => Some(L::FaultNextSubjectMissing),
            Known::DirEmpty => Some(L::FaultNextDirEmpty),
            Known::ScanRefused => Some(L::FaultNextScanRefused),
            Known::FieldMissing => Some(L::FaultNextFieldMissing),
            Known::KitRefused => Some(L::FaultNextKitRefused),
            Known::Conflict => Some(L::FaultNextConflict),
            Known::HandedOver => Some(L::FaultNextHandedOver),
            Known::NoBytes => Some(L::FaultNextNoBytes),
            Known::NotARecord => Some(L::FaultNextNotARecord),
            Known::WorkerPanicked => Some(L::FaultNextWorkerPanicked),
            Known::OutcomeLost => Some(L::FaultNextOutcomeLost),
            Known::NotHisBook => Some(L::FaultNextNotHisBook),
            Known::BookNotWhole => Some(L::FaultNextBookNotWhole),
            Known::NotThisLedger => Some(L::FaultNextNotThisLedger),
            Known::NotAGrant => Some(L::FaultNextNotAGrant),
            Known::AlreadyHeld => Some(L::FaultNextAlreadyHeld),
            Known::GrantNotHeld => Some(L::FaultNextGrantNotHeld),
            Known::GrantDirEmpty => Some(L::FaultNextGrantDirEmpty),
            Known::AlreadyAnchored => Some(L::FaultNextAlreadyAnchored),
            Known::PayloadRefused => Some(L::FaultNextPayloadRefused),
            Known::ChainIncomplete => Some(L::FaultNextChainIncomplete),
            Known::IdentityExists => Some(L::FaultNextIdentityExists),
            Known::IdentityHereAs => Some(L::FaultNextIdentityHereAs),
            Known::IdentityNameTaken => Some(L::FaultNextIdentityNameTaken),
            Known::PlaceOneLine => Some(L::FaultNextPlaceOneLine),
            Known::NoIdentity => Some(L::FaultNextNoIdentity),
            Known::PhraseWords => Some(L::FaultNextPhraseWords),
            Known::PhraseInvalid => Some(L::FaultNextPhraseInvalid),
            Known::PhraseConfirm => Some(L::FaultNextPhraseConfirm),
            Known::NoWords => Some(L::FaultNextNoWords),
            Known::DeleteUnbacked => Some(L::FaultNextDeleteUnbacked),
            Known::PasswordsDiffer => Some(L::FaultNextPasswordsDiffer),
            Known::PasswordShort => Some(L::FaultNextPasswordShort),
            Known::PasswordLong => Some(L::FaultNextPasswordLong),
            Known::IdentitiesShape => Some(L::FaultNextIdentitiesShape),
            Known::PublishNoKit => Some(L::FaultNextPublishNoKit),
            Known::TermsMismatch => Some(L::FaultNextTermsMismatch),
            Known::GrantFileKit => Some(L::FaultNextGrantFileKit),
            Known::GrantFileBad => Some(L::FaultNextGrantFileBad),
            Known::KitFileBad => Some(L::FaultNextKitFileBad),
            Known::KitFormWord => Some(L::FaultNextKitFormWord),
            Known::KitOriginalsWord => Some(L::FaultNextKitOriginalsWord),
            Known::ExtractKit | Known::ExtractPath | Known::ExtractNothing | Known::ExtractClash | Known::ExtractName | Known::ExtractNotFolder | Known::ExtractExists | Known::ExtractLink | Known::ExtractChanged | Known::ExtractLanding => None,
            Known::AddressedNotRecipient | Known::AddressedBroken | Known::AddressedHead | Known::AddressedElsewhere | Known::AddressedKeyShape | Known::AddressedBoth | Known::AddressedFolder | Known::AddressNotAnchored | Known::AddressChainUnread | Known::AddressKeyUnproven => None,
            Known::RemoteKit => Some(L::FaultNextRemoteKit),
            Known::RemoteStatus => Some(L::FaultNextRemoteStatus),
            Known::RemoteRedirect => Some(L::FaultNextRemoteRedirect),
            Known::RemoteTooLarge => Some(L::FaultNextRemoteTooLarge),
            Known::RemoteTimeout => Some(L::FaultNextRemoteTimeout),
            Known::RemoteUnreachable => Some(L::FaultNextRemoteUnreachable),
            Known::RemoteCert => Some(L::FaultNextRemoteCert),
            Known::RemoteNotHttps => Some(L::FaultNextRemoteNotHttps),
            Known::NotAnOriginal => Some(L::FaultNextNotAnOriginal),
            Known::TraceFull => Some(L::FaultNextTraceFull),
            Known::LocalSeal => Some(L::FaultNextLocalSeal),
            Known::RecoveryNotPrimary => Some(L::FaultNextRecoveryNotPrimary),
            Known::PrimaryDelete => Some(L::FaultNextPrimaryDelete),
            Known::PrimaryNoKeyFile => Some(L::FaultNextPrimaryNoKeyFile),
            Known::PrimaryAlready => Some(L::FaultNextPrimaryAlready),
            Known::BackupPassword => Some(L::FaultNextBackupPassword),
            Known::BackupNotOurs => Some(L::FaultNextBackupNotOurs),
            Known::BackupTooNew => Some(L::FaultNextBackupTooNew),
            Known::BackupShape => Some(L::FaultNextBackupShape),
            Known::Rekeying => Some(L::FaultNextRekeying),
            Known::BackupNoIdentity => Some(L::FaultNextBackupNoIdentity),
            Known::HomeUnreachable => Some(L::FaultNextHomeUnreachable),
            Known::BusyForRekey => Some(L::FaultNextBusyForRekey),
            Known::DialogUnavailable => Some(L::FaultNextDialogUnavailable),
            Known::LocalSetAside => Some(L::FaultNextLocalSetAside),
            Known::EntriesUnreadable => Some(L::FaultNextEntriesUnreadable),
            Known::NetworkListed => Some(L::FaultNextNetworkListed),
            Known::InsideHome => Some(L::FaultNextInsideHome),
            Known::DoorShut => Some(L::FaultNextDoorShut),
            Known::DoorUnread => Some(L::FaultNextDoorUnread),
            Known::InFlight => Some(L::FaultNextInFlight),
            Known::CliPathTaken => Some(L::FaultNextCliPathTaken),
            Known::CliPathCancelled => Some(L::FaultNextCliPathCancelled),
            Known::CliPathNotAllowed => Some(L::FaultNextCliPathNotAllowed),
            Known::CliPathUnsupported => Some(L::FaultNextCliPathUnsupported),
            Known::BatchVoided => Some(L::FaultNextBatchVoided),
            Known::CredentialExpired => Some(L::FaultNextCredentialExpired),
            Known::CredentialMissing => Some(L::FaultNextCredentialMissing),
            Known::CredentialShape => Some(L::FaultNextCredentialShape),
            Known::HomeHeld => Some(L::FaultNextHomeHeld),
            Known::MachineHeld => Some(L::FaultNextMachineHeld),
            Known::CliAloneOn => Some(L::FaultNextCliAloneOn),
            Known::CliAloneDropped => None,
            Known::HomeOtherMachine => Some(L::FaultNextHomeOtherMachine),
            Known::CliWriting => Some(L::FaultNextCliWriting),
            Known::ReadsUnkept => None,
            Known::HandedOff => Some(L::FaultNextHandedOff),
            Known::OnChain => Some(L::FaultNextOnChain),
            Known::TooEarly => Some(L::FaultNextTooEarly),
            Known::UpgradeHanded => Some(L::FaultNextUpgradeHanded),
            Known::NotMoved => Some(L::FaultNextNotMoved),
            Known::NotATarget => Some(L::FaultNextNotATarget),
            Known::ChainInBasis => None,
            Known::OfficeNotInWords => Some(L::FaultNextOfficeNotInWords),
            Known::RotateOwed => None,
            Known::RotateBookless => None,
            Known::BookCode => None,
            Known::NotIncluded => Some(L::FaultNextNotIncluded),
            Known::NoNoticeVenue => None,
            Known::NoticeContract => None,
            Known::RootNotInBook => Some(L::FaultNextRootNotInBook),
            Known::NotAcceded => Some(L::FaultNextNotAcceded),
            Known::OfficeElsewhere => None,
            Known::OfficeIsContract => None,
            Known::RootKeyAbsent => None,
            Known::FaceUnread => Some(L::FaultNextFaceUnread),
            Known::FaceNoHome => Some(L::FaultNextFaceNoHome),
            Known::FaceRotating => Some(L::FaultNextFaceRotating),
            Known::FaceUnwritable => None,
            Known::ConsentRefused => None,
            Known::FaceRow => None,
            Known::FaceHomeChain => None,
            Known::RegistryCode => None,
            Known::RotateUnseated => Some(L::FaultNextRotateUnseated),
            Known::RotateUnentered => Some(L::FaultNextRotateUnentered),
            Known::BookClosed => Some(L::FaultNextBookClosed),
            Known::CredentialPassMissing => None,
            Known::CredentialPassUnknown => None,
            Known::CredentialNote => None,
            Known::CredentialFull => Some(L::FaultNextCredentialFull),
            Known::CredentialRowGone => None,
            Known::CredentialReclaimed => Some(L::FaultNextCredentialReclaimed),
            Known::FaceSealed => Some(L::FaultNextFaceSealed),
            Known::IdentityAmbiguous => Some(L::FaultNextIdentityAmbiguous),
            Known::WordsUnwritten => Some(L::FaultNextWordsUnwritten),
            Known::NetworkOtherChain => Some(L::FaultNextNetworkOtherChain),
            Known::ChainNotAdded => None,
            Known::NotInList => Some(L::FaultNextNotInList),
            Known::TestModeFixed => None,
            Known::TestModeWatching => None,
            Known::ChainKept => None,
            Known::ContractCheck => None,
            Known::CliQueueOnly => Some(L::FaultNextCliQueueOnly),
            Known::ForCell => Some(L::FaultNextForCell),
            Known::NothingInRange => Some(L::FaultNextNothingInRange),
            Known::NoCopy => Some(L::FaultNextNoCopy),
            Known::FetchConflict => Some(L::FaultNextFetchConflict),
            Known::HomeNotOpen => Some(L::FaultNextHomeNotOpen),
            Known::AlreadyQueued => Some(L::FaultNextAlreadyQueued),
            Known::NothingOut => Some(L::FaultNextNothingOut),
            Known::TxNotOut => Some(L::FaultNextTxNotOut),
            Known::CapBelow => Some(L::FaultNextCapBelow),
            Known::PriceNotAbove => Some(L::FaultNextPriceNotAbove),
            Known::PriceUnread => Some(L::FaultNextPriceUnread),
            Known::ResendsSpent => Some(L::FaultNextResendsSpent),
            Known::NothingToFetch => Some(L::FaultNextNothingToFetch),
            Known::BridgeNoLane => Some(L::FaultNextBridgeNoLane),
            Known::BridgeNotHome => Some(L::FaultNextBridgeNotHome),
            Known::BridgeNoBridge => Some(L::FaultNextBridgeNoBridge),
            Known::BridgeInFlight => Some(L::FaultNextBridgeInFlight),
            Known::BridgeUnread => Some(L::FaultNextBridgeUnread),
            Known::BridgeUnsaved => Some(L::FaultNextBridgeUnsaved),
            Known::BridgeShort => Some(L::FaultNextBridgeShort),
            Known::BridgeAllUnsettled => Some(L::FaultNextBridgeAllUnsettled),
            Known::BridgeZero => Some(L::FaultNextBridgeZero),
            Known::BridgeAmount => Some(L::FaultNextBridgeAmount),
            Known::BridgeFindPending => Some(L::FaultNextBridgeFindPending),
            Known::BridgeFindOther => None,
            Known::BridgeFindKind => None,
            Known::BridgeReverted => Some(L::FaultNextBridgeReverted),
        }
    }
}

pub(crate) fn spoken((zh, en): (&'static str, &'static str)) -> &'static str {
    match crate::lang::lang() {
        crate::lang::Lang::Zh => zh,
        crate::lang::Lang::En => en,
    }
}

pub fn translate(k: Known) -> (&'static str, &'static str) {
    match k {
        Known::FontMissing => ("系统中未找到该字体,界面已改用替代字体", "The system lacks this font; the interface uses a fallback font"),
        Known::FileMissing => ("文件不在磁盘上", "The file is not on disk"),
        Known::Denied => ("没有读写该位置的权限", "No permission to read or write this location"),
        Known::NotAFolder => ("路径中的某一级不是文件夹", "A part of the path is not a folder"),
        Known::KeychainMissing => ("本机密钥库中尚无此密钥", "This key is not yet in the local key store"),
        Known::Entropy => ("本次无法从系统熵生成可用的密钥", "No usable key could be made from system entropy this time"),
        Known::KeyMalformed => ("取回的密钥格式无效,未使用", "The key read back has the wrong format and was not used"),
        Known::SignFailed => ("无法用此密钥签名", "This key could not sign"),
        Known::KeystoreParams => ("该 keystore 的 scrypt 参数格式无效", "This keystore's scrypt parameters are malformed"),
        Known::KeystoreShape => ("该 keystore 的格式不符合 V3", "This keystore is not in V3 format"),
        Known::BadPassword => ("密码错误:该 keystore 的校验值不一致", "Wrong password: the keystore's check value does not match"),
        Known::Ledger => ("账本目录校验未通过,原因见错误详情", "The ledger folder failed its check; the reason is in the error details"),
        Known::NoHomeDir => ("环境中没有 HOME,无法确定数据目录的位置", "HOME is not set, so the data folder's place is unknown"),
        Known::SettingsShape => ("设置文件格式无效", "The settings file is malformed"),
        Known::AddressShape => ("粘贴的内容不是地址", "What was pasted is not an address"),
        Known::AddressMismatch => ("文件中的地址与解出的密钥不一致", "The address in the file does not match the key it opens to"),
        Known::Occupied => ("该路径上已有内容,未覆盖", "Something is already at that path; it was not overwritten"),
        Known::CopyMismatch => ("复制后逐个核对字节,有文件不一致", "Bytes were compared after copying, and some files differ"),
        Known::Landing => ("保存文件失败,原因见错误详情", "Saving the file failed; the reason is in the error details"),
        Known::ReadOnly => ("此数据目录已由另一个写入者打开,本窗口只读", "Another writer has this data folder open; this window is read-only"),
        Known::MirrorShape => ("该账本镜像格式无效", "This ledger mirror is malformed"),
        Known::MirrorEntry => ("该账本镜像中有条目重新核验未通过,整个镜像未接收", "An entry in this ledger mirror failed its re-check, so the whole mirror was refused"),
        Known::MirrorOther => ("该位置存放的是另一本账本的备份", "The backup at that location is of another ledger"),
        Known::Locked => ("密钥库已锁定,使用密钥前请先解锁", "The key store is locked; unlock it before using a key"),
        Known::LockedOut => ("口令连续错误次数已满,只能用助记词或密钥文件恢复", "Too many wrong passcodes in a row; only the recovery phrase or a key file can recover now"),
        Known::PinWrong => ("口令错误", "Wrong passcode"),
        Known::PinShape => ("口令不符合规则", "The passcode does not meet the rules"),
        Known::PinSet => ("本机已设置口令", "This machine already has a passcode"),
        Known::KeyboxMissing => ("本机尚无密钥库", "This machine has no key store yet"),
        Known::KeyboxShape => ("密钥库文件格式无效", "The key store file is malformed"),
        Known::KeyboxSlot => ("密钥库中的槽位与主钥不一致", "A key store slot does not match the master key"),
        Known::KeyboxNotEmpty => ("密钥库不为空,未重置", "The key store is not empty; it was not reset"),
        Known::KeyboxLocked => ("无法获取密钥库的锁", "The key store's lock could not be taken"),
        Known::KdfBelowFloor => ("密钥库文件声明的加密参数低于本机的下限,未据此打开或加密", "The key store file declares encryption parameters below this machine's floor; it was neither opened nor sealed with them"),
        Known::MachineShape => ("本机设置文件格式无效", "The machine settings file is malformed"),
        Known::InsufficientFunds => ("签名地址的余额不足以支付该交易的费用上限", "The signing address cannot cover this transaction's fee cap"),
        Known::NonceUsed => ("节点返回:该交易的序号已被使用", "The node reports this transaction's nonce is already used"),
        Known::NonceGap => ("该账户在这条链上更早的一个交易序号还空着:未签名也未发送任何交易", "An earlier nonce of this account on this chain is still empty: no transaction was signed or sent"),
        Known::AlreadyPending => ("节点返回:同一交易已在交易池中", "The node reports the same transaction is already in its pool"),
        Known::Underpriced => ("节点返回:该交易的出价过低", "The node reports this transaction is underpriced"),
        Known::GasTooLow => ("节点返回:该交易的 gas 不足", "The node reports this transaction's gas is too low"),
        Known::ContractRefused => ("登记合约拒绝了该交易(执行回滚)", "The registry contract refused this transaction (execution reverted)"),
        Known::RateLimited => ("节点限制了请求频率", "The node is rate-limiting requests"),
        Known::MethodMissing => ("该节点不支持此方法", "This node does not offer this method"),
        Known::NodeAuth => ("节点需要凭据", "The node requires credentials"),
        Known::ServiceUnserved => ("REST 服务不支持此请求", "The REST service does not serve this request"),
        Known::ServiceKeyMissing => ("本机没有该 REST 服务的密钥", "This machine has no key for that REST service"),
        Known::WrongChain => ("节点的链号与所选网络不一致", "The node's chain id does not match the chosen network"),
        Known::NodeRefused => ("节点拒绝了请求,原文见错误详情", "The node refused; its own words are in the error details"),
        Known::NodeTls => ("未能与节点建立安全连接(出错的层级见错误详情)", "A secure connection to the node failed (the failing layer is in the error details)"),
        Known::ProxyUnreachable => ("无法经代理连接(代理及原因见错误详情)", "Could not connect through the proxy (the proxy and the reason are in the error details)"),
        Known::ProxyCredentialsMissing => ("代理需要用户名与密码,但未提供(代理及原文见错误详情)", "The proxy needs a user name and password, and none were given (the proxy and its words are in the error details)"),
        Known::ProxyCredentialsRefused => ("代理拒绝了所给的用户名与密码(代理及原文见错误详情)", "The proxy refused the user name and password given (the proxy and its words are in the error details)"),
        Known::NodeTimeout => ("节点未在时限内完成响应", "The node did not finish responding in time"),
        Known::AnswerTooLong => ("节点的响应超过字节上限", "The node's response passed the byte limit"),
        Known::AnswerNotJson => ("节点的响应不是 JSON", "The node's response is not JSON"),
        Known::SeatUnseated => ("当前身份没有密钥", "The current identity has no key"),
        Known::SeatDomain => ("当前身份不能签此类内容", "The current identity does not sign this kind of content"),
        Known::BackupNotLanded => ("密钥文件未能写入磁盘", "The key file was not written to disk"),
        Known::RecoveryNoMatch => ("所给内容无法打开本机的密钥库", "What was given does not open this machine's key store"),
        Known::PathRelative => ("保存位置为空或是相对路径", "The save location is empty or a relative path"),
        Known::NoEndpoint => ("尚未配置任何链节点", "No chain node is set up yet"),
        Known::Unreachable => ("已配置的节点均无法连接", "None of the set-up nodes could be reached"),
        Known::Disagree => ("节点之间结果不一致,无法得出可依据的读数", "The nodes' results differ, so no reading can be relied on"),
        Known::ChainShape => ("链上返回的内容格式无效", "What came back from the chain is malformed"),
        Known::LedgerNotFetched => ("导入的身份尚未与链上核对账本末尾:账本与此密钥的上链记录核对无缺后才能写入", "The imported identity's ledger has not been checked against the chain yet: writing opens once the ledger matches this key's on-chain records with nothing missing"),
        Known::NewerElsewhere => ("链上有本世系的上链记录,而本机没有对应条目:其他设备上有更新的条目,或同一位置另签过一条", "The chain holds this lineage's records but this machine lacks their entries: newer entries exist elsewhere, or another entry was signed at the same position"),
        Known::EntryRefused => ("规则拒绝了该条目,拒绝原因见错误详情", "The rules refused this entry; the reason is in the error details"),
        Known::NoGenesis => ("此账本中尚无创建账本的条目", "This ledger has no ledger-creation entry yet"),
        Known::ForkedRoot => ("此账本中有多个根", "This ledger has more than one root"),
        Known::AuditInput => ("无法组成审计输入", "The audit input could not be put together"),
        Known::NotAdoptable => ("该目录中有无法读取或核验未通过的条目,整个目录未接收", "This folder holds entries that cannot be read or fail their check, so the whole folder was refused"),
        Known::AlreadyRooted => ("此账本已有创建账本的条目;一本账本只有一个根", "This ledger already has its creation entry; a ledger has one root"),
        Known::RestorePartial => ("恢复只完成了一部分,已写入的条目见错误详情", "The restore finished only in part; the entries written are in the error details"),
        Known::CannotLay => ("无法创建数据目录:磁盘上未写入任何内容", "The data folder could not be made: nothing was written to disk"),
        Known::NotAHome => ("该位置既不是数据目录也不是空文件夹,未打开也未在其中创建", "This place is neither a data folder nor an empty folder; it was neither opened nor built in"),
        Known::NoHome => ("尚未打开数据目录", "No data folder is open yet"),
        Known::KeyNotStored => ("本机密钥库报告已保存,但取回的不是同一密钥", "The key store reported the key saved, but a different key was read back"),
        Known::GitShape => ("无法读取 git 数据", "The git data cannot be read"),
        Known::NotARepo => ("该位置不是 git 仓库", "This place is not a git repository"),
        Known::RefMissing => ("仓库中未找到该引用", "The reference is not in the repository"),
        Known::ObjectMissing => ("对象库中没有该对象", "The object store lacks this object"),
        Known::Broken => ("此账本已断链:账本转为只读,请先恢复", "This ledger is broken: it is read-only until it is restored"),
        Known::WouldBreak => ("写入该条目会使账本断链,未写入任何字节", "Writing this entry would break the ledger; not a byte was written"),
        Known::ContentShape => ("内容哈希须为 32 个字节", "A content hash must be 32 bytes"),
        Known::QueueShape => ("待上链队列文件格式无效", "The pending queue file is malformed"),
        Known::QueueEmpty => ("队列中没有选中的条目", "None of the chosen entries are in the queue"),
        Known::NoRegistry => ("尚未配置登记合约的地址", "The registry contract address is not set up yet"),
        Known::NoChainId => ("尚未配置该节点的链号", "This node's chain id is not set up yet"),
        Known::GasRefused => ("节点无法估算该交易的 gas:交易会回滚", "The node could not estimate this transaction's gas: it would revert"),
        Known::GasNotShown => ("尚未按当前条数估算该批的 Gas 费", "The gas for this many entries has not been estimated yet"),
        Known::SendFailed => ("交易已发出,但链上结果不是成功", "The transaction was sent, but the chain did not record it as a success"),
        Known::NotAudited => ("尚未运行过上链核对审计", "No on-chain audit has run yet"),
        Known::CleanWord => ("清理只接受 yes", "Clean-up accepts only yes"),
        Known::SeatUnhomed => ("此身份的一侧没有账本,更换助记词会改变它的地址", "One side of this identity has no ledger, and new recovery words would change its address"),
        Known::AuditBehind => ("上次自审之后账本又有写入,或有链未读取完整", "The ledger was written after the last self-audit, or a chain was not read in full"),
        Known::SubjectMissing => ("注记指向的条目不在此账本中", "The entry the note points to is not in this ledger"),
        Known::DirEmpty => ("该目录中没有任何文件", "This folder has no files"),
        Known::ScanRefused => ("本次链上扫描未完成(原因见错误详情)", "The chain scan did not finish this time (the reason is in the error details)"),
        Known::FieldMissing => ("该栏为必填,尚未填写", "This field is required and still empty"),
        Known::KitRefused => ("无法导出该记录包(原因见错误详情)", "This record kit cannot be exported (the reason is in the error details)"),
        Known::Conflict => ("同一记录上已有一份独占授权,且有效期相交", "The same record already has an exclusive grant whose validity overlaps"),
        Known::HandedOver => ("此账本已移交给新密钥,本机只读", "This ledger was handed to a new key; this machine is read-only"),
        Known::NoBytes => ("只有上链记录,没有对应的文件内容", "There are on-chain records but no file contents for them"),
        Known::NotARecord => ("放入的不是记录包或记录文件", "What was put in is not a record kit or a record file"),
        Known::WorkerPanicked => ("后台任务意外中止", "A background task stopped unexpectedly"),
        Known::OutcomeLost => ("后台任务已完成,但结果未返回到应用", "A background task finished, but its result never reached the app"),
        Known::NotHisBook => ("这些内容不是所填作者的账本", "These contents are not the ledger of the author given"),
        Known::BookNotWhole => ("该记录内容不是从开端开始的完整账本", "This record content is not the whole ledger from its start"),
        Known::NotThisLedger => ("此处的账本不是该授权签发者的账本,未使用", "The ledger here is not this grant issuer's ledger; it was not used"),
        Known::NotAGrant => ("该内容通过了规则检查,但不是授权", "This passed the rules, but it is not a grant"),
        Known::AlreadyHeld => ("该授权已在保管库中", "This grant is already in the vault"),
        Known::GrantNotHeld => ("该授权不在保管库中,无法记备注", "This grant is not in the vault, so there is nowhere to keep the note"),
        Known::GrantDirEmpty => ("该授权文件夹中没有任何文件", "This grant folder has no files"),
        Known::AlreadyAnchored => ("该条目已上链,无需再加入待上链", "This entry is already on chain; it need not be queued again"),
        Known::PayloadRefused => ("该授权码未被接受(原因见错误详情)", "This grant code was not accepted (the reason is in the error details)"),
        Known::ChainIncomplete => ("上游授权链无法追溯到根,缺少的授权见错误详情", "The upstream grant chain does not reach its root; the missing grant is in the error details"),
        Known::IdentityExists => ("此身份已在本机", "This identity is already on this machine"),
        Known::IdentityHereAs => ("此身份已在本机,名称见错误详情,未改名", "This identity is already on this machine under the name in the error details; it was not renamed"),
        Known::IdentityNameTaken => ("本机另一个身份已使用该名称,未写入任何内容", "Another identity on this machine already uses this name; nothing was written"),
        Known::PlaceOneLine => ("位置填了多行;此页只读取一处", "More than one line was given for the place; this page reads one place"),
        Known::NoIdentity => ("身份登记表中没有此身份", "This identity is not in the identity registry"),
        Known::PhraseWords => ("助记词的词数有误", "The recovery phrase has the wrong number of words"),
        Known::PhraseInvalid => ("助记词中有词不在英文词表中,或校验值不一致", "A recovery word is not in the English word list, or the checksum does not match"),
        Known::PhraseConfirm => ("确认时填写的词与助记词不一致", "The words entered to confirm do not match the recovery phrase"),
        Known::NoWords => ("此身份没有助记词", "This identity has no recovery phrase"),
        Known::DeleteUnbacked => ("此身份既未备份,也未写过移交", "This identity was never backed up and has no handover written"),
        Known::PasswordsDiffer => ("2 次输入的密码不一致", "The 2 passwords entered do not match"),
        Known::PasswordShort => ("密码太短", "The password is too short"),
        Known::PasswordLong => ("密码太长,超出口令格的长度", "The password is too long for the passcode field"),
        Known::IdentitiesShape => ("身份登记表格式无效", "The identity registry is malformed"),
        Known::PublishNoKit => ("此数据目录尚未导出过记录包", "No record kit has been exported from this data folder yet"),
        Known::TermsMismatch => ("条款文件与所填摘要不一致", "The terms file does not match the digest given"),
        Known::GrantFileKit => ("授权文件的记录包核验未通过", "The grant file failed its kit verification"),
        Known::GrantFileBad => ("无法打开授权文件", "The grant file cannot be opened"),
        Known::KitFileBad => ("无法打开单文件记录包", "The single-file record kit cannot be opened"),
        Known::KitFormWord => ("记录包的形式只接受 file 或 folder", "A record kit's form accepts only file or folder"),
        Known::KitOriginalsWord => ("记录包的原件只接受 none", "A record kit's originals accept only none"),
        Known::ExtractKit => ("取出时记录包核验未通过或无法打开", "At extraction the record kit failed verification or could not be opened"),
        Known::ExtractPath => ("记录包中有不符合包内路径规则的路径", "The record kit holds a path that breaks the in-kit path rules"),
        Known::ExtractNothing => ("包中没有与记录一致的原件", "The kit holds no original that matches a record"),
        Known::ExtractClash => ("2 个原件要取出为同一个名称", "2 originals would be extracted under the same name"),
        Known::ExtractName => ("包中的名称无法在本机创建", "A name in the kit cannot be made on this computer"),
        Known::ExtractNotFolder => ("所选的不是文件夹", "What was chosen is not a folder"),
        Known::ExtractExists => ("所选文件夹中已有同名项", "The chosen folder already has an item with that name"),
        Known::ExtractLink => ("所选文件夹中的该名称是链接", "That name in the chosen folder is a link"),
        Known::ExtractChanged => ("取出的原件与记录不一致", "An extracted original does not match its record"),
        Known::ExtractLanding => ("取出时写入磁盘失败,已撤回", "Writing to disk failed during extraction; it was rolled back"),
        Known::AddressedNotRecipient => ("本机没有能打开该加密记录包的身份", "No identity on this machine can open this encrypted record kit"),
        Known::AddressedBroken => ("加密记录包中有一段认证未通过", "A part of the encrypted record kit failed authentication"),
        Known::AddressedHead => ("无法读取加密记录包的头部", "The encrypted record kit's header cannot be read"),
        Known::AddressedElsewhere => ("这是加密记录包", "This is an encrypted record kit"),
        Known::AddressedKeyShape => ("所填公钥不是曲线上的点", "The public key given is not a point on the curve"),
        Known::AddressedBoth => ("接收方地址与公钥都已填写", "Both the recipient address and the public key were given"),
        Known::AddressedFolder => ("加密只适用于单文件记录包", "Encryption works only on single-file record kits"),
        Known::AddressNotAnchored => ("各网络都已读取完毕,没有该地址自己签发的上链记录", "Every network was read, and none holds an on-chain record signed by this address"),
        Known::AddressChainUnread => ("有网络未读取完毕,未找到该地址的公钥", "A network was not read in full, and this address's public key was not found"),
        Known::AddressKeyUnproven => ("有节点返回的交易无法自证,未找到该地址的公钥", "A node returned a transaction that does not prove itself, and this address's public key was not found"),
        Known::RemoteKit => ("取回的记录包核验未通过", "The fetched record kit failed verification"),
        Known::RemoteStatus => ("发布地址上没有该文件", "The file is not at the published address"),
        Known::RemoteRedirect => ("发布地址转向了其他位置", "The published address redirects elsewhere"),
        Known::RemoteTooLarge => ("取回的内容超过上限", "The fetched content passed the limit"),
        Known::RemoteTimeout => ("发布地址未在时限内完成响应", "The published address did not finish responding in time"),
        Known::RemoteUnreachable => ("无法连接发布地址", "The published address could not be reached"),
        Known::RemoteCert => ("发布地址的证书校验未通过", "The published address's certificate failed its check"),
        Known::RemoteNotHttps => ("地址不是 https", "The address is not https"),
        Known::NotAnOriginal => ("该文件不是所选记录的原件", "This file is not the original of a chosen record"),
        Known::TraceFull => ("跟踪文件已达上限,此后停止写入", "The trace file reached its limit; nothing more is written to it"),
        Known::LocalSeal => ("本机数据中有一个文件无法打开", "A local data file cannot be opened"),
        Known::RecoveryNotPrimary => ("这是次要身份的助记词或密钥文件", "These are the recovery words or key file of a secondary identity"),
        Known::PrimaryDelete => ("主身份不能直接删除", "The primary identity cannot be deleted directly"),
        Known::PrimaryNoKeyFile => ("此身份尚未导出过密钥文件", "This identity has not exported its key file yet"),
        Known::PrimaryAlready => ("它已是主身份", "It is already the primary identity"),
        Known::BackupPassword => ("备份密码错误", "Wrong backup password"),
        Known::BackupNotOurs => ("不是 Zikaron 备份", "Not a Zikaron backup"),
        Known::BackupTooNew => ("备份来自更新的版本", "The backup comes from a newer version"),
        Known::BackupShape => ("备份内容格式无效", "The backup contents are malformed"),
        Known::Rekeying => ("正在重新加密或替换此数据,暂不接受其他操作", "This data is being resealed or replaced; other actions wait"),
        Known::BackupNoIdentity => ("备份中没有此身份", "The backup does not hold this identity"),
        Known::HomeUnreachable => ("有一个数据目录当前不在原位置(外置磁盘未连接?)", "A data folder is not where it was (an external disk not attached?)"),
        Known::BusyForRekey => ("还有后台任务在运行,更换主钥、恢复与取回并替换需等它完成", "A background task is still running; changing the master key, restoring, and fetching and replacing wait for it"),
        Known::DialogUnavailable => ("本机无法打开系统的文件选择框", "The system file dialog cannot open on this machine"),
        Known::LocalSetAside => ("旧的本机数据加密所用的密钥已无法找回,无法打开,已原样移到一旁", "The old local data was sealed under a key that is gone; it could not be opened and was moved aside as it was"),
        Known::EntriesUnreadable => ("已读取该位置,但其中有文件无法读取为条目,未找到所需账本", "This place was read, but some files there cannot be read as entries, and the ledger wanted was not found"),
        Known::NetworkListed => ("该网络已在只读网络中", "This network is already among the read-only networks"),
        Known::InsideHome => ("新位置在当前数据目录内部", "The new place is inside the current data folder"),
        Known::DoorShut => ("桌面一侧无法打开命令行入口", "The desktop could not open the command line's entrance"),
        Known::DoorUnread => ("无法读取入口收到的请求,未执行", "A request at the entrance could not be read; nothing was done"),
        Known::InFlight => ("同类后台任务正在运行,本次未开始", "A background task of the same kind is running; this one was not started"),
        Known::CliPathTaken => ("命令行的安装位置已被其他安装占用,未覆盖", "Another install already occupies the command line's place; it was not overwritten"),
        Known::CliPathCancelled => ("系统的管理员对话框已取消,命令行的安装位置未改动", "The system's administrator dialog was cancelled; the command line's place was not changed"),
        Known::CliPathNotAllowed => ("系统不允许修改命令行的安装位置", "The system does not allow changing the command line's place"),
        Known::CliPathUnsupported => ("以这种方式打开的应用无法接入终端的命令路径", "An app opened this way cannot join the terminal's command path"),
        Known::BatchVoided => ("该批交易已作废:无一上链,没有节点还持有,nonce 已被其他交易使用;条目已退回队列", "This batch lapsed: none was included, no node still holds it, and its nonce went to another transaction; the entries are back in the queue"),
        Known::CredentialExpired => ("命令行凭据已过期,已删除", "The command line credential expired and was removed"),
        Known::CredentialMissing => ("本机没有命令行凭据", "This machine has no command line credential"),
        Known::CredentialShape => ("无法读取或打开命令行凭据", "The command line credential cannot be read or opened"),
        Known::HomeHeld => ("桌面正持有此数据的写入锁", "The desktop holds this data's writer lock"),
        Known::MachineHeld => ("其他程序正持有本机数据目录中的一个锁", "Another program holds a lock in this machine's data folder"),
        Known::CliAloneOn => ("纯命令行写入已开启,无法切换为经桌面写入", "Command-line-only writing is on, so writing through the desktop cannot be switched on"),
        Known::CliAloneDropped => ("主钥已更换,命令行凭据失效,纯命令行写入已关闭", "The master key changed, so the command line credential lapsed and command-line-only writing is off"),
        Known::HomeOtherMachine => ("此数据由另一台设备写入", "Another device writes this data"),
        Known::CliWriting => ("命令行正在写入此账本,此步未执行", "The command line is writing this ledger; this step was not done"),
        Known::ReadsUnkept => ("本机未能保存本次读链确定的部分,下次仍从头读取", "This machine could not keep what this chain read settled; the next read starts over"),
        Known::HandedOff => ("此账本已移交到其他位置,收回之前不能在此写入", "This ledger was handed off elsewhere; it cannot be written here until it is taken back"),
        Known::OnChain => ("该批中有条目已在链上:未签名也未发送任何交易", "Some entries in this batch are already on chain: no transaction was signed or sent"),
        Known::TooEarly => ("链头时间未晚于上一批的区块时间:未签名也未发送任何交易", "The chain head is not later than the last batch's block time: no transaction was signed or sent"),
        Known::UpgradeHanded => ("现行钥曾交出此账本:不能用它升级", "The key in office once handed this ledger off: it cannot upgrade it"),
        Known::NotMoved => ("此账本尚未升级到 zikaron/2,升级之前不能写入", "This ledger is not yet upgraded to zikaron/2; it cannot be written until it is"),
        Known::NotATarget => ("收编的旧法条目只读,不能作为目标", "Adopted old-law entries are read-only and cannot be targets"),
        Known::ChainInBasis => ("已在使用此链", "This chain is already in use"),
        Known::OfficeNotInWords => ("此账本的现行钥不在这组助记词中,未写入任何内容", "This ledger's key in office is not among these recovery words; nothing was written"),
        Known::RotateOwed => ("现行钥还有条目尚未上链,不能换钥", "The key in office still has entries off chain, so the key cannot be changed"),
        Known::RotateBookless => ("有链无法读取换钥簿(没有簿记录或代码不是指定版本),不能换钥", "A chain's succession book cannot be read (no book row, or the wrong code), so the key cannot be changed"),
        Known::BookCode => ("换钥簿地址上的代码不是指定版本:未读取也未写入", "The code at the succession book's address is not the pinned build: it was neither read nor written"),
        Known::NotIncluded => ("该交易已发出,在等待时限内尚未上链", "The transaction was sent and is not in a block within the wait"),
        Known::NoNoticeVenue => ("该链没有撤销合约:不能签发带撤销成员的授权,也不能发出告示", "This chain has no revocation contract: grants with a revocation member cannot be issued and notices cannot be sent"),
        Known::NoticeContract => ("撤销合约地址上的代码不是指定版本:未签名也未发送", "The code at the revocation contract's address is not the pinned build: nothing was signed or sent"),
        Known::RootNotInBook => ("此身份的根钥不在换钥簿中:入簿之前不能签发带撤销成员的授权", "This identity's root key is not in the succession book: grants with a revocation member cannot be issued until it is entered"),
        Known::NotAcceded => ("换钥尚未完成接任:接任之前不能签发或撤销", "The key change is not taken up yet: nothing can be issued or revoked until it is"),
        Known::OfficeElsewhere => ("换钥簿上的现行钥与账本的现行钥不一致:不能签发或撤销", "The key in office in the succession book differs from the ledger's: nothing can be issued or revoked"),
        Known::OfficeIsContract => ("现行钥是合约地址:无法发出告示,也不能签发或撤销", "The key in office is a contract address: it cannot send notices, issue, or revoke"),
        Known::RootKeyAbsent => ("根钥不在本机:不能入簿", "The root key is not on this machine: the book cannot be entered"),
        Known::FaceUnread => ("面表读取失败:未写入面条目", "The face table could not be read: no face entry was written"),
        Known::FaceNoHome => ("没有世系链:不能写入关联、解除与显示名", "There is no home chain: bindings, releases and display names cannot be written"),
        Known::FaceRotating => ("面表的现行钥不是此身份的现行钥:未写入面条目", "The face table's key in office is not this identity's: no face entry was written"),
        Known::FaceUnwritable => ("无法写成面条目:未写入任何内容", "It cannot be written as a face entry: nothing was written"),
        Known::ConsentRefused => ("该同意不能使用:未写入", "This consent cannot be used: nothing was written"),
        Known::FaceRow => ("面表中该行的状态不允许此步", "That row's state in the face table does not allow this step"),
        Known::FaceHomeChain => ("该链不能设为世系链:未写入", "This chain cannot be the home chain: nothing was written"),
        Known::RegistryCode => ("登记合约的代码不是指定版本:不带原文发送", "The registry contract's code is not the pinned build: it is sent without the original text"),
        Known::RotateUnseated => ("有面条目尚未生效或面表未读取:不能换钥", "A face entry is not in effect or the face table is unread: the key cannot be changed"),
        Known::RotateUnentered => ("有链的换钥簿没有把现行钥记在根名下:不能换钥", "A chain's succession book does not hold the key in office under the root: the key cannot be changed"),
        Known::BookClosed => ("无法加入该链的换钥簿", "This chain's succession book cannot be entered"),
        Known::CredentialPassMissing => ("命令行没有提供程序钥", "The command line gave no program key"),
        Known::CredentialPassUnknown => ("所提供的程序钥无法打开凭据", "The program key given does not open the credential"),
        Known::CredentialNote => ("程序钥的备注不符合要求:须为一行,1 至 40 个字", "The program key's note does not fit: it must be one line of 1 to 40 characters"),
        Known::CredentialFull => ("程序钥已达上限", "The program keys are at their limit"),
        Known::CredentialRowGone => ("没有该程序钥(已删除)", "No such program key (it was deleted)"),
        Known::CredentialReclaimed => ("命令行凭据格式无效(或来自旧版本),已删除,纯命令行写入已关闭", "The command line credential was malformed (or from an old version); it was removed and command-line-only writing is off"),
        Known::FaceSealed => ("已换根:此根不再写入面条目", "Moved to a new root: this root writes no more face entries"),
        Known::IdentityAmbiguous => ("该名称或地址匹配到多个身份", "This name or address matches more than one identity"),
        Known::WordsUnwritten => ("身份已创建,但助记词未写入该文件", "The identity was made, but its recovery phrase was not written to that file"),
        Known::NetworkOtherChain => ("此数据目录已开账,只能选择它正在使用的链", "This data folder has a ledger; only the chain it is on can be chosen"),
        Known::ChainNotAdded => ("此数据目录没有添加该链", "This data folder has not added this chain"),
        Known::NotInList => ("所指的项不在列表中", "The item named is not in the list"),
        Known::TestModeFixed => ("测试模式的数据目录不能更换写入链、移除测试网,也不能添加应用自带的网络", "A test-mode data folder cannot move its writing chain, remove a testnet or add a network the app comes with"),
        Known::TestModeWatching => ("此数据目录还有自己添加来查看的链,请先移除,再进入测试模式", "This data folder still watches chains of its own; remove them before entering test mode"),
        Known::ChainKept => ("写入链与之前的写入链不能移除", "The write chain and earlier write chains cannot be removed"),
        Known::ContractCheck => ("必要合约未通过检测,该链未添加", "A required contract did not pass the check; the chain was not added"),
        Known::CliQueueOnly => ("命令行上链设为仅加入队列:命令行不签同意书", "Putting on chain from the command line is set to queue only: the command line does not sign consents"),
        Known::ForCell => ("「为谁留证」中有一栏带空格或不可打印的字符", "A \"For\" cell holds a space or a non-printable character"),
        Known::NothingInRange => ("所给时间段内没有上链的条目", "No entry went on chain in the dates given"),
        Known::NoCopy => ("本机书架上没有该地址的账本副本", "This machine's shelf holds no copy of that address's ledger"),
        Known::FetchConflict => ("取回的账本与此数据目录现有内容冲突:未写入任何条目", "The fetched ledger conflicts with this data folder's contents: no entry was written"),
        Known::HomeNotOpen => ("桌面当前打开的不是所给的数据目录", "The desktop does not have the given data folder open"),
        Known::AlreadyQueued => ("该条目已在待上链队列中", "This entry is already in the pending queue"),
        Known::NothingOut => ("没有已发出且在等待回执的批次", "No batch is out awaiting its receipt"),
        Known::TxNotOut => ("所给交易不是当前在等待回执的交易", "The transaction given is not the one now awaiting its receipt"),
        Known::CapBelow => ("加价后的费率高于所给上限:未重发", "The raised fee rate passes the cap given: nothing was resent"),
        Known::PriceNotAbove => ("当前价格没有高过该交易的上限:无需加价", "The current price is not above this transaction's cap: no raise is needed"),
        Known::PriceUnread => ("无法读取当前价格:未重发", "The current price could not be read: nothing was resent"),
        Known::ResendsSpent => ("该批已加价重发 3 次:不再加价", "This batch has been resent 3 times at a higher price: it is not raised again"),
        Known::NothingToFetch => ("此数据目录没有待取回的账本", "This data folder has no ledger waiting to be fetched"),
        Known::BridgeNoLane => ("该链没有跨链存入的路线", "No bridge deposit route leaves this chain"),
        Known::BridgeNotHome => ("目标链不在此数据目录中", "The target chain is not in this data folder"),
        Known::BridgeNoBridge => ("无法在该链上读取跨链合约", "The bridge contract cannot be read on this chain"),
        Known::BridgeInFlight => ("该路线已有一笔存入尚未到账", "A deposit on this route has not arrived yet"),
        Known::BridgeUnread => ("无法读取跨链存入的记录或链上状态", "The bridge deposit records or the chain state cannot be read"),
        Known::BridgeUnsaved => ("跨链存入的记录无法写入,存入未发出", "The bridge deposit record could not be written; the deposit was not sent"),
        Known::BridgeShort => ("余额不足以支付存入金额与费用上限", "The balance cannot cover the deposit amount and the fee cap"),
        Known::BridgeAllUnsettled => ("无法计算全部余额可存入的金额", "The amount the whole balance can deposit could not be worked out"),
        Known::BridgeZero => ("存入金额为零", "The deposit amount is zero"),
        Known::BridgeAmount => ("金额格式不正确", "The amount is not in a valid format"),
        Known::BridgeFindPending => ("该交易尚未上链", "The transaction is not on chain yet"),
        Known::BridgeFindOther => ("该交易不是由本身份的当前签名地址发出的", "The transaction was not sent from this identity's current signing address"),
        Known::BridgeFindKind => ("该交易不是跨链存入,或已回滚", "The transaction is not a bridge deposit, or it reverted"),
        Known::BridgeReverted => ("存入交易上链后回滚,金额未划出", "The deposit reverted on chain; no amount left the account"),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fault {
    class: Class,
    said: String,
    tail: String,
    say: Option<crate::lang::Key>,
    then: Option<crate::lang::Key>,
    landing: Option<zikaron_glue::pack::Trouble>,
    place: Option<String>,
    status: Option<u16>,
    script: Option<zikaron_net::PacTrouble>,
    on_chain: Option<(Vec<String>, String, u64)>,
    held_by_all: Vec<String>,
    gone: Vec<String>,
    out: Option<String>,
    tails: Option<Box<crate::lang::Words>>,
    each: Vec<crate::lang::Words>,
    nodes: Vec<zikaron_send::Why>,
    ruled: Option<Box<Ruled>>,
    owned: Option<Box<Owned>>,
    machine: Option<String>,
    no_answer: bool,
    words: Option<Box<crate::lang::Words>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Owned {
    Reason(zikaron_glue::door::Own),
    NotIncluded { entry: String, ledger: String },
}

pub fn rule_words(rule: zikaron_glue::door::Rule, token: &str) -> Option<(crate::lang::Key, crate::lang::Key)> {
    use crate::lang::Key as L;
    use zikaron_glue::door::Rule;
    use zikaron_glue::retraction::{self as r, revocation as v};
    match rule {
        Rule::Revocation if token == v::Invalid::NotInLedger.token() => Some((L::RevokeNotInLedger, L::RevokeNext)),
        Rule::Revocation if token == v::Invalid::NotAGrant.token() => Some((L::RevokeNotAGrant, L::RevokeNext)),
        Rule::Retraction if token == r::Invalid::NotInLedger.token() => Some((L::RetractNotInLedger, L::RetractNext)),
        Rule::WouldBreak if token == zikaron_glue::book::Sender::Outside.as_str() => Some((L::WriteKeyNotCounted, L::WriteKeyNext)),
        _ => None,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ruled {
    pub rule: zikaron_glue::door::Rule,
    pub token: Option<&'static str>,
    pub entry_id: Option<String>,
    pub names: Option<Vec<String>>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class {
    Known,
    Unknown,
}

impl Class {
    pub fn as_str(self) -> &'static str {
        match self {
            Class::Known => "known",
            Class::Unknown => "unknown",
        }
    }
}

impl Fault {
    pub fn known(k: Known, tail: impl Into<crate::lang::Words>) -> Fault {
        let w: crate::lang::Words = tail.into();
        let tail = w.spoken().to_string();
        let tails = (w.zh != w.en).then(|| Box::new(w));
        Fault {
            class: Class::Known,
            said: format!("{}:{}", k.as_str(), spoken(translate(k))),
            tail,
            tails,
            each: Vec::new(),
            nodes: Vec::new(),
            ruled: None,
            owned: None,
            say: None,
            then: None,
            landing: None,
            place: None,
            status: None,
            script: None,
            on_chain: None,
            held_by_all: Vec::new(),
            gone: Vec::new(),
            out: None,
            machine: None,
            no_answer: false,
            words: None,
        }
    }

    pub fn landing(code: &str, subject: impl AsRef<str>) -> Fault {
        use crate::lang::Key as L;
        let (say, then) = match code {
            "E_IO" => (Some(L::LandIoSay), Some(L::LandIoNext)),
            "E_OCCUPIED" => (Some(L::LandOccupiedSay), Some(L::LandOccupiedNext)),
            "E_BAD_PATH" => (Some(L::LandBadPathSay), Some(L::LandBadPathNext)),
            "E_DUPLICATE_PATH" => (Some(L::LandDuplicateSay), Some(L::LandDuplicateNext)),
            "E_KIT" => (Some(L::LandVerifySay), Some(L::LandVerifyNext)),
            _ => (None, None),
        };
        Fault { say, then, ..Fault::known(Known::Landing, format!("{code}: {}", subject.as_ref())) }
    }

    pub fn of_landing(t: impl Into<zikaron_glue::pack::Trouble>) -> Fault {
        let t = t.into();
        Fault { landing: Some(t.clone()), ..Fault::landing(t.code(), t.subject()) }
    }

    pub fn at_place(mut self, place: impl Into<String>) -> Fault {
        if self.place.is_none() {
            self.place = Some(place.into());
        }
        self
    }

    pub fn without_script(mut self, x: zikaron_net::PacTrouble) -> Fault {
        self.script = Some(x);
        self
    }

    pub fn retold(mut self, tail: impl Into<crate::lang::Words>) -> Fault {
        let w: crate::lang::Words = tail.into();
        self.tail = w.spoken().to_string();
        self.tails = (w.zh != w.en).then(|| Box::new(w));
        self
    }

    pub fn with_status(mut self, status: u16) -> Fault {
        self.status = Some(status);
        self
    }

    pub fn status(&self) -> Option<u16> {
        self.status
    }

    pub fn on_chain(&self) -> Option<&(Vec<String>, String, u64)> {
        self.on_chain.as_ref()
    }

    pub fn held_by_all(&self) -> &[String] {
        &self.held_by_all
    }

    pub fn once_gone(self, gone: Vec<String>) -> Fault {
        Fault { gone, ..self }
    }

    pub fn gone(&self) -> &[String] {
        &self.gone
    }

    pub fn out(&self) -> Option<&str> {
        self.out.as_deref()
    }

    pub fn sent_out(self, tx: String) -> Fault {
        Fault { out: Some(tx), ..self }
    }

    pub fn place(&self) -> Option<&str> {
        self.place.as_deref()
    }

    pub fn landing_trouble(&self) -> Option<&zikaron_glue::pack::Trouble> {
        self.landing.as_ref()
    }

    pub fn entry_refused(t: zikaron::tokens::Token) -> Fault {
        Fault { say: Some(entry_token_say(t)), ..Fault::known(Known::EntryRefused, format!("{t:?}")) }
    }

    pub fn mirror_entry(name: &str, t: zikaron::tokens::Token) -> Fault {
        Fault { say: Some(entry_token_say(t)), ..Fault::known(Known::MirrorEntry, crate::lang::both_of(|| crate::lang::filln(crate::lang::Key::Tail193, &[name, &format!("{t:?}")]))) }
    }

    pub fn scan_refused(tail: impl Into<crate::lang::Words>, rs: &[zikaron_anchor::scan::Refusal]) -> Fault {
        let over = rs.iter().find(|r| r.over_asks().is_some());
        Fault { say: over.or(rs.first()).map(scan_refusal_say), then: over.map(|_| crate::lang::Key::FaultNextOverAsks), ..Fault::known(Known::ScanRefused, tail) }
    }

    pub fn scan_tail(r: &zikaron_anchor::scan::Refusal) -> String {
        format!("{}:{}", r.code(), r.detail())
    }

    pub fn unknown(tail: impl Into<String>) -> Fault {
        let tail = tail.into();
        Fault { class: Class::Unknown, said: tail.clone(), tail, say: None, then: None, landing: None, place: None, status: None, script: None, on_chain: None, held_by_all: Vec::new(), gone: Vec::new(), out: None, tails: None, each: Vec::new(), nodes: Vec::new(), ruled: None, owned: None, machine: None, no_answer: false, words: None }
    }

    pub fn class(&self) -> Class {
        self.class
    }

    pub fn said(&self) -> &str {
        &self.said
    }

    pub fn no_answer(self) -> Fault {
        Fault { no_answer: true, ..self }
    }

    pub fn unanswered(&self) -> bool {
        self.no_answer || self.which().is_some_and(Known::unanswered)
    }

    pub fn worded(self, say: Option<crate::lang::Key>, then: Option<crate::lang::Key>) -> Fault {
        Fault { say: say.or(self.say), then: then.or(self.then), ..self }
    }

    pub fn said_as(self, words: Option<crate::lang::Words>) -> Fault {
        Fault { words: words.map(Box::new).or(self.words), ..self }
    }

    pub fn then_key(&self) -> Option<crate::lang::Key> {
        self.then
    }

    pub fn what_key(&self) -> Option<crate::lang::Key> {
        match (self.which(), self.say) {
            (Some(_), Some(said)) => Some(said),
            (Some(k), None) => Some(k.what()),
            (None, _) => None,
        }
    }

    pub fn human(&self) -> &str {
        if let (Some(_), Some(w)) = (self.which(), self.words.as_deref()) {
            return w.spoken();
        }
        match (self.which(), self.say) {
            (Some(_), Some(said)) => crate::lang::t(said),
            (Some(k), None) => crate::lang::t(k.what()),
            (None, _) => &self.said,
        }
    }

    pub fn next(&self) -> String {
        use crate::lang::{fill1, t, Key};
        if let Some(x) = self.script {
            return match x {
                zikaron_net::PacTrouble::RemoteHttp => t(Key::PacNextRemoteHttp).to_string(),
                zikaron_net::PacTrouble::Unfetched => t(Key::PacNextUnfetched).to_string(),
                other => fill1(Key::PacNextFailed, other.code()),
            };
        }
        match self.which() {
            Some(_) if self.then.is_some() => self.then.map(|then| fill1(then, &self.tail)).unwrap_or_default(),
            Some(k) => k.next().map(t).unwrap_or("").to_string(),
            None => t(Key::FaultNextUnknown).to_string(),
        }
    }

    pub fn raw(&self) -> String {
        match self.which() {
            Some(k) if self.tail.is_empty() => k.as_str().to_string(),
            Some(k) => format!("{} · {}", k.as_str(), self.tail),
            None => self.tail.clone(),
        }
    }

    pub fn line(&self) -> String {
        [self.human().to_string(), self.shown()].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" \u{b7} ")
    }

    pub fn shown(&self) -> String {
        if !self.nodes.is_empty() {
            return crate::chainx::plain_of(&self.nodes).join("\n");
        }
        self.tail.split(" · ").map(str::trim).filter(|p| !p.is_empty() && !code_like(p) && !p.contains("{\"")).collect::<Vec<_>>().join(" · ")
    }

    pub fn which(&self) -> Option<Known> {
        if self.class != Class::Known {
            return None;
        }
        Known::of_str(self.said.split_once(':').map(|(c, _)| c).unwrap_or(&self.said))
    }

    pub fn evidence(&self) -> String {
        format!("{} · {}", self.said, self.tail)
    }

    pub fn tail(&self) -> &str {
        &self.tail
    }

    pub fn nodes(&self) -> &[zikaron_send::Why] {
        &self.nodes
    }

    pub fn each(&self) -> Vec<&str> {
        self.each.iter().map(|w| w.spoken()).collect()
    }

    pub fn ruled(self, rule: zikaron_glue::door::Rule, token: Option<&'static str>, entry_id: Option<String>, names: Option<Vec<String>>) -> Fault {
        let words = token.and_then(|t| rule_words(rule, t));
        Fault { say: self.say.or(words.map(|w| w.0)), then: self.then.or(words.map(|w| w.1)), ruled: Some(Box::new(Ruled { rule, token, entry_id, names })), ..self }
    }

    pub fn rule(&self) -> Option<&Ruled> {
        self.ruled.as_deref()
    }

    pub fn owned(self, o: Owned) -> Fault {
        Fault { owned: Some(Box::new(o)), ..self }
    }

    pub fn owned_by(&self) -> Option<&Owned> {
        self.owned.as_deref()
    }

    pub fn in_machine_words(self, m: String) -> Fault {
        Fault { machine: Some(m), ..self }
    }

    pub fn machine(&self) -> Option<&str> {
        self.machine.as_deref()
    }

    pub fn gate_owned(self) -> Fault {
        use zikaron_glue::door::Own;
        match self.which() {
            Some(Known::LedgerNotFetched | Known::NewerElsewhere | Known::Broken) => self.owned(Owned::Reason(Own::ReadOnly)),
            Some(Known::HandedOff) => self.owned(Owned::Reason(Own::HandedOff)),
            Some(Known::NoChainId | Known::NoRegistry | Known::Disagree) => self.owned(Owned::Reason(Own::ChainUnread)),
            Some(k) if Known::NETWORK.contains(&k) => self.owned(Owned::Reason(Own::ChainUnread)),
            _ => self,
        }
    }

    pub fn tail_in(&self, l: crate::lang::Lang) -> &str {
        match &self.tails {
            Some(w) => w.of(l),
            None => &self.tail,
        }
    }

    pub fn passthrough(&self) -> bool {
        self.class == Class::Unknown && self.said == self.tail
    }
}

pub fn entry_token_say(t: zikaron::tokens::Token) -> crate::lang::Key {
    use crate::lang::Key as L;
    use zikaron::tokens::Token as T;
    match t {
        T::Utf8 => L::TokEntryUtf8,
        T::Json => L::TokEntryJson,
        T::Number => L::TokEntryNumber,
        T::Depth => L::TokEntryDepth,
        T::DupKey => L::TokEntryDupKey,
        T::KeyCharset => L::TokEntryKeyCharset,
        T::ValueCharset => L::TokEntryValueCharset,
        T::NotCanonical => L::TokEntryNotCanonical,
        T::Envelope => L::TokEntryEnvelope,
        T::EnvelopeMissing => L::TokEntryEnvelopeMissing,
        T::EnvelopeClosed => L::TokEntryEnvelopeClosed,
        T::Spec => L::TokEntrySpec,
        T::EntryType => L::TokEntryEntryType,
        T::Author => L::TokEntryAuthor,
        T::Seq => L::TokEntrySeq,
        T::Prev => L::TokEntryPrev,
        T::PrevSeq => L::TokEntryPrevSeq,
        T::Body => L::TokEntryBody,
        T::SigForm => L::TokEntrySigForm,
        T::GenesisPlace => L::TokEntryGenesisPlace,
        T::BodyField => L::TokEntryBodyField,
        T::SigV => L::TokEntrySigV,
        T::SigRange => L::TokEntrySigRange,
        T::SigHighS => L::TokEntrySigHighS,
        T::SigRecover => L::TokEntrySigRecover,
        T::SigSigner => L::TokEntrySigSigner,
    }
}

pub fn scan_refusal_say(r: &zikaron_anchor::scan::Refusal) -> crate::lang::Key {
    use crate::lang::Key as L;
    use zikaron_anchor::rpc::Broke;
    use zikaron_anchor::scan::{Asked, Refusal as R};
    match r {
        R::ChainIdMismatch { .. } => L::TokScanChainId,
        R::NoEndpoint(_) => L::TokScanNoEndpoint,
        R::Unanswered { asked: Asked::Broke { broke: Broke::NoKey { .. }, .. }, .. } => L::TokScanNoKey,
        R::Unanswered { asked: Asked::Broke { broke: Broke::Unserved { .. }, .. }, .. } => L::TokScanUnserved,
        R::Unanswered { asked: Asked::Declined { width: Some(_), .. }, .. } => L::TokScanTooWide,
        R::Unanswered { asked: Asked::OverAsks { .. }, .. } => L::TokScanOverAsks,
        R::Unanswered { .. } => L::TokScanUnanswered,
        R::TxNotItself(_) => L::TokScanTxNotItself,
        R::Malformed(_) => L::TokScanMalformed,
    }
}

pub fn whole_within_ceiling(typed: &str, not_a_number: crate::lang::Key) -> Result<u64, Fault> {
    let t = typed.trim();
    let digits = t.strip_prefix('+').unwrap_or(t);
    let past = || Fault::known(Known::SettingsShape, crate::lang::both_of(|| crate::lang::filln(crate::lang::Key::TailPastIntCeiling, &[t])));
    match t.parse::<u64>() {
        Ok(n) if n <= zikaron::json::MAX_INT => Ok(n),
        Ok(_) => Err(past()),
        Err(_) if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) => Err(past()),
        Err(_) => Err(Fault::known(Known::SettingsShape, crate::lang::both_of(|| crate::lang::filln(not_a_number, &[&format!("{t:?}")])))),
    }
}

pub fn classify(e: &std::io::Error, subject: &str) -> Fault {
    Fault::from(<zikaron_seal::Trouble as zikaron_seal::OfDisk>::io(e, subject))
}

pub fn known_of_sealed(c: zikaron_seal::Code) -> Option<Known> {
    use zikaron_seal::Code as C;
    Some(match c {
        C::FileMissing => Known::FileMissing,
        C::Denied => Known::Denied,
        C::NotAFolder => Known::NotAFolder,
        C::Unknown => return None,
        C::Locked => Known::Locked,
        C::LockedOut => Known::LockedOut,
        C::KeyboxMissing => Known::KeyboxMissing,
        C::KeyboxShape => Known::KeyboxShape,
        C::KeyboxSlot => Known::KeyboxSlot,
        C::KeyboxLocked => Known::KeyboxLocked,
        C::KeyboxNotEmpty => Known::KeyboxNotEmpty,
        C::KdfBelowFloor => Known::KdfBelowFloor,
        C::KeystoreParams => Known::KeystoreParams,
        C::KeyMalformed => Known::KeyMalformed,
        C::PinSet => Known::PinSet,
        C::PinShape => Known::PinShape,
        C::PinWrong => Known::PinWrong,
        C::RecoveryNoMatch => Known::RecoveryNoMatch,
        C::RecoveryNotPrimary => Known::RecoveryNotPrimary,
        C::LocalSeal => Known::LocalSeal,
        C::Ledger => Known::Ledger,
        C::ContentShape => Known::ContentShape,
        C::SettingsShape => Known::SettingsShape,
        C::QueueShape => Known::QueueShape,
        C::MachineShape => Known::MachineShape,
        C::IdentitiesShape => Known::IdentitiesShape,
        C::CredentialExpired => Known::CredentialExpired,
        C::CredentialMissing => Known::CredentialMissing,
        C::CredentialShape => Known::CredentialShape,
        C::HomeHeld => Known::HomeHeld,
        C::HomeOtherMachine => Known::HomeOtherMachine,
        C::HandedOff => Known::HandedOff,
        C::CredentialPassMissing => Known::CredentialPassMissing,
        C::CredentialPassUnknown => Known::CredentialPassUnknown,
        C::CredentialNote => Known::CredentialNote,
        C::CredentialFull => Known::CredentialFull,
        C::CredentialRowGone => Known::CredentialRowGone,
    })
}

fn code_like(p: &str) -> bool {
    p.len() >= 2 && p.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_') && p.chars().any(|c| c.is_ascii_uppercase())
}

impl From<zikaron_seal::Trouble> for Fault {
    fn from(t: zikaron_seal::Trouble) -> Fault {
        match known_of_sealed(t.code) {
            Some(k) => Fault::known(k, t.tail),
            None => Fault::unknown(t.tail),
        }
    }
}

pub fn refusal_words(code: &str) -> String {
    Known::of_str(code).map(|k| crate::lang::t(k.what()).to_string()).unwrap_or_else(|| code.to_string())
}

pub fn known_of_sent(c: zikaron_send::Code) -> Known {
    use zikaron_send::Code as C;
    match c {
        C::NoEndpoint => Known::NoEndpoint,
        C::SettingsShape => Known::SettingsShape,
        C::Unreachable => Known::Unreachable,
        C::Disagree => Known::Disagree,
        C::ChainShape => Known::ChainShape,
        C::WrongChain => Known::WrongChain,
        C::InsufficientFunds => Known::InsufficientFunds,
        C::NonceUsed => Known::NonceUsed,
        C::NonceGap => Known::NonceGap,
        C::AlreadyPending => Known::AlreadyPending,
        C::Underpriced => Known::Underpriced,
        C::GasTooLow => Known::GasTooLow,
        C::ContractRefused => Known::ContractRefused,
        C::RateLimited => Known::RateLimited,
        C::MethodMissing => Known::MethodMissing,
        C::NodeAuth => Known::NodeAuth,
        C::ServiceUnserved => Known::ServiceUnserved,
        C::ServiceKeyMissing => Known::ServiceKeyMissing,
        C::NodeRefused => Known::NodeRefused,
        C::NodeTls => Known::NodeTls,
        C::NodeTimeout => Known::NodeTimeout,
        C::AnswerTooLong => Known::AnswerTooLong,
        C::AnswerNotJson => Known::AnswerNotJson,
        C::ProxyUnreachable => Known::ProxyUnreachable,
        C::ProxyCredentialsMissing => Known::ProxyCredentialsMissing,
        C::ProxyCredentialsRefused => Known::ProxyCredentialsRefused,
        C::GasRefused => Known::GasRefused,
        C::KeyMalformed => Known::KeyMalformed,
        C::AddressMismatch => Known::AddressMismatch,
        C::ContentShape => Known::ContentShape,
        C::QueueEmpty => Known::QueueEmpty,
        C::AuditInput => Known::AuditInput,
        C::ScanRefused => Known::ScanRefused,
        C::NoChainId => Known::NoChainId,
        C::NoRegistry => Known::NoRegistry,
        C::OnChain => Known::OnChain,
        C::TooEarly => Known::TooEarly,
        C::Broken => Known::Broken,
        C::HandedOff => Known::HandedOff,
        C::NotFetched => Known::LedgerNotFetched,
        C::NewerElsewhere => Known::NewerElsewhere,
        C::NotIncluded => Known::NotIncluded,
        C::NoNoticeVenue => Known::NoNoticeVenue,
        C::NoticeContract => Known::NoticeContract,
        C::RootNotInBook => Known::RootNotInBook,
        C::NotAcceded => Known::NotAcceded,
        C::OfficeElsewhere => Known::OfficeElsewhere,
        C::OfficeIsContract => Known::OfficeIsContract,
        C::BookCode => Known::BookCode,
        C::RegistryCode => Known::RegistryCode,
    }
}

impl From<zikaron_send::Trouble> for Fault {
    fn from(t: zikaron_send::Trouble) -> Fault {
        let f = match (&t.code, &t.why) {
            (zikaron_send::Code::ScanRefused, zikaron_send::Why::Scan { refused, .. }) => Fault::scan_refused(crate::lang::both_of(|| crate::chainx::said_of(&t.why)), refused),
            (zikaron_send::Code::OnChain, zikaron_send::Why::OnChain { names, agreed, tx, block }) => {
                Fault { on_chain: Some((names.clone(), tx.clone(), *block)), held_by_all: agreed.clone(), ..Fault::known(Known::OnChain, crate::lang::both_of(|| crate::chainx::said_of(&t.why))) }
            }
            (zikaron_send::Code::NonceGap, zikaron_send::Why::NonceGap { next, nonce }) => {
                let said = crate::lang::both_of(|| crate::lang::fill2(crate::lang::Key::NonceGapSaid, &next.to_string(), &nonce.to_string()));
                Fault::known(Known::NonceGap, crate::lang::both_of(|| crate::chainx::said_of(&t.why))).said_as(Some(said))
            }
            (zikaron_send::Code::Underpriced, zikaron_send::Why::InTheWay { .. }) => {
                Fault::known(Known::Underpriced, crate::lang::both_of(|| crate::chainx::said_of(&t.why))).worded(Some(crate::lang::Key::FaultWhatInTheWay), Some(crate::lang::Key::FaultNextInTheWay))
            }
            _ => Fault::known(known_of_sent(t.code), crate::lang::both_of(|| crate::chainx::said_of(&t.why))),
        };
        let f = Fault { each: nodes_said(&t.why).iter().map(|w| crate::lang::both_of(|| crate::chainx::said_of(w))).collect(), nodes: nodes_said(&t.why).to_vec(), machine: Some(zikaron_send::said(&t.why)), ..f };
        let f = if f.which() == Some(Known::Unreachable) && reached_and_refused(nodes_said(&t.why)) { f.worded(Some(crate::lang::Key::FaultWhatUnanswered), Some(crate::lang::Key::FaultNextUnanswered)) } else { f };
        match t.script {
            Some(x) => f.without_script(x),
            None => f,
        }
    }
}

pub fn reached_and_refused(nodes: &[zikaron_send::Why]) -> bool {
    nodes.iter().any(|w| matches!(w, zikaron_send::Why::Node { trouble: zikaron_anchor::rpc::Trouble::Node(_), .. }))
}

fn nodes_said(w: &zikaron_send::Why) -> &[zikaron_send::Why] {
    match w {
        zikaron_send::Why::Each(xs) => xs,
        zikaron_send::Why::AtChain { why, .. } => nodes_said(why),
        zikaron_send::Why::Node { trouble: zikaron_anchor::rpc::Trouble::Node(_), .. } | zikaron_send::Why::Scan { .. } => std::slice::from_ref(w),
        _ => &[],
    }
}

impl zikaron_seal::Coded for Fault {
    fn sealed_code(&self) -> Option<zikaron_seal::Code> {
        use zikaron_seal::Code as C;
        let k = self.which()?;
        [
            C::FileMissing, C::Denied, C::NotAFolder, C::Locked, C::LockedOut, C::KeyboxMissing, C::KeyboxShape, C::KeyboxSlot, C::KeyboxLocked,
            C::KeyboxNotEmpty, C::KdfBelowFloor, C::KeystoreParams, C::KeyMalformed, C::PinSet, C::PinShape, C::PinWrong,
            C::RecoveryNoMatch, C::RecoveryNotPrimary, C::LocalSeal, C::Ledger, C::ContentShape, C::SettingsShape, C::QueueShape,
            C::MachineShape, C::IdentitiesShape, C::CredentialExpired, C::CredentialMissing, C::CredentialShape, C::HomeHeld, C::HomeOtherMachine,
            C::HandedOff, C::CredentialPassMissing, C::CredentialPassUnknown, C::CredentialNote, C::CredentialFull, C::CredentialRowGone,
        ]
        .into_iter()
        .find(|c| known_of_sealed(*c) == Some(k))
    }

    fn sealed_tail(&self) -> &str {
        self.tail()
    }
}

#[cfg(test)]
mod unanswered_tests {
    use super::*;

    #[test]
    fn a_price_too_low_to_replace_says_the_earlier_one_is_in_the_way() {
        let node = || zikaron_send::Why::Text("replacement transaction underpriced".into());
        let said = |why| Fault::from(zikaron_send::Trouble::new(zikaron_send::Code::Underpriced, why)).what_key();
        assert_eq!(said(zikaron_send::Why::InTheWay { tx: "0x01".into(), why: Box::new(node()) }), Some(crate::lang::Key::FaultWhatInTheWay), "victim: one told to try later, whose own transaction hangs in the way");
        assert_eq!(said(node()), Some(Known::Underpriced.what()), "a first send too cheap: as before");
    }

    #[test]
    fn a_node_reached_that_refused_is_never_said_unreachable() {
        use zikaron_anchor::rpc::{Broke, Trouble as R};
        use zikaron_send::{Code, Trouble, Why};
        let closed = |n: &str| Why::Node { node: n.into(), trouble: R::Transport(Broke::Closed { node: n.into() }) };
        let refused = |n: &str| Why::Node { node: n.into(), trouble: R::Node("{\"code\":-32000,\"message\":\"logs unavailable\"}".into()) };
        let none: Fault = Trouble::new(Code::Unreachable, Why::Each(vec![closed("http://a"), closed("http://b")])).into();
        let one: Fault = Trouble::new(Code::Unreachable, Why::Each(vec![closed("http://a"), refused("http://b")])).into();
        let only: Fault = Trouble::new(Code::Unreachable, Why::Each(vec![refused("http://b")])).into();
        for f in [&none, &one, &only] {
            assert_eq!(f.which(), Some(Known::Unreachable), "the name stays: {f:?}");
        }
        assert_eq!((none.what_key(), none.next()), (Some(crate::lang::Key::FaultWhatUnreachable), crate::lang::t(crate::lang::Key::FaultNextUnreachable).to_string()));
        for f in [&one, &only] {
            assert_eq!((f.what_key(), f.next()), (Some(crate::lang::Key::FaultWhatUnanswered), crate::lang::t(crate::lang::Key::FaultNextUnanswered).to_string()), "{f:?}");
        }
        assert_eq!(one.nodes().len(), 2, "each node in the details, as before");
        assert!(!reached_and_refused(&[closed("http://a")]) && reached_and_refused(&[closed("http://a"), refused("http://b")]));
        let named: Fault = Trouble::new(Code::NodeRefused, Why::Each(vec![refused("http://b")])).into();
        assert_eq!(named.what_key(), Some(crate::lang::Key::FaultWhatNodeRefused));
    }
}

#[cfg(test)]
mod shown_tests {
    use super::*;

    #[test]
    fn every_refusal_whose_next_step_points_to_the_nodes_words_shows_them() {
        use zikaron_anchor::rpc::Trouble as R;
        use zikaron_send::{Code, Trouble, Why};
        let words = "{\"code\":-32000,\"message\":\"account service is closed for maintenance\"}";
        let node = "http://127.0.0.1:5";
        let refused = || Why::Node { node: node.into(), trouble: R::Node(words.into()) };
        let pointing: Vec<Known> = Known::ALL.iter().copied().filter(|k| k.next() == Some(crate::lang::Key::FaultNextNodeRefused)).collect();
        assert!(!pointing.is_empty());
        for k in pointing {
            let codes: Vec<Code> = Code::ALL.iter().copied().filter(|c| known_of_sent(*c) == k).collect();
            assert!(!codes.is_empty(), "{k:?} comes from a node's answer");
            for c in codes {
                for why in [refused(), Why::Each(vec![refused()]), Why::AtChain { chain: 31337, why: Box::new(refused()) }] {
                    let f: Fault = Trouble::new(c, why.clone()).into();
                    assert!(f.shown().contains(words), "{c:?} {why:?}: {:?}", f.shown());
                }
            }
        }
        let nonce: Fault = zikaron_send::node::said_trouble(node, &R::Node(words.into())).into();
        assert_eq!(nonce.next(), crate::lang::t(crate::lang::Key::FaultNextNodeRefused), "the refused question for the nonce");
        assert!(nonce.shown().contains(words), "{:?}", nonce.shown());
    }

    #[test]
    fn a_node_giving_way_by_the_cap_shows_why_and_what_it_said_last() {
        use zikaron_anchor::scan::{Asked, Refusal};
        use zikaron_send::{Code, Trouble, Why};
        let words = "{\"code\":-32000,\"message\":\"query exceeds max block range 2\"}";
        let r = Refusal::Unanswered { chain: 31337, asked: Asked::OverAsks { cap: 7, said: Some(words.into()) } };
        let line = format!("http://127.0.0.1:5 {}", zikaron_anchor::send::NotSaid::Logs(r.clone()).evidence());
        let f: Fault = Trouble::new(Code::ScanRefused, Why::Scan { unanswered: vec![Why::Text(line)], refused: vec![r.clone()] }).into();
        assert!(f.shown().contains("OVER_ASKS 7") && f.shown().contains(words), "{:?}", f.shown());
        assert_eq!(f.next(), crate::lang::t(crate::lang::Key::FaultNextOverAsks));
        let alone: Fault = Trouble::new(Code::ScanRefused, Why::Scan { unanswered: Vec::new(), refused: vec![r] }).into();
        assert!(alone.shown().contains("OVER_ASKS 7") && alone.shown().contains(words), "{:?}", alone.shown());
    }

    #[test]
    fn the_details_shown_carry_values_never_codes() {
        let missing = Fault::known(Known::FileMissing, "/p/a.txt");
        assert_eq!(missing.shown(), "/p/a.txt");
        assert!(missing.raw().starts_with(Known::FileMissing.as_str()), "the code stays in raw");
        assert_eq!(Fault::known(Known::FileMissing, "NOT_RECIPIENT").shown(), "", "a token alone shows nothing");
        assert_eq!(Fault::unknown(r#"NO_BYTES · /p/b · {"code":-32012,"message":"x"}"#).shown(), "/p/b");
    }
}

#[cfg(test)]
#[path = "../tests/support/without_test_items.rs"]
mod left_out;

#[cfg(test)]
mod next_tests {
    use super::*;

    fn sources(at: &std::path::Path, out: &mut Vec<String>) {
        for e in std::fs::read_dir(at).expect("the source reads").flatten() {
            let p = e.path();
            if p.is_dir() {
                sources(&p, out);
            } else if p.extension().and_then(|x| x.to_str()) == Some("rs") {
                let text = std::fs::read_to_string(&p).expect("a source file reads");
                out.push(left_out::without_test_items(&text));
            }
        }
    }

    fn args_of(call: &str) -> Vec<String> {
        let (mut depth, mut cur, mut out) = (0usize, String::new(), Vec::new());
        for ch in call.chars() {
            match ch {
                '(' | '[' | '{' => {
                    depth += 1;
                    cur.push(ch);
                }
                ')' | ']' | '}' if depth == 0 => break,
                ')' | ']' | '}' => {
                    depth -= 1;
                    cur.push(ch);
                }
                ',' if depth == 0 => out.push(std::mem::take(&mut cur)),
                _ => cur.push(ch),
            }
        }
        out.push(cur);
        out.into_iter().map(|a| a.trim().to_string()).collect()
    }

    fn key_named(arg: &str) -> Option<String> {
        let inner = arg.strip_prefix("Some(")?.strip_suffix(')')?;
        Some(inner.rsplit("::").next()?.trim().to_string())
    }

    fn then_keys() -> Vec<String> {
        let mut files = Vec::new();
        sources(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
        let mut names = Vec::new();
        for f in &files {
            for (i, _) in f.match_indices(".worded(") {
                if let Some(name) = args_of(&f[i + ".worded(".len()..]).get(1).and_then(|a| key_named(a)) {
                    names.push(name);
                }
            }
        }
        let fault = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/fault.rs")).expect("fault.rs");
        let table = fault.split("pub fn rule_words(").nth(1).and_then(|b| b.split("\n}\n").next()).unwrap_or_default();
        for (i, _) in table.match_indices("Some((") {
            if let Some(second) = args_of(&table[i + "Some((".len()..]).get(1) {
                names.push(second.rsplit("::").next().unwrap_or_default().to_string());
            }
        }
        names.sort();
        names.dedup();
        names
    }

    #[test]
    fn every_next_step_handed_as_then_is_said_whole_with_the_faults_own_evidence() {
        let names = then_keys();
        assert!(names.iter().any(|n| n == "ExitBehindSay"), "the reading finds the then keys: {names:?}");
        for name in &names {
            let key = crate::lang::Key::ALL.iter().copied().find(|k| format!("{k:?}") == *name).unwrap_or_else(|| panic!("{name} is handed as a then and is no key"));
            let said = Fault::known(Known::Broken, "7").worded(None, Some(key)).next();
            let slot = said.match_indices('{').any(|(i, _)| said[i + 1..].split('}').next().is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())));
            assert!(!slot && !said.is_empty(), "{name}: {said}");
        }
        let behind = Fault::known(Known::Broken, "7").worded(Some(crate::lang::Key::ExitBehind), Some(crate::lang::Key::ExitBehindSay));
        assert_eq!(behind.next(), crate::lang::fill1(crate::lang::Key::ExitBehindSay, "7"));
    }
}
