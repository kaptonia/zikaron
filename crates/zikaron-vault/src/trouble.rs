#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Code {
    FileMissing,
    Denied,
    NotAFolder,
    Unknown,
    Locked,
    LockedOut,
    KeyboxMissing,
    KeyboxShape,
    KeyboxSlot,
    KeyboxLocked,
    KeyboxNotEmpty,
    KdfBelowFloor,
    KeystoreParams,
    KeyMalformed,
    PinSet,
    PinShape,
    PinWrong,
    RecoveryNoMatch,
    RecoveryNotPrimary,
    LocalSeal,
    Ledger,
    ContentShape,
    SettingsShape,
    QueueShape,
    MachineShape,
    IdentitiesShape,
    CredentialExpired,
    CredentialMissing,
    CredentialShape,
    HomeHeld,
    HomeOtherMachine,
    HandedOff,
    CredentialPassMissing,
    CredentialPassUnknown,
    CredentialNote,
    CredentialFull,
    CredentialRowGone,
}

impl Code {
    pub fn one_slot(self) -> bool {
        matches!(self, Code::KeyboxSlot | Code::KeyMalformed)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Trouble {
    pub code: Code,
    pub tail: String,
}

impl Trouble {
    pub fn new(code: Code, tail: impl Into<String>) -> Trouble {
        Trouble { code, tail: tail.into() }
    }
}

pub trait Coded {
    fn sealed_code(&self) -> Option<Code>;
    fn sealed_tail(&self) -> &str;
}

impl Coded for Trouble {
    fn sealed_code(&self) -> Option<Code> {
        Some(self.code)
    }

    fn sealed_tail(&self) -> &str {
        &self.tail
    }
}
