use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use lock_core_graphics_lock::GraphicsLockError;
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LockRuleError {
    error: GraphicsLockError,
}

impl Layer for LockRuleError {
    type Layer = ApplicationLayer;
}

impl fmt::Display for LockRuleError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.error)
    }
}

impl error::Error for LockRuleError {}

impl From<GraphicsLockError> for LockRuleError {
    fn from(error: GraphicsLockError) -> Self {
        Self { error }
    }
}
