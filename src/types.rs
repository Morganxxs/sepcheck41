use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TokenMetadata {
    pub decimal: u32,
    pub name: String,
    pub symbol: String,
}

impl TokenMetadata {
    pub fn format_scaled(&self, raw_amount: i128) -> String {
        if self.decimal == 0 {
            return raw_amount.to_string();
        }
        let factor = 10i128.pow(self.decimal);
        let absolute = raw_amount.unsigned_abs();
        let whole = absolute / factor as u128;
        let frac = absolute % factor as u128;
        let sign = if raw_amount.is_negative() { "-" } else { "" };
        format!(
            "{}{}.{:0width$}",
            sign,
            whole,
            frac,
            width = self.decimal as usize
        )
    }

    pub fn validate_symbol_format(symbol: &str) -> Result<(), &'static str> {
        if symbol.is_empty() || symbol.len() > 12 {
            return Err("Symbol length must be between 1 and 12 characters");
        }
        if !symbol
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            return Err("Symbol must contain only ASCII alphanumeric or underscore characters");
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AllowanceEntry {
    pub from: String,
    pub spender: String,
    pub amount: i128,
    pub expiration_ledger: u32,
}

impl AllowanceEntry {
    pub fn is_expired(&self, current_ledger: u32) -> bool {
        self.expiration_ledger < current_ledger
    }
}

#[cfg(test)]
mod tests {
    use super::{AllowanceEntry, MockTokenState, TokenMetadata};
    use crate::events::{EmittedTokenEvent, TokenEventType};

    fn metadata(decimal: u32) -> TokenMetadata {
        TokenMetadata {
            decimal,
            name: "Test".to_string(),
            symbol: "TEST".to_string(),
        }
    }

    #[test]
    fn format_scaled_preserves_sign_and_zero_decimal_formatting() {
        let metadata = self::metadata(7);
        assert_eq!(metadata.format_scaled(15_000_000), "1.5000000");
        assert_eq!(metadata.format_scaled(0), "0.0000000");
        assert_eq!(metadata.format_scaled(-5), "-0.0000005");
        assert_eq!(metadata.format_scaled(-15_000_000), "-1.5000000");

        let zero = self::metadata(0);
        assert_eq!(zero.format_scaled(42), "42");
        assert_eq!(zero.format_scaled(-42), "-42");
        assert_eq!(zero.format_scaled(0), "0");
    }

    #[test]
    fn validate_symbol_format_boundary_and_character_rules() {
        for valid in ["A", "ABCDEFGHIJKL", "USD2", "A_B_1"] {
            assert!(
                TokenMetadata::validate_symbol_format(valid).is_ok(),
                "expected valid symbol: {valid}"
            );
        }

        for invalid in ["", "ABCDEFGHIJKLM", "USD C", "USD-C", "EUR€"] {
            assert!(
                TokenMetadata::validate_symbol_format(invalid).is_err(),
                "expected invalid symbol: {invalid}"
            );
        }
    }

    #[test]
    fn token_metadata_equality_compares_all_fields() {
        let base = metadata(7);

        assert_eq!(base, metadata(7));
        assert_ne!(base, metadata(6));
        assert_ne!(
            base,
            TokenMetadata {
                name: "Other".to_string(),
                ..base.clone()
            }
        );
        assert_ne!(
            base,
            TokenMetadata {
                symbol: "OTHER".to_string(),
                ..base.clone()
            }
        );
    }

    fn allowance() -> AllowanceEntry {
        AllowanceEntry {
            from: "ALICE".to_string(),
            spender: "SPENDER".to_string(),
            amount: 500,
            expiration_ledger: 1500,
        }
    }

    #[test]
    fn allowance_entry_is_expired_at_ledger_boundary() {
        let entry = allowance();

        assert!(!entry.is_expired(1499));
        assert!(!entry.is_expired(1500));
        assert!(entry.is_expired(1501));
    }

    fn mock_state() -> MockTokenState {
        let mut state = MockTokenState::new("Test", "TEST", 7);
        state.mint("ALICE", 1_000);
        state
            .allowances
            .insert(("ALICE".to_string(), "SPENDER".to_string()), allowance());
        state.emitted_events.push(EmittedTokenEvent {
            ledger: 1000,
            event: TokenEventType::Approve {
                from: "ALICE".to_string(),
                spender: "SPENDER".to_string(),
                amount: 500,
                expiration_ledger: 1500,
            },
        });
        state
    }

    #[test]
    fn mock_token_state_equality_compares_all_fields() {
        let base = mock_state();

        assert_eq!(base, mock_state());

        let mut different_metadata = mock_state();
        different_metadata.metadata.as_mut().unwrap().symbol = "OTHER".to_string();
        assert_ne!(base, different_metadata);

        let mut different_balances = mock_state();
        different_balances.balances.insert("BOB".to_string(), 1);
        assert_ne!(base, different_balances);

        let mut different_allowances = mock_state();
        different_allowances
            .allowances
            .get_mut(&("ALICE".to_string(), "SPENDER".to_string()))
            .unwrap()
            .amount += 1;
        assert_ne!(base, different_allowances);

        let mut different_events = mock_state();
        different_events.emitted_events[0].ledger += 1;
        assert_ne!(base, different_events);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct MockTokenState {
    pub metadata: Option<TokenMetadata>,
    pub total_supply: i128,
    pub balances: std::collections::HashMap<String, i128>,
    pub allowances: std::collections::HashMap<(String, String), AllowanceEntry>,
    pub emitted_events: Vec<crate::events::EmittedTokenEvent>,
    pub current_ledger: u32,
}

impl MockTokenState {
    pub fn new(name: impl Into<String>, symbol: impl Into<String>, decimal: u32) -> Self {
        Self {
            metadata: Some(TokenMetadata {
                name: name.into(),
                symbol: symbol.into(),
                decimal,
            }),
            total_supply: 0,
            balances: std::collections::HashMap::new(),
            allowances: std::collections::HashMap::new(),
            emitted_events: Vec::new(),
            current_ledger: 1000,
        }
    }

    pub fn mint(&mut self, account: impl Into<String>, amount: i128) {
        if amount > 0 {
            *self.balances.entry(account.into()).or_insert(0) += amount;
            self.total_supply += amount;
        }
    }

    pub fn total_balance_sum(&self) -> i128 {
        self.balances.values().copied().sum()
    }
}
