pub(crate) mod cause;

use crate::lock::record::state::error::cause::StateCause;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LockStateError {
    lock_text: String,
    cause: StateCause,
}

impl Layer for LockStateError {
    type Layer = ApplicationLayer;
}

impl From<(String, StateCause)> for LockStateError {
    fn from((lock_text, cause): (String, StateCause)) -> Self {
        Self { lock_text, cause }
    }
}

impl fmt::Display for LockStateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { lock_text, cause } = self;
        write!(
            formatter,
            "the record of the lock {lock_text} contains no lock, {cause}"
        )
    }
}

impl error::Error for LockStateError {}
