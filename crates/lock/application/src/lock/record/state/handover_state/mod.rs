use crate::device::tree::passthrough_presence::PassthroughPresence;
use crate::device::tree::persistence_presence::PersistencePresence;
use crate::graphics_user::GraphicsUser;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use lock_core_graphics_lock::{GraphicsLock, PersistencePresence as PersistencePresenceModel};
use lock_core_graphics_user::GraphicsUser as GraphicsUserModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct HandoverState {
    console_users: Vec<GraphicsUser>,
    passthrough_presence: PassthroughPresence,
    persistence_presence: PersistencePresence,
}

impl Layer for HandoverState {
    type Layer = ApplicationLayer;
}

impl HandoverState {
    pub fn console_users(&self) -> &[GraphicsUser] {
        &self.console_users
    }

    pub fn passthrough_presence(&self) -> PassthroughPresence {
        self.passthrough_presence
    }

    pub fn persistence_presence(&self) -> PersistencePresence {
        self.persistence_presence
    }

    pub(crate) fn restore_handover(self, graphics_lock: GraphicsLock) -> GraphicsLock {
        let console_users = self.console_users.into_iter().map(GraphicsUserModel::from);
        let console_lock = graphics_lock.record_console_users(Vec::from_iter(console_users));
        let persistence_presence = PersistencePresenceModel::from(self.persistence_presence);
        match self.passthrough_presence {
            PassthroughPresence::Presence => console_lock.record_passthrough(persistence_presence),
            PassthroughPresence::Absence => console_lock,
        }
    }
}

impl From<(Vec<GraphicsUser>, PassthroughPresence, PersistencePresence)> for HandoverState {
    fn from(
        (console_users, passthrough_presence, persistence_presence): (
            Vec<GraphicsUser>,
            PassthroughPresence,
            PersistencePresence,
        ),
    ) -> Self {
        Self {
            console_users,
            passthrough_presence,
            persistence_presence,
        }
    }
}

impl From<&GraphicsLock> for HandoverState {
    fn from(graphics_lock: &GraphicsLock) -> Self {
        let console_users = graphics_lock.console_users().iter();
        let passthrough_presence = graphics_lock.passthrough_presence();
        let persistence_presence = graphics_lock.persistence_presence();
        Self {
            console_users: Vec::from_iter(console_users.map(GraphicsUser::from)),
            passthrough_presence: PassthroughPresence::from(passthrough_presence),
            persistence_presence: PersistencePresence::from(persistence_presence),
        }
    }
}
