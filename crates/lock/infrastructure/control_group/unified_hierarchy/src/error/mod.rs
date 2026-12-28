use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::error;
use std::fmt;
use std::io;
use std::path::PathBuf;

#[derive(Debug)]
pub enum ControlGroupError {
    Group { path: PathBuf, error: io::Error },
}

impl Layer for ControlGroupError {
    type Layer = InfrastructureLayer;
}

impl fmt::Display for ControlGroupError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Group { path, error } => write!(formatter, "{} failed, {error}", path.display()),
        }
    }
}

impl error::Error for ControlGroupError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_of_a_group_reads_as_a_phrase() {
        let error = ControlGroupError::Group {
            path: PathBuf::from("/sys/fs/cgroup/baton"),
            error: io::Error::from(io::ErrorKind::PermissionDenied),
        };

        let text = error.to_string();

        assert_eq!(text, "/sys/fs/cgroup/baton failed, permission denied");
    }
}
