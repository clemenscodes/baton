use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum PassthroughPresence {
    #[default]
    Absence,
    Presence,
}

impl Layer for PassthroughPresence {
    type Layer = DomainLayer;
}

impl ValueObject for PassthroughPresence {}

impl From<bool> for PassthroughPresence {
    fn from(presence: bool) -> Self {
        match presence {
            true => Self::Presence,
            false => Self::Absence,
        }
    }
}
