pub mod demand_state;
pub mod yield_presence;

use crate::lock::record::state::error::cause::StateCause;
use crate::lock::record::state::ownership_state::demand_state::DemandState;
use crate::lock::record::state::ownership_state::yield_presence::YieldPresence;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use lock_core_demand::GraphicsDemand;
use lock_core_graphics_lock::{DefaultPresence, GraphicsLock, YieldPresence as YieldPresenceModel};
use lock_core_name::ApplicationName;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OwnershipState {
    application_names: Vec<String>,
    maybe_default_owner: Option<String>,
    yield_presence: YieldPresence,
    maybe_owner: Option<String>,
    demand_states: Vec<DemandState>,
}

impl Layer for OwnershipState {
    type Layer = ApplicationLayer;
}

impl OwnershipState {
    pub fn application_names(&self) -> &[String] {
        &self.application_names
    }

    pub fn maybe_default_owner(&self) -> Option<&str> {
        self.maybe_default_owner.as_deref()
    }

    pub fn yield_presence(&self) -> YieldPresence {
        self.yield_presence
    }

    pub fn maybe_owner(&self) -> Option<&str> {
        self.maybe_owner.as_deref()
    }

    pub fn demand_states(&self) -> &[DemandState] {
        &self.demand_states
    }

    pub(crate) fn try_restore_owners(
        self,
        graphics_lock: GraphicsLock,
    ) -> Result<GraphicsLock, StateCause> {
        let mut admitted_lock = graphics_lock;
        for application_text in self.application_names {
            let default_presence = DefaultPresence::from(
                self.maybe_default_owner.as_ref() == Some(&application_text),
            );
            admitted_lock = ApplicationName::try_from(application_text)
                .map_err(StateCause::from)
                .and_then(|application_name| {
                    admitted_lock
                        .try_admit(application_name, default_presence)
                        .map_err(StateCause::from)
                })?;
        }
        let yield_presence = YieldPresenceModel::from(self.yield_presence);
        let mut demand_lock = admitted_lock.record_yield_presence(yield_presence);
        for demand_state in self.demand_states {
            let application_text = String::from(demand_state.application_name());
            let application_name = ApplicationName::try_from(application_text)?;
            let waiter_identifier = demand_state.waiter_identifier();
            let graphics_demand = GraphicsDemand::from((application_name, waiter_identifier));
            demand_lock = demand_lock.try_record_demand(graphics_demand)?;
        }
        match self.maybe_owner {
            Some(owner_text) => {
                let owner_name = ApplicationName::try_from(owner_text)?;
                let owned_lock = demand_lock.try_recover_owner(owner_name)?;
                Ok(owned_lock)
            }
            None => Ok(demand_lock),
        }
    }
}

impl
    From<(
        Vec<String>,
        Option<String>,
        YieldPresence,
        Option<String>,
        Vec<DemandState>,
    )> for OwnershipState
{
    fn from(
        (application_names, maybe_default_owner, yield_presence, maybe_owner, demand_states): (
            Vec<String>,
            Option<String>,
            YieldPresence,
            Option<String>,
            Vec<DemandState>,
        ),
    ) -> Self {
        Self {
            application_names,
            maybe_default_owner,
            yield_presence,
            maybe_owner,
            demand_states,
        }
    }
}

impl From<&GraphicsLock> for OwnershipState {
    fn from(graphics_lock: &GraphicsLock) -> Self {
        let application_names = graphics_lock.application_names().iter();
        let graphics_demands = graphics_lock.graphics_demands().iter();
        Self {
            application_names: Vec::from_iter(application_names.map(ApplicationName::to_string)),
            maybe_default_owner: graphics_lock
                .maybe_default_owner()
                .map(ApplicationName::to_string),
            yield_presence: YieldPresence::from(graphics_lock.yield_presence()),
            maybe_owner: graphics_lock.maybe_owner().map(ApplicationName::to_string),
            demand_states: Vec::from_iter(graphics_demands.map(DemandState::from)),
        }
    }
}
