use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Completion {
    Success {
        output: Vec<u8>,
    },
    Failure {
        status: String,
        maybe_code: Option<i32>,
    },
}

impl Layer for Completion {
    type Layer = ApplicationLayer;
}
