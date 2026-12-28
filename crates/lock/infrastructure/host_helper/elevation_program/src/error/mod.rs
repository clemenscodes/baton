use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::error;
use std::fmt;
use std::io;

#[derive(Debug)]
pub enum HostHelperError {
    ProgramStart {
        error: io::Error,
    },
    Request {
        request_name: String,
        status: String,
    },
}

impl Layer for HostHelperError {
    type Layer = InfrastructureLayer;
}

impl fmt::Display for HostHelperError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ProgramStart { error } => write!(
                formatter,
                "the elevation program could not be started, {error}"
            ),
            Self::Request {
                request_name,
                status,
            } => write!(formatter, "the request {request_name} ended with {status}"),
        }
    }
}

impl error::Error for HostHelperError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_error_of_the_helper_reads_as_a_phrase() {
        let error = [
            HostHelperError::ProgramStart {
                error: io::Error::from(io::ErrorKind::PermissionDenied),
            },
            HostHelperError::Request {
                request_name: String::from("acquire"),
                status: String::from("exit status: 1"),
            },
        ];

        let text = error.map(|error| error.to_string());

        assert_eq!(
            text,
            [
                "the elevation program could not be started, permission denied",
                "the request acquire ended with exit status: 1",
            ]
        );
    }
}
