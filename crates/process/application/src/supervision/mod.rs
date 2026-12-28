pub mod error;
pub mod ports;
pub mod supervisor;

use crate::invocation::Invocation;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Supervision {
    invocation: Invocation,
    check_interval: Duration,
}

impl Layer for Supervision {
    type Layer = ApplicationLayer;
}

impl Supervision {
    pub fn invocation(&self) -> &Invocation {
        &self.invocation
    }

    pub fn check_interval(&self) -> Duration {
        self.check_interval
    }
}

impl From<(Invocation, Duration)> for Supervision {
    fn from((invocation, check_interval): (Invocation, Duration)) -> Self {
        Self {
            invocation,
            check_interval,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_supervision_contains_its_invocation_and_its_interval_between_two_checks() {
        let invocation = Invocation::default();
        let check_interval = Duration::from_millis(200);

        let supervision = Supervision::from((invocation.clone(), check_interval));

        assert_eq!(supervision.invocation(), &invocation);
        assert_eq!(supervision.check_interval(), check_interval);
    }
}
