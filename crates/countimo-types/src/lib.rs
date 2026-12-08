//! Shared domain primitive types for Countimo (`Decimal`, `DocStatus`, `DoctypeSlug`, auth, errors).

pub mod auth;
pub mod decimal;
pub mod docstatus;
pub mod domain;
pub mod error;
pub mod identifier;

pub use auth::{
    AiAccountPolicy, AiMode, AuthPrincipal, AuthUser, ChallengePreview, DevicePublicKeyInfo,
    FieldDiffPreview, FlowToolInfo, FlowToolRiskClass, KillSwitchState, PermissionAction,
    PreparedChallenge, ReviewHighlight, SignedConfirmationApproval, UiAction, UiSubmitKind,
    UserTier,
};
pub use decimal::{Money, Percent, Quantity};
pub use docstatus::DocStatus;
pub use domain::{
    DimensionsMm, DomainActionRisk, PaperSize, StockEntryPurpose, TaxTransactionCode,
    ValuationMethod,
};
pub use error::CountimoError;
pub use identifier::DoctypeSlug;
