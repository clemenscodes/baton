use domain_driven_design_application::layer::{Layer, PresentationLayer};
use lock_application::RequestError;
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum CommandLineError<AdministrationError> {
    Request { error: RequestError },
    Administration { error: AdministrationError },
}

impl<AdministrationError> Layer for CommandLineError<AdministrationError> {
    type Layer = PresentationLayer;
}

impl<AdministrationError: fmt::Display> fmt::Display for CommandLineError<AdministrationError> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Request { error } => write!(formatter, "{error}"),
            Self::Administration { error } => write!(formatter, "{error}"),
        }
    }
}

impl<AdministrationError: error::Error> error::Error for CommandLineError<AdministrationError> {}

impl<AdministrationError> From<RequestError> for CommandLineError<AdministrationError> {
    fn from(error: RequestError) -> Self {
        Self::Request { error }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lock_application::enclosure::Enclosure;

    #[test]
    fn an_error_of_the_command_line_reads_as_the_error_it_contains() {
        let lock_text = String::from("rtx3080");
        let request_error = Enclosure::try_from((lock_text, String::from("03:00.0"))).unwrap_err();
        let error: [CommandLineError<&str>; 2] = [
            CommandLineError::from(request_error),
            CommandLineError::Administration { error: "it broke" },
        ];

        let text = error.map(|error| error.to_string());

        assert!(text[0].starts_with("`03:00.0` is no PCI address"));
        assert_eq!(text[1], "it broke");
    }
}
