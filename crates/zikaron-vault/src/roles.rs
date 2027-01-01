#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Author,
    Grantee,
}

impl Role {
    pub const ALL: [Role; 2] = [Role::Author, Role::Grantee];

    pub fn as_str(self) -> &'static str {
        match self {
            Role::Author => crate::envelope::SEATS[0],
            Role::Grantee => crate::envelope::SEATS[1],
        }
    }

    pub fn other(self) -> Role {
        match self {
            Role::Author => Role::Grantee,
            Role::Grantee => Role::Author,
        }
    }
}
