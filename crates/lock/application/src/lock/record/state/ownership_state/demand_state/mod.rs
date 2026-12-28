use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use lock_core_demand::GraphicsDemand;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DemandState {
    application_name: String,
    waiter_identifier: u32,
}

impl Layer for DemandState {
    type Layer = ApplicationLayer;
}

impl DemandState {
    pub fn application_name(&self) -> &str {
        &self.application_name
    }

    pub fn waiter_identifier(&self) -> u32 {
        self.waiter_identifier
    }
}

impl From<(String, u32)> for DemandState {
    fn from((application_name, waiter_identifier): (String, u32)) -> Self {
        Self {
            application_name,
            waiter_identifier,
        }
    }
}

impl From<&GraphicsDemand> for DemandState {
    fn from(graphics_demand: &GraphicsDemand) -> Self {
        Self {
            application_name: graphics_demand.application_name().to_string(),
            waiter_identifier: graphics_demand.waiter_identifier(),
        }
    }
}
