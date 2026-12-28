use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::error;
use std::fmt;
use std::io;
use std::path::PathBuf;

#[derive(Debug)]
pub enum DeviceTreeError {
    DeviceAbsence {
        address_text: String,
    },
    GroupAbsence {
        address_text: String,
    },
    GroupBridge {
        address_text: String,
    },
    GroupMember {
        address_text: String,
    },
    Input {
        path: PathBuf,
        error: io::Error,
    },
    Output {
        path: PathBuf,
        error: io::Error,
    },
    BindingDeadline {
        path: PathBuf,
    },
    ProgramStart {
        error: io::Error,
    },
    ProgramCompletion {
        command_text: String,
        status: String,
    },
    Restoration {
        error: Box<DeviceTreeError>,
        restoration_errors: Vec<DeviceTreeError>,
    },
}

impl Layer for DeviceTreeError {
    type Layer = InfrastructureLayer;
}

impl fmt::Display for DeviceTreeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DeviceAbsence { address_text } => {
                write!(formatter, "there is no PCI device {address_text}")
            }
            Self::GroupAbsence { address_text } => write!(
                formatter,
                "{address_text} has no IOMMU group, so the IOMMU is off and nothing is passed through"
            ),
            Self::GroupBridge { address_text } => write!(
                formatter,
                "the IOMMU group contains the bridge {address_text}, so it is never passed through"
            ),
            Self::GroupMember { address_text } => write!(
                formatter,
                "the IOMMU group contains {address_text} of another card, so it is never passed through"
            ),
            Self::Input { path, error } => {
                write!(formatter, "{} could not be read, {error}", path.display())
            }
            Self::Output { path, error } => {
                write!(
                    formatter,
                    "{} could not be written, {error}",
                    path.display()
                )
            }
            Self::BindingDeadline { path } => write!(
                formatter,
                "{} did not change within the deadline of the binding",
                path.display()
            ),
            Self::ProgramStart { error } => {
                write!(formatter, "a program could not be started, {error}")
            }
            Self::ProgramCompletion {
                command_text,
                status,
            } => write!(formatter, "{command_text} ended with {status}"),
            Self::Restoration {
                error,
                restoration_errors,
            } => {
                let restoration_texts = Vec::from_iter(
                    restoration_errors.iter().map(DeviceTreeError::to_string),
                );
                write!(
                    formatter,
                    "{error}, and the GPU was not restored, {}",
                    restoration_texts.join(", ")
                )
            }
        }
    }
}

impl error::Error for DeviceTreeError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_error_of_the_tree_reads_as_a_phrase() {
        let address_text = String::from("0000:03:00.0");
        let path = PathBuf::from("/sys/bus/pci/drivers/vfio-pci/bind");
        let error = [
            DeviceTreeError::DeviceAbsence {
                address_text: address_text.clone(),
            },
            DeviceTreeError::GroupAbsence {
                address_text: address_text.clone(),
            },
            DeviceTreeError::GroupBridge {
                address_text: address_text.clone(),
            },
            DeviceTreeError::GroupMember { address_text },
            DeviceTreeError::Input {
                path: path.clone(),
                error: io::Error::from(io::ErrorKind::PermissionDenied),
            },
            DeviceTreeError::Output {
                path: path.clone(),
                error: io::Error::from(io::ErrorKind::PermissionDenied),
            },
            DeviceTreeError::BindingDeadline { path },
            DeviceTreeError::ProgramStart {
                error: io::Error::from(io::ErrorKind::PermissionDenied),
            },
            DeviceTreeError::ProgramCompletion {
                command_text: String::from("nvidia-smi -pm 0"),
                status: String::from("exit status: 1"),
            },
            DeviceTreeError::Restoration {
                error: Box::new(DeviceTreeError::ProgramCompletion {
                    command_text: String::from("nvidia-smi drain -m 1"),
                    status: String::from("exit status: 3"),
                }),
                restoration_errors: vec![DeviceTreeError::ProgramCompletion {
                    command_text: String::from("nvidia-smi drain -m 0"),
                    status: String::from("exit status: 4"),
                }],
            },
        ];

        let text = error.map(|error| error.to_string());

        assert_eq!(
            text,
            [
                "there is no PCI device 0000:03:00.0",
                "0000:03:00.0 has no IOMMU group, so the IOMMU is off and nothing is passed through",
                "the IOMMU group contains the bridge 0000:03:00.0, so it is never passed through",
                "the IOMMU group contains 0000:03:00.0 of another card, so it is never passed through",
                "/sys/bus/pci/drivers/vfio-pci/bind could not be read, permission denied",
                "/sys/bus/pci/drivers/vfio-pci/bind could not be written, permission denied",
                "/sys/bus/pci/drivers/vfio-pci/bind did not change within the deadline of the binding",
                "a program could not be started, permission denied",
                "nvidia-smi -pm 0 ended with exit status: 1",
                "nvidia-smi drain -m 1 ended with exit status: 3, and the GPU was not restored, nvidia-smi drain -m 0 ended with exit status: 4",
            ]
        );
    }
}
