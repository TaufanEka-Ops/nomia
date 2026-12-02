//! Shared domain primitive types for Countimo (`Decimal`, `DocStatus`, `DoctypeSlug`, errors).

pub mod decimal;
pub mod docstatus;
pub mod error;
pub mod identifier;

pub use decimal::{Money, Percent, Quantity};
pub use docstatus::DocStatus;
pub use error::CountimoError;
pub use identifier::DoctypeSlug;
