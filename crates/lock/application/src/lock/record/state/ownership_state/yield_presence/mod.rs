use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use lock_core_graphics_lock::YieldPresence as YieldPresenceModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum YieldPresence {
    #[default]
    Absence,
    Presence,
}

impl Layer for YieldPresence {
    type Layer = ApplicationLayer;
}

impl From<bool> for YieldPresence {
    fn from(presence: bool) -> Self {
        match presence {
            true => Self::Presence,
            false => Self::Absence,
        }
    }
}

impl From<YieldPresenceModel> for YieldPresence {
    fn from(yield_presence: YieldPresenceModel) -> Self {
        match yield_presence {
            YieldPresenceModel::Presence => Self::Presence,
            YieldPresenceModel::Absence => Self::Absence,
        }
    }
}

impl From<YieldPresence> for YieldPresenceModel {
    fn from(yield_presence: YieldPresence) -> Self {
        match yield_presence {
            YieldPresence::Presence => Self::Presence,
            YieldPresence::Absence => Self::Absence,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_presence_of_a_yield_survives_its_way_through_the_core() {
        let presences = [YieldPresence::from(true), YieldPresence::from(false)];

        let round = presences
            .map(YieldPresenceModel::from)
            .map(YieldPresence::from);

        assert_eq!(presences, [YieldPresence::Presence, YieldPresence::Absence]);
        assert_eq!(round, presences);
    }
}
