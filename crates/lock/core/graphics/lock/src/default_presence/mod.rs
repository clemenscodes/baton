use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum DefaultPresence {
    #[default]
    Absence,
    Presence,
}

impl Layer for DefaultPresence {
    type Layer = DomainLayer;
}

impl ValueObject for DefaultPresence {}

impl From<bool> for DefaultPresence {
    fn from(presence: bool) -> Self {
        match presence {
            true => Self::Presence,
            false => Self::Absence,
        }
    }
}
