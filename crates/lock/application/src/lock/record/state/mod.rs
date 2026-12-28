pub mod device_state;
pub mod error;
pub mod handover_state;
pub mod ownership_state;

use crate::lock::record::state::device_state::DeviceState;
use crate::lock::record::state::error::LockStateError;
use crate::lock::record::state::error::cause::StateCause;
use crate::lock::record::state::handover_state::HandoverState;
use crate::lock::record::state::ownership_state::OwnershipState;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use lock_core_graphics_lock::GraphicsLock;
use lock_core_name::LockName;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LockState {
    lock_name: String,
    map_index: u32,
    device_state: DeviceState,
    ownership_state: OwnershipState,
    handover_state: HandoverState,
}

impl Layer for LockState {
    type Layer = ApplicationLayer;
}

impl LockState {
    pub fn lock_name(&self) -> &str {
        &self.lock_name
    }

    pub fn map_index(&self) -> u32 {
        self.map_index
    }

    pub fn device_state(&self) -> &DeviceState {
        &self.device_state
    }

    pub fn ownership_state(&self) -> &OwnershipState {
        &self.ownership_state
    }

    pub fn handover_state(&self) -> &HandoverState {
        &self.handover_state
    }

    fn try_restore_lock(self) -> Result<GraphicsLock, StateCause> {
        let lock_name = LockName::try_from(self.lock_name)?;
        let graphics_lock = GraphicsLock::from((lock_name, self.map_index));
        let enclosed_lock = self.device_state.try_restore_devices(graphics_lock)?;
        let owned_lock = self.ownership_state.try_restore_owners(enclosed_lock)?;
        Ok(self.handover_state.restore_handover(owned_lock))
    }
}

impl From<(String, u32, DeviceState, OwnershipState, HandoverState)> for LockState {
    fn from(
        (lock_name, map_index, device_state, ownership_state, handover_state): (
            String,
            u32,
            DeviceState,
            OwnershipState,
            HandoverState,
        ),
    ) -> Self {
        Self {
            lock_name,
            map_index,
            device_state,
            ownership_state,
            handover_state,
        }
    }
}

impl From<&GraphicsLock> for LockState {
    fn from(graphics_lock: &GraphicsLock) -> Self {
        Self {
            lock_name: graphics_lock.lock_name().to_string(),
            map_index: graphics_lock.map_index(),
            device_state: DeviceState::from(graphics_lock),
            ownership_state: OwnershipState::from(graphics_lock),
            handover_state: HandoverState::from(graphics_lock),
        }
    }
}

impl TryFrom<LockState> for GraphicsLock {
    type Error = LockStateError;

    fn try_from(lock_state: LockState) -> Result<Self, Self::Error> {
        let lock_text = lock_state.lock_name.clone();
        lock_state
            .try_restore_lock()
            .map_err(|cause| LockStateError::from((lock_text, cause)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::device::file::DeviceFile;
    use crate::device::file::device_kind::DeviceKind;
    use crate::device::tree::passthrough_presence::PassthroughPresence;
    use crate::device::tree::persistence_presence::PersistencePresence;
    use crate::graphics_user::GraphicsUser;
    use crate::lock::record::state::ownership_state::demand_state::DemandState;
    use crate::lock::record::state::ownership_state::yield_presence::YieldPresence;

    mod fixture {
        use super::*;

        pub(crate) struct StateText {
            pub(crate) lock_text: &'static str,
            pub(crate) address_text: &'static str,
            pub(crate) application_text: &'static str,
            pub(crate) demand_state_text: &'static str,
            pub(crate) owner_text: &'static str,
        }

        impl Default for StateText {
            fn default() -> Self {
                Self {
                    lock_text: "rtx3080",
                    address_text: "0000:03:00.0",
                    application_text: "desktop",
                    demand_state_text: "desktop",
                    owner_text: "winix",
                }
            }
        }

        pub(crate) fn lock_state_factory(state_text: StateText) -> LockState {
            let device_state = DeviceState::from((
                vec![String::from(state_text.address_text)],
                vec![
                    DeviceFile::from((DeviceKind::CharacterDevice, 195, 1)),
                    DeviceFile::from((DeviceKind::BlockDevice, 8, 0)),
                ],
            ));
            let application_text = String::from(state_text.application_text);
            let ownership_state = OwnershipState::from((
                vec![application_text.clone(), String::from("winix")],
                Some(application_text),
                YieldPresence::Presence,
                Some(String::from(state_text.owner_text)),
                vec![DemandState::from((
                    String::from(state_text.demand_state_text),
                    9,
                ))],
            ));
            let handover_state = HandoverState::from((
                vec![GraphicsUser::ConsoleUser { console_index: 1 }],
                PassthroughPresence::Presence,
                PersistencePresence::Presence,
            ));
            LockState::from((
                String::from(state_text.lock_text),
                2,
                device_state,
                ownership_state,
                handover_state,
            ))
        }
    }

    #[test]
    fn a_state_becomes_the_lock_it_was_made_from() {
        let lock_state = fixture::lock_state_factory(fixture::StateText::default());

        let graphics_lock = GraphicsLock::try_from(lock_state.clone()).unwrap();

        assert_eq!(LockState::from(&graphics_lock), lock_state);
        assert_eq!(lock_state.lock_name(), "rtx3080");
        assert_eq!(lock_state.map_index(), 2);
        let device_state = lock_state.device_state();
        assert_eq!(device_state.device_addresses(), ["0000:03:00.0"]);
        assert_eq!(device_state.device_files().len(), 2);
        let ownership_state = lock_state.ownership_state();
        assert_eq!(ownership_state.application_names(), ["desktop", "winix"]);
        assert_eq!(ownership_state.maybe_default_owner(), Some("desktop"));
        assert_eq!(ownership_state.yield_presence(), YieldPresence::Presence);
        assert_eq!(ownership_state.maybe_owner(), Some("winix"));
        let demand_state = &ownership_state.demand_states()[0];
        assert_eq!(demand_state.application_name(), "desktop");
        assert_eq!(demand_state.waiter_identifier(), 9);
        let handover_state = lock_state.handover_state();
        assert_eq!(handover_state.console_users().len(), 1);
        assert_eq!(
            handover_state.passthrough_presence(),
            PassthroughPresence::Presence
        );
        assert_eq!(
            handover_state.persistence_presence(),
            PersistencePresence::Presence
        );
    }

    #[test]
    fn a_state_that_breaks_a_rule_of_the_core_is_an_error_that_names_its_lock() {
        let state_text = [
            fixture::StateText {
                lock_text: "--lock",
                ..fixture::StateText::default()
            },
            fixture::StateText {
                address_text: "03:00",
                ..fixture::StateText::default()
            },
            fixture::StateText {
                application_text: "--desktop",
                ..fixture::StateText::default()
            },
            fixture::StateText {
                demand_state_text: "--desktop",
                ..fixture::StateText::default()
            },
            fixture::StateText {
                demand_state_text: "resolve",
                ..fixture::StateText::default()
            },
            fixture::StateText {
                owner_text: "--winix",
                ..fixture::StateText::default()
            },
            fixture::StateText {
                owner_text: "resolve",
                ..fixture::StateText::default()
            },
        ];

        let texts = state_text.map(|state_text| {
            let lock_state = fixture::lock_state_factory(state_text);
            let error = GraphicsLock::try_from(lock_state).unwrap_err();
            error.to_string()
        });

        let expectations = [
            "the record of the lock --lock contains no lock, `--lock` is no name of a lock",
            "the record of the lock rtx3080 contains no lock, `03:00` is no PCI address",
            "the record of the lock rtx3080 contains no lock, `--desktop` is no name",
            "the record of the lock rtx3080 contains no lock, `--desktop` is no name",
            "the record of the lock rtx3080 contains no lock, resolve is no eligible application",
            "the record of the lock rtx3080 contains no lock, `--winix` is no name",
            "the record of the lock rtx3080 contains no lock, resolve is no eligible application",
        ];
        for (text, expectation) in texts.iter().zip(expectations) {
            assert!(text.starts_with(expectation), "{text}");
        }
    }

    #[test]
    fn a_state_that_names_a_device_twice_is_an_error() {
        let address_text = String::from("0000:03:00.0");
        let device_state = DeviceState::from((
            vec![address_text.clone(), address_text],
            Vec::new(),
        ));
        let graphics_lock = fixture::lock_state_factory(fixture::StateText::default());
        let lock_state = LockState {
            device_state,
            ..graphics_lock
        };

        let error = GraphicsLock::try_from(lock_state).unwrap_err();

        let text = error.to_string();
        assert!(text.contains("already contains the device 0000:03:00.0"));
    }
}
