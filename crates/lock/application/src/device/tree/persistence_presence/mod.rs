use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use lock_core_graphics_lock::PersistencePresence as PersistencePresenceModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum PersistencePresence {
    #[default]
    Absence,
    Presence,
}

impl Layer for PersistencePresence {
    type Layer = ApplicationLayer;
}

impl From<bool> for PersistencePresence {
    fn from(presence: bool) -> Self {
        match presence {
            true => Self::Presence,
            false => Self::Absence,
        }
    }
}

impl From<PersistencePresenceModel> for PersistencePresence {
    fn from(persistence_presence: PersistencePresenceModel) -> Self {
        match persistence_presence {
            PersistencePresenceModel::Presence => Self::Presence,
            PersistencePresenceModel::Absence => Self::Absence,
        }
    }
}

impl From<PersistencePresence> for PersistencePresenceModel {
    fn from(persistence_presence: PersistencePresence) -> Self {
        match persistence_presence {
            PersistencePresence::Presence => Self::Presence,
            PersistencePresence::Absence => Self::Absence,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_presence_of_the_persistence_survives_its_way_through_the_core() {
        let presences = [
            PersistencePresence::from(true),
            PersistencePresence::from(false),
        ];

        let round = presences
            .map(PersistencePresenceModel::from)
            .map(PersistencePresence::from);

        assert_eq!(
            presences,
            [PersistencePresence::Presence, PersistencePresence::Absence]
        );
        assert_eq!(round, presences);
    }
}
