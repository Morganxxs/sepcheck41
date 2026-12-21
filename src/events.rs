use serde::{Deserialize, Serialize};

/// Event emitted by a SEP-41 token operation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum TokenEventType {
    /// Tokens moved from one account to another.
    Transfer {
        /// Account whose balance is debited.
        from: String,
        /// Account whose balance is credited.
        to: String,
        /// Amount of tokens moved.
        amount: i128,
    },
    /// Spending approval granted by an owner to a spender.
    Approve {
        /// Account that grants the allowance.
        from: String,
        /// Account allowed to spend the tokens.
        spender: String,
        /// Maximum amount the spender may use.
        amount: i128,
        /// Ledger at which the allowance stops being valid.
        expiration_ledger: u32,
    },
    /// Tokens removed from an account, reducing total supply.
    Burn {
        /// Account whose tokens are burned.
        from: String,
        /// Amount of tokens burned.
        amount: i128,
    },
    /// Tokens removed from an account by an admin, reducing total supply.
    Clawback {
        /// Admin that performs the clawback.
        admin: String,
        /// Account whose tokens are clawed back.
        from: String,
        /// Amount of tokens clawed back.
        amount: i128,
    },
}

impl TokenEventType {
    /// Returns the lowercase name of the event kind.
    pub fn kind_name(&self) -> &'static str {
        match self {
            Self::Transfer { .. } => "transfer",
            Self::Approve { .. } => "approve",
            Self::Burn { .. } => "burn",
            Self::Clawback { .. } => "clawback",
        }
    }

    /// Returns the token amount carried by the event.
    pub fn amount(&self) -> i128 {
        match self {
            Self::Transfer { amount, .. }
            | Self::Approve { amount, .. }
            | Self::Burn { amount, .. }
            | Self::Clawback { amount, .. } => *amount,
        }
    }
}

/// Token event together with the ledger at which it was emitted.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EmittedTokenEvent {
    /// Ledger sequence at which the event was emitted.
    pub ledger: u32,
    /// Event payload.
    pub event: TokenEventType,
}

#[cfg(test)]
mod tests {
    use super::TokenEventType;

    fn transfer() -> TokenEventType {
        TokenEventType::Transfer {
            from: "ALICE".to_string(),
            to: "BOB".to_string(),
            amount: 100,
        }
    }

    fn approve() -> TokenEventType {
        TokenEventType::Approve {
            from: "ALICE".to_string(),
            spender: "SPENDER".to_string(),
            amount: 200,
            expiration_ledger: 1500,
        }
    }

    fn burn() -> TokenEventType {
        TokenEventType::Burn {
            from: "ALICE".to_string(),
            amount: 300,
        }
    }

    fn clawback() -> TokenEventType {
        TokenEventType::Clawback {
            admin: "ADMIN".to_string(),
            from: "ALICE".to_string(),
            amount: 400,
        }
    }

    #[test]
    fn kind_name_covers_all_variants() {
        assert_eq!(transfer().kind_name(), "transfer");
        assert_eq!(approve().kind_name(), "approve");
        assert_eq!(burn().kind_name(), "burn");
        assert_eq!(clawback().kind_name(), "clawback");
    }

    #[test]
    fn amount_returns_field_for_all_variants() {
        assert_eq!(transfer().amount(), 100);
        assert_eq!(approve().amount(), 200);
        assert_eq!(burn().amount(), 300);
        assert_eq!(clawback().amount(), 400);
    }
}
