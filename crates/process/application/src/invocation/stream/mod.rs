use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum Stream {
    Capture,
    #[default]
    Inheritance,
}

impl Layer for Stream {
    type Layer = ApplicationLayer;
}
