use serde::{Deserialize, Serialize};

use crate::CountimoError;

/// Document lifecycle state machine (`0 = Draf`, `1 = Disubmit`, `2 = Dibatalkan`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[repr(i16)]
pub enum DocStatus {
    #[default]
    Draft = 0,
    Submitted = 1,
    Cancelled = 2,
}

impl DocStatus {
    pub const fn as_i16(self) -> i16 {
        self as i16
    }

    pub const fn can_transition_to(self, next: Self) -> bool {
        matches!(
            (self, next),
            (Self::Draft, Self::Draft)
                | (Self::Draft, Self::Submitted)
                | (Self::Submitted, Self::Cancelled)
        )
    }

    pub fn transition(self, next: Self) -> Result<Self, CountimoError> {
        if self.can_transition_to(next) {
            Ok(next)
        } else {
            Err(CountimoError::InvalidTransition {
                from: self.as_i16(),
                to: next.as_i16(),
            })
        }
    }

    pub const fn label_id(self) -> &'static str {
        match self {
            Self::Draft => "Draf",
            Self::Submitted => "Disubmit",
            Self::Cancelled => "Dibatalkan",
        }
    }
}

impl TryFrom<i16> for DocStatus {
    type Error = CountimoError;

    fn try_from(value: i16) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Draft),
            1 => Ok(Self::Submitted),
            2 => Ok(Self::Cancelled),
            other => Err(CountimoError::ValidationFailed(format!(
                "nilai docstatus tidak dikenal: {other}"
            ))),
        }
    }
}
