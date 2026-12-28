use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use lock_core_graphics_lock::PassthroughPresence as PassthroughPresenceModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum PassthroughPresence {
    #[default]
    Absence,
    Presence,
}

impl Layer for PassthroughPresence {
    type Layer = ApplicationLayer;
}

impl From<bool> for PassthroughPresence {
    fn from(presence: bool) -> Self {
        match presence {
            true => Self::Presence,
            false => Self::Absence,
        }
    }
}

impl From<PassthroughPresenceModel> for PassthroughPresence {
    fn from(passthrough_presence: PassthroughPresenceModel) -> Self {
        match passthrough_presence {
            PassthroughPresenceModel::Presence => Self::Presence,
            PassthroughPresenceModel::Absence => Self::Absence,
        }
    }
}

impl From<PassthroughPresence> for PassthroughPresenceModel {
    fn from(passthrough_presence: PassthroughPresence) -> Self {
        match passthrough_presence {
            PassthroughPresence::Presence => Self::Presence,
            PassthroughPresence::Absence => Self::Absence,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_presence_of_a_passthrough_survives_its_way_through_the_core() {
        let presences = [
            PassthroughPresence::from(true),
            PassthroughPresence::from(false),
        ];

        let round = presences
            .map(PassthroughPresenceModel::from)
            .map(PassthroughPresence::from);

        assert_eq!(
            presences,
            [PassthroughPresence::Presence, PassthroughPresence::Absence]
        );
        assert_eq!(round, presences);
    }
}
