use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use lock_application::device::file::DeviceFile;
use lock_application::device::file::device_kind::DeviceKind;
use lock_application::device::tree::passthrough_presence::PassthroughPresence;
use lock_application::device::tree::persistence_presence::PersistencePresence;
use lock_application::graphics_user::GraphicsUser;
use lock_application::lock::record::state::LockState;
use lock_application::lock::record::state::device_state::DeviceState;
use lock_application::lock::record::state::handover_state::HandoverState;
use lock_application::lock::record::state::ownership_state::OwnershipState;
use lock_application::lock::record::state::ownership_state::demand_state::DemandState;
use lock_application::lock::record::state::ownership_state::yield_presence::YieldPresence;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct LockDocument {
    lock_name: String,
    map_index: u32,
    device_addresses: Vec<String>,
    device_files: Vec<FileDocument>,
    application_names: Vec<String>,
    maybe_default_owner: Option<String>,
    #[serde(default)]
    yield_presence: bool,
    maybe_owner: Option<String>,
    graphics_demands: Vec<DemandDocument>,
    console_users: Vec<UserDocument>,
    passthrough_presence: bool,
    persistence_presence: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct FileDocument {
    character_presence: bool,
    major: u32,
    minor: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct DemandDocument {
    application_name: String,
    waiter_identifier: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum UserDocument {
    #[serde(rename = "ProcessUser")]
    Process {
        process_identifier: u32,
        command_text: String,
        control_group_text: String,
    },
    #[serde(rename = "ConsoleUser")]
    Console { console_index: u32 },
    #[serde(rename = "FramebufferUser")]
    Framebuffer {
        device_text: String,
        driver_text: String,
    },
}

impl Layer for LockDocument {
    type Layer = InfrastructureLayer;
}

impl Layer for FileDocument {
    type Layer = InfrastructureLayer;
}

impl Layer for DemandDocument {
    type Layer = InfrastructureLayer;
}

impl Layer for UserDocument {
    type Layer = InfrastructureLayer;
}

impl From<&LockState> for LockDocument {
    fn from(lock_state: &LockState) -> Self {
        let device_state = lock_state.device_state();
        let ownership_state = lock_state.ownership_state();
        let handover_state = lock_state.handover_state();
        let device_files = device_state.device_files().iter();
        let demand_states = ownership_state.demand_states().iter();
        let console_users = handover_state.console_users().iter();
        Self {
            lock_name: String::from(lock_state.lock_name()),
            map_index: lock_state.map_index(),
            device_addresses: Vec::from(device_state.device_addresses()),
            device_files: Vec::from_iter(device_files.map(FileDocument::from)),
            application_names: Vec::from(ownership_state.application_names()),
            maybe_default_owner: ownership_state.maybe_default_owner().map(String::from),
            yield_presence: ownership_state.yield_presence() == YieldPresence::Presence,
            maybe_owner: ownership_state.maybe_owner().map(String::from),
            graphics_demands: Vec::from_iter(demand_states.map(DemandDocument::from)),
            console_users: Vec::from_iter(console_users.map(UserDocument::from)),
            passthrough_presence: handover_state.passthrough_presence()
                == PassthroughPresence::Presence,
            persistence_presence: handover_state.persistence_presence()
                == PersistencePresence::Presence,
        }
    }
}

impl From<LockDocument> for LockState {
    fn from(lock_document: LockDocument) -> Self {
        let device_files = lock_document.device_files.into_iter().map(DeviceFile::from);
        let device_state = DeviceState::from((
            lock_document.device_addresses,
            Vec::from_iter(device_files),
        ));
        let demand_states = lock_document.graphics_demands.into_iter();
        let ownership_state = OwnershipState::from((
            lock_document.application_names,
            lock_document.maybe_default_owner,
            YieldPresence::from(lock_document.yield_presence),
            lock_document.maybe_owner,
            Vec::from_iter(demand_states.map(DemandState::from)),
        ));
        let console_users = lock_document.console_users.into_iter();
        let handover_state = HandoverState::from((
            Vec::from_iter(console_users.map(GraphicsUser::from)),
            PassthroughPresence::from(lock_document.passthrough_presence),
            PersistencePresence::from(lock_document.persistence_presence),
        ));
        Self::from((
            lock_document.lock_name,
            lock_document.map_index,
            device_state,
            ownership_state,
            handover_state,
        ))
    }
}

impl From<&DeviceFile> for FileDocument {
    fn from(device_file: &DeviceFile) -> Self {
        Self {
            character_presence: device_file.device_kind() == DeviceKind::CharacterDevice,
            major: device_file.major(),
            minor: device_file.minor(),
        }
    }
}

impl From<FileDocument> for DeviceFile {
    fn from(file_document: FileDocument) -> Self {
        let device_kind = match file_document.character_presence {
            true => DeviceKind::CharacterDevice,
            false => DeviceKind::BlockDevice,
        };
        Self::from((device_kind, file_document.major, file_document.minor))
    }
}

impl From<&DemandState> for DemandDocument {
    fn from(demand_state: &DemandState) -> Self {
        Self {
            application_name: String::from(demand_state.application_name()),
            waiter_identifier: demand_state.waiter_identifier(),
        }
    }
}

impl From<DemandDocument> for DemandState {
    fn from(demand_document: DemandDocument) -> Self {
        Self::from((
            demand_document.application_name,
            demand_document.waiter_identifier,
        ))
    }
}

impl From<&GraphicsUser> for UserDocument {
    fn from(graphics_user: &GraphicsUser) -> Self {
        match graphics_user.clone() {
            GraphicsUser::ProcessUser {
                process_identifier,
                command_text,
                control_group_text,
            } => Self::Process {
                process_identifier,
                command_text,
                control_group_text,
            },
            GraphicsUser::ConsoleUser { console_index } => Self::Console { console_index },
            GraphicsUser::FramebufferUser {
                device_text,
                driver_text,
            } => Self::Framebuffer {
                device_text,
                driver_text,
            },
        }
    }
}

impl From<UserDocument> for GraphicsUser {
    fn from(user_document: UserDocument) -> Self {
        match user_document {
            UserDocument::Process {
                process_identifier,
                command_text,
                control_group_text,
            } => Self::ProcessUser {
                process_identifier,
                command_text,
                control_group_text,
            },
            UserDocument::Console { console_index } => Self::ConsoleUser { console_index },
            UserDocument::Framebuffer {
                device_text,
                driver_text,
            } => Self::FramebufferUser {
                device_text,
                driver_text,
            },
        }
    }
}
