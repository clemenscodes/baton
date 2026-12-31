mod configuration;
mod error;
mod lock_document;
mod record_lease;

pub use configuration::RecordConfiguration;
pub use error::LockRecordError;
pub use record_lease::RecordLease;

use crate::lock_document::LockDocument;
use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use lock_application::lock::record::LockRecord as LockRecordPort;
use lock_application::lock::record::state::LockState;
use rustix::fs::FlockOperation;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LockRecord {
    record_configuration: RecordConfiguration,
}

impl Layer for LockRecord {
    type Layer = InfrastructureLayer;
}

impl Adapter for LockRecord {}

impl Port for LockRecord {}

impl DrivenPort for LockRecord {}

impl From<RecordConfiguration> for LockRecord {
    fn from(record_configuration: RecordConfiguration) -> Self {
        Self {
            record_configuration,
        }
    }
}

impl LockRecordPort for LockRecord {
    type Error = LockRecordError;
    type RecordLease = RecordLease;

    fn try_lease_records(&self) -> Result<RecordLease, LockRecordError> {
        let record_directory = self.record_configuration.record_directory();
        let lease_path = record_directory.join(Self::LEASE_NAME);
        fs::create_dir_all(record_directory)
            .and_then(|()| Self::try_open_lease(&lease_path))
            .map(RecordLease::from)
            .map_err(|error| LockRecordError::RecordLease {
                path: lease_path.clone(),
                error,
            })
    }

    fn try_load_lock(&self, lock_name: &str) -> Result<Option<LockState>, LockRecordError> {
        let record_path = self.record_path(lock_name);
        match fs::read_to_string(&record_path) {
            Ok(record_text) => Self::try_parse_lock(&record_path, &record_text).map(Some),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(Self::compose_input_error(&record_path, error)),
        }
    }

    fn try_load_locks(&self) -> Result<Vec<LockState>, LockRecordError> {
        let record_directory = self.record_configuration.record_directory();
        let path_outcome = fs::read_dir(record_directory).and_then(|entries| {
            io::Result::<Vec<PathBuf>>::from_iter(
                entries.map(|entry_outcome| entry_outcome.map(|entry| entry.path())),
            )
        });
        let record_paths = match path_outcome {
            Ok(record_paths) => record_paths,
            Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
            Err(error) => return Err(Self::compose_input_error(record_directory, error)),
        };
        let mut record_paths = Vec::from_iter(record_paths.into_iter().filter(|record_path| {
            record_path
                .extension()
                .is_some_and(|extension| extension == Self::RECORD_EXTENSION)
        }));
        record_paths.sort();
        let mut lock_states = Vec::new();
        for record_path in record_paths {
            let record_text = fs::read_to_string(&record_path)
                .map_err(|error| Self::compose_input_error(&record_path, error))?;
            lock_states.push(Self::try_parse_lock(&record_path, &record_text)?);
        }
        Ok(lock_states)
    }

    fn try_store_lock(&self, lock_state: &LockState) -> Result<(), LockRecordError> {
        let record_path = self.record_path(lock_state.lock_name());
        let transfer_path = record_path.with_extension(Self::TRANSFER_EXTENSION);
        let lock_document = LockDocument::from(lock_state);
        serde_json::to_string_pretty(&lock_document)
            .map_err(io::Error::from)
            .and_then(|record_text| fs::write(&transfer_path, record_text))
            .and_then(|()| fs::rename(&transfer_path, &record_path))
            .map_err(|error| LockRecordError::Output {
                path: record_path.clone(),
                error,
            })
    }

    fn try_delete_lock(&self, lock_name: &str) -> Result<(), LockRecordError> {
        let record_path = self.record_path(lock_name);
        match fs::remove_file(&record_path) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(LockRecordError::Output {
                path: record_path,
                error,
            }),
            _ => Ok(()),
        }
    }
}

impl LockRecord {
    const LEASE_NAME: &'static str = "lease";
    const RECORD_EXTENSION: &'static str = "json";
    const TRANSFER_EXTENSION: &'static str = "transfer";

    fn record_path(&self, lock_text: &str) -> PathBuf {
        let record_name = format!("{lock_text}.{}", Self::RECORD_EXTENSION);
        self.record_configuration
            .record_directory()
            .join(record_name)
    }

    fn try_open_lease(lease_path: &Path) -> io::Result<File> {
        OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(lease_path)
            .and_then(|lease_file| {
                rustix::fs::flock(&lease_file, FlockOperation::LockExclusive)
                    .map(|()| lease_file)
                    .map_err(io::Error::from)
            })
    }

    fn try_parse_lock(record_path: &Path, record_text: &str) -> Result<LockState, LockRecordError> {
        serde_json::from_str::<LockDocument>(record_text)
            .map_err(|error| LockRecordError::Document {
                path: PathBuf::from(record_path),
                error,
            })
            .map(LockState::from)
    }

    fn compose_input_error(path: &Path, error: io::Error) -> LockRecordError {
        LockRecordError::Input {
            path: PathBuf::from(path),
            error,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lock_application::device::file::DeviceFile;
    use lock_application::device::file::device_kind::DeviceKind;
    use lock_application::device::tree::passthrough_presence::PassthroughPresence;
    use lock_application::device::tree::persistence_presence::PersistencePresence;
    use lock_application::graphics_user::GraphicsUser;
    use lock_application::lock::record::state::device_state::DeviceState;
    use lock_application::lock::record::state::handover_state::HandoverState;
    use lock_application::lock::record::state::ownership_state::OwnershipState;
    use lock_application::lock::record::state::ownership_state::demand_state::DemandState;
    use lock_application::lock::record::state::ownership_state::yield_presence::YieldPresence;
    use std::env;
    use std::process;

    mod fixture {
        use super::*;

        pub(crate) fn record_directory_factory(name: &str) -> PathBuf {
            let record_directory = env::temp_dir()
                .join(format!("baton-record-{name}-{}", process::id()));
            drop(fs::remove_dir_all(&record_directory));
            record_directory
        }

        pub(crate) fn lock_record_factory(record_directory: &Path) -> LockRecord {
            LockRecord::from(RecordConfiguration::from(PathBuf::from(record_directory)))
        }

        pub(crate) fn lock_state_factory(lock_text: &str) -> LockState {
            let device_state = DeviceState::from((
                vec![String::from("0000:03:00.0")],
                vec![
                    DeviceFile::from((DeviceKind::CharacterDevice, 195, 1)),
                    DeviceFile::from((DeviceKind::BlockDevice, 8, 0)),
                ],
            ));
            let ownership_state = OwnershipState::from((
                vec![String::from("desktop"), String::from("winix")],
                Some(String::from("desktop")),
                YieldPresence::Absence,
                Some(String::from("winix")),
                vec![DemandState::from((String::from("desktop"), 9))],
            ));
            let console_users = vec![
                GraphicsUser::ConsoleUser { console_index: 1 },
                GraphicsUser::FramebufferUser {
                    device_text: String::from("efi-framebuffer.0"),
                    driver_text: String::from("efi-framebuffer"),
                },
                GraphicsUser::ProcessUser {
                    process_identifier: 7,
                    command_text: String::from("render"),
                    control_group_text: String::from("/user.slice"),
                },
            ];
            let handover_state = HandoverState::from((
                console_users,
                PassthroughPresence::Presence,
                PersistencePresence::Presence,
            ));
            let lock_text = String::from(lock_text);
            LockState::from((lock_text, 2, device_state, ownership_state, handover_state))
        }
    }

    #[test]
    fn a_stored_lock_loads_again_with_every_part() {
        let record_directory = fixture::record_directory_factory("round");
        let lock_record = fixture::lock_record_factory(&record_directory);
        let lock_state = fixture::lock_state_factory("rtx3080");
        let record_lease = lock_record.try_lease_records().unwrap();

        lock_record.try_store_lock(&lock_state).unwrap();
        let maybe_lock_state = lock_record.try_load_lock(lock_state.lock_name()).unwrap();

        assert_eq!(maybe_lock_state, Some(lock_state));
        assert!(record_directory.join("lease").is_file());
        assert!(record_lease.lease_file().metadata().is_ok());
        fs::remove_dir_all(record_directory).unwrap();
    }

    #[test]
    fn a_lease_excludes_every_other_request_until_it_ends() {
        let record_directory = fixture::record_directory_factory("lease");
        let lock_record = fixture::lock_record_factory(&record_directory);
        let record_lease = lock_record.try_lease_records().unwrap();
        let lease_file = File::open(record_directory.join("lease")).unwrap();

        assert!(rustix::fs::flock(&lease_file, FlockOperation::NonBlockingLockShared).is_err());
        drop(record_lease);
        assert!(rustix::fs::flock(&lease_file, FlockOperation::NonBlockingLockShared).is_ok());

        fs::remove_dir_all(record_directory).unwrap();
    }

    #[test]
    fn a_record_names_the_kind_of_every_user_as_the_records_of_every_host_do() {
        let record_directory = fixture::record_directory_factory("kind");
        let lock_record = fixture::lock_record_factory(&record_directory);
        lock_record.try_lease_records().unwrap();

        lock_record
            .try_store_lock(&fixture::lock_state_factory("rtx3080"))
            .unwrap();

        let record_text = fs::read_to_string(record_directory.join("rtx3080.json")).unwrap();
        for expectation in [
            "\"ConsoleUser\"",
            "\"FramebufferUser\"",
            "\"ProcessUser\"",
            "\"yield_presence\": false",
            "\"passthrough_presence\": true",
            "\"persistence_presence\": true",
        ] {
            assert!(record_text.contains(expectation), "{expectation}");
        }
        fs::remove_dir_all(record_directory).unwrap();
    }

    #[test]
    fn every_lock_loads_in_the_order_of_its_name_and_a_deletion_removes_it() {
        let record_directory = fixture::record_directory_factory("order");
        let lock_record = fixture::lock_record_factory(&record_directory);
        let lock_state = [
            fixture::lock_state_factory("quadro"),
            fixture::lock_state_factory("arc"),
        ];
        assert_eq!(lock_record.try_load_locks().unwrap(), Vec::new());
        lock_record.try_lease_records().unwrap();
        lock_record.try_store_lock(&lock_state[0]).unwrap();
        lock_record.try_store_lock(&lock_state[1]).unwrap();
        fs::write(record_directory.join("notes.text"), "").unwrap();

        let lock_states = lock_record.try_load_locks().unwrap();
        lock_record
            .try_delete_lock(lock_state[0].lock_name())
            .unwrap();
        lock_record
            .try_delete_lock(lock_state[0].lock_name())
            .unwrap();

        assert_eq!(lock_states, [lock_state[1].clone(), lock_state[0].clone()]);
        assert_eq!(
            lock_record
                .try_load_lock(lock_state[0].lock_name())
                .unwrap(),
            None
        );
        fs::remove_dir_all(record_directory).unwrap();
    }

    #[test]
    fn a_directory_instead_of_a_file_fails_every_request() {
        let record_directory = fixture::record_directory_factory("blocked");
        fs::create_dir_all(record_directory.parent().unwrap()).unwrap();
        fs::write(&record_directory, "").unwrap();
        let lock_record = fixture::lock_record_factory(&record_directory);
        let lock_state = fixture::lock_state_factory("rtx3080");

        let outcome = [
            lock_record.try_lease_records().map(|_| ()),
            lock_record.try_store_lock(&lock_state),
            lock_record.try_load_locks().map(|_| ()),
            lock_record
                .try_load_lock(lock_state.lock_name())
                .map(|_| ()),
        ];

        assert!(matches!(
            outcome[0],
            Err(LockRecordError::RecordLease { .. })
        ));
        assert!(matches!(outcome[1], Err(LockRecordError::Output { .. })));
        assert!(matches!(outcome[2], Err(LockRecordError::Input { .. })));
        assert!(matches!(outcome[3], Err(LockRecordError::Input { .. })));
        fs::remove_file(record_directory).unwrap();
    }

    #[test]
    fn a_record_that_is_a_directory_fails_its_load_and_its_deletion() {
        let record_directory = fixture::record_directory_factory("directory");
        let lock_record = fixture::lock_record_factory(&record_directory);
        let lock_state = fixture::lock_state_factory("rtx3080");
        fs::create_dir_all(record_directory.join("rtx3080.json").join("inner")).unwrap();

        let outcome = [
            lock_record.try_load_locks().map(|_| ()),
            lock_record.try_delete_lock(lock_state.lock_name()),
        ];

        assert!(matches!(outcome[0], Err(LockRecordError::Input { .. })));
        assert!(matches!(outcome[1], Err(LockRecordError::Output { .. })));
        fs::remove_dir_all(record_directory).unwrap();
    }

    #[test]
    fn a_record_that_is_no_document_is_an_error() {
        let record_directory = fixture::record_directory_factory("document");
        let lock_record = fixture::lock_record_factory(&record_directory);
        lock_record.try_lease_records().unwrap();
        fs::write(record_directory.join("rtx3080.json"), "[").unwrap();

        let outcome = [
            lock_record.try_load_lock("rtx3080").map(|_| ()),
            lock_record.try_load_locks().map(|_| ()),
        ];

        assert!(
            outcome
                .iter()
                .all(|outcome| matches!(outcome, Err(LockRecordError::Document { .. })))
        );
        fs::remove_dir_all(record_directory).unwrap();
    }
}
