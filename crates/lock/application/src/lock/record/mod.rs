pub mod state;

use crate::lock::record::state::LockState;
use domain_driven_design_application::port::DrivenPort;
use std::error;

pub trait LockRecord: DrivenPort {
    type Error: error::Error;
    type RecordLease;

    fn try_lease_records(&self) -> Result<Self::RecordLease, Self::Error>;

    fn try_load_lock(&self, lock_name: &str) -> Result<Option<LockState>, Self::Error>;

    fn try_load_locks(&self) -> Result<Vec<LockState>, Self::Error>;

    fn try_store_lock(&self, lock_state: &LockState) -> Result<(), Self::Error>;

    fn try_delete_lock(&self, lock_name: &str) -> Result<(), Self::Error>;
}
