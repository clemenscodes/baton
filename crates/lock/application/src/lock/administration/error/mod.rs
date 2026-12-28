use crate::lock::record::state::error::LockStateError;
use crate::lock::rule_error::LockRuleError;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use lock_core_graphics_lock::GraphicsLockError;
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AdministrationError<
    DeviceProgramError,
    DeviceTreeError,
    ControlGroupError,
    LockRecordError,
    TaskTableError,
> {
    GraphicsLock {
        error: LockRuleError,
    },
    LockState {
        error: LockStateError,
    },
    DeviceProgram {
        error: DeviceProgramError,
    },
    DeviceTree {
        error: DeviceTreeError,
    },
    ControlGroup {
        error: ControlGroupError,
    },
    LockRecord {
        error: LockRecordError,
    },
    TaskTable {
        error: TaskTableError,
    },
    LockAbsence {
        lock_text: String,
    },
    OwnerPresence {
        lock_text: String,
        owner_text: String,
    },
    DeadlineExpiry {
        lock_text: String,
        user_text: String,
    },
    UserSurvival {
        lock_text: String,
        user_text: String,
    },
    WaiterAbsence {
        lock_text: String,
        waiter_identifier: u32,
    },
}

impl<DeviceProgramError, DeviceTreeError, ControlGroupError, LockRecordError, TaskTableError> Layer
    for AdministrationError<
        DeviceProgramError,
        DeviceTreeError,
        ControlGroupError,
        LockRecordError,
        TaskTableError,
    >
{
    type Layer = ApplicationLayer;
}

impl<
    DeviceProgramError: fmt::Display,
    DeviceTreeError: fmt::Display,
    ControlGroupError: fmt::Display,
    LockRecordError: fmt::Display,
    TaskTableError: fmt::Display,
> fmt::Display
    for AdministrationError<
        DeviceProgramError,
        DeviceTreeError,
        ControlGroupError,
        LockRecordError,
        TaskTableError,
    >
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::GraphicsLock { error } => write!(formatter, "{error}"),
            Self::LockState { error } => write!(formatter, "{error}"),
            Self::DeviceProgram { error } => {
                write!(formatter, "the device program failed, {error}")
            }
            Self::DeviceTree { error } => write!(formatter, "the device failed, {error}"),
            Self::ControlGroup { error } => write!(formatter, "the cgroup failed, {error}"),
            Self::LockRecord { error } => {
                write!(formatter, "the record of the lock failed, {error}")
            }
            Self::TaskTable { error } => {
                write!(formatter, "the processes of the host failed, {error}")
            }
            Self::LockAbsence { lock_text } => write!(
                formatter,
                "There is no lock {lock_text}, enclose a GPU in it first."
            ),
            Self::OwnerPresence {
                lock_text,
                owner_text,
            } => write!(
                formatter,
                "{owner_text} owns the lock {lock_text}, so it is removed only after the release."
            ),
            Self::DeadlineExpiry {
                lock_text,
                user_text,
            } => write!(
                formatter,
                "The lock {lock_text} stayed in use by {user_text} until the deadline."
            ),
            Self::UserSurvival {
                lock_text,
                user_text,
            } => write!(
                formatter,
                "The lock {lock_text} could not be taken, {user_text} survived its end."
            ),
            Self::WaiterAbsence {
                lock_text,
                waiter_identifier,
            } => write!(
                formatter,
                "The process {waiter_identifier} ended while it waited for the lock {lock_text}."
            ),
        }
    }
}

impl<
    DeviceProgramError: error::Error,
    DeviceTreeError: error::Error,
    ControlGroupError: error::Error,
    LockRecordError: error::Error,
    TaskTableError: error::Error,
> error::Error
    for AdministrationError<
        DeviceProgramError,
        DeviceTreeError,
        ControlGroupError,
        LockRecordError,
        TaskTableError,
    >
{
}

impl<DeviceProgramError, DeviceTreeError, ControlGroupError, LockRecordError, TaskTableError>
    From<GraphicsLockError>
    for AdministrationError<
        DeviceProgramError,
        DeviceTreeError,
        ControlGroupError,
        LockRecordError,
        TaskTableError,
    >
{
    fn from(error: GraphicsLockError) -> Self {
        let error = LockRuleError::from(error);
        Self::GraphicsLock { error }
    }
}

impl<DeviceProgramError, DeviceTreeError, ControlGroupError, LockRecordError, TaskTableError>
    From<LockStateError>
    for AdministrationError<
        DeviceProgramError,
        DeviceTreeError,
        ControlGroupError,
        LockRecordError,
        TaskTableError,
    >
{
    fn from(error: LockStateError) -> Self {
        Self::LockState { error }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lock::record::state::error::cause::StateCause;

    type TextError = AdministrationError<
        &'static str,
        &'static str,
        &'static str,
        &'static str,
        &'static str,
    >;

    #[test]
    fn every_error_of_the_administration_reads_as_a_sentence() {
        let lock_text = String::from("rtx3080");
        let owner_text = String::from("winix");
        let user_text = String::from("the process 7 resolve");
        let error: [TextError; 12] = [
            AdministrationError::from(GraphicsLockError::DefaultOwnerConflict {
                lock_text: String::from("rtx3080"),
                application_text: String::from("winix"),
            }),
            AdministrationError::from(LockStateError::from((
                String::from("rtx3080"),
                StateCause::from(GraphicsLockError::DeviceRepetition {
                    lock_text: String::from("rtx3080"),
                    address_text: String::from("0000:03:00.0"),
                }),
            ))),
            AdministrationError::DeviceProgram { error: "it broke" },
            AdministrationError::DeviceTree { error: "it broke" },
            AdministrationError::ControlGroup { error: "it broke" },
            AdministrationError::LockRecord { error: "it broke" },
            AdministrationError::TaskTable { error: "it broke" },
            AdministrationError::LockAbsence {
                lock_text: lock_text.clone(),
            },
            AdministrationError::OwnerPresence {
                lock_text: lock_text.clone(),
                owner_text,
            },
            AdministrationError::DeadlineExpiry {
                lock_text: lock_text.clone(),
                user_text: user_text.clone(),
            },
            AdministrationError::UserSurvival {
                lock_text: lock_text.clone(),
                user_text,
            },
            AdministrationError::WaiterAbsence {
                lock_text,
                waiter_identifier: 8,
            },
        ];

        let text = error.map(|error| error.to_string());

        assert_eq!(
            text,
            [
                "The lock rtx3080 already has the default owner winix.",
                "the record of the lock rtx3080 contains no lock, The lock rtx3080 already contains the device 0000:03:00.0.",
                "the device program failed, it broke",
                "the device failed, it broke",
                "the cgroup failed, it broke",
                "the record of the lock failed, it broke",
                "the processes of the host failed, it broke",
                "There is no lock rtx3080, enclose a GPU in it first.",
                "winix owns the lock rtx3080, so it is removed only after the release.",
                "The lock rtx3080 stayed in use by the process 7 resolve until the deadline.",
                "The lock rtx3080 could not be taken, the process 7 resolve survived its end.",
                "The process 8 ended while it waited for the lock rtx3080.",
            ]
        );
    }
}
