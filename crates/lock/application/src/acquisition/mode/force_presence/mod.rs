use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum ForcePresence {
    #[default]
    Absence,
    Presence,
}

impl Layer for ForcePresence {
    type Layer = ApplicationLayer;
}

impl From<bool> for ForcePresence {
    fn from(presence: bool) -> Self {
        match presence {
            true => Self::Presence,
            false => Self::Absence,
        }
    }
}
