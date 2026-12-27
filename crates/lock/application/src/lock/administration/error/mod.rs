use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use lock_core_graphics_lock::GraphicsLockError;
use lock_core_name::{ApplicationName, LockName};
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AdministrationError<
    DeviceProgramError,
    DeviceTreeError,
    ControlGroupError,
    LockRecordError,
    TaskTableError,
> {
    GraphicsLock {
        error: GraphicsLockError,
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
        lock_name: LockName,
    },
    OwnerPresence {
        lock_name: LockName,
        owner_name: ApplicationName,
    },
    DeadlineExpiry {
        lock_name: LockName,
        user_text: String,
    },
    UserSurvival {
        lock_name: LockName,
        user_text: String,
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
            Self::LockAbsence { lock_name } => write!(
                formatter,
                "There is no lock {lock_name}, enclose a GPU in it first."
            ),
            Self::OwnerPresence {
                lock_name,
                owner_name,
            } => write!(
                formatter,
                "{owner_name} owns the lock {lock_name}, so it is removed only after the release."
            ),
            Self::DeadlineExpiry {
                lock_name,
                user_text,
            } => write!(
                formatter,
                "The lock {lock_name} stayed in use by {user_text} until the deadline."
            ),
            Self::UserSurvival {
                lock_name,
                user_text,
            } => write!(
                formatter,
                "The lock {lock_name} could not be taken, {user_text} survived its end."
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
        Self::GraphicsLock { error }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type TextError = AdministrationError<
        &'static str,
        &'static str,
        &'static str,
        &'static str,
        &'static str,
    >;

    #[test]
    fn every_error_of_the_administration_reads_as_a_sentence() {
        let lock_name = LockName::try_from(String::from("rtx3080")).unwrap();
        let owner_name = ApplicationName::try_from(String::from("winix")).unwrap();
        let user_text = String::from("the process 7 resolve");
        let error: [TextError; 10] = [
            AdministrationError::from(GraphicsLockError::DefaultOwnerConflict {
                lock_text: String::from("rtx3080"),
                application_text: String::from("winix"),
            }),
            AdministrationError::DeviceProgram { error: "it broke" },
            AdministrationError::DeviceTree { error: "it broke" },
            AdministrationError::ControlGroup { error: "it broke" },
            AdministrationError::LockRecord { error: "it broke" },
            AdministrationError::TaskTable { error: "it broke" },
            AdministrationError::LockAbsence {
                lock_name: lock_name.clone(),
            },
            AdministrationError::OwnerPresence {
                lock_name: lock_name.clone(),
                owner_name,
            },
            AdministrationError::DeadlineExpiry {
                lock_name: lock_name.clone(),
                user_text: user_text.clone(),
            },
            AdministrationError::UserSurvival {
                lock_name,
                user_text,
            },
        ];

        let text = error.map(|error| error.to_string());

        assert_eq!(
            text,
            [
                "The lock rtx3080 already has the default owner winix.",
                "the device program failed, it broke",
                "the device failed, it broke",
                "the cgroup failed, it broke",
                "the record of the lock failed, it broke",
                "the processes of the host failed, it broke",
                "There is no lock rtx3080, enclose a GPU in it first.",
                "winix owns the lock rtx3080, so it is removed only after the release.",
                "The lock rtx3080 stayed in use by the process 7 resolve until the deadline.",
                "The lock rtx3080 could not be taken, the process 7 resolve survived its end.",
            ]
        );
    }
}
