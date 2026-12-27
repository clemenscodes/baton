use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum YieldPresence {
    #[default]
    Absence,
    Presence,
}

impl Layer for YieldPresence {
    type Layer = DomainLayer;
}

impl ValueObject for YieldPresence {}

impl From<bool> for YieldPresence {
    fn from(presence: bool) -> Self {
        match presence {
            true => Self::Presence,
            false => Self::Absence,
        }
    }
}
