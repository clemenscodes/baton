use alloc::string::String;
use core::error;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum NameError {
    LockName { text: String },
    ApplicationName { text: String },
}

impl Layer for NameError {
    type Layer = DomainLayer;
}

impl fmt::Display for NameError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LockName { text } => write!(
                formatter,
                "`{text}` is no name of a lock, which contains only letters, digits, `_` and `-`, never begins with `-` and is never `host`."
            ),
            Self::ApplicationName { text } => write!(
                formatter,
                "`{text}` is no name of an application, which contains only letters, digits, `_` and `-` and never begins with `-`."
            ),
        }
    }
}

impl error::Error for NameError {}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn an_error_of_a_name_reads_as_a_sentence() {
        let error = [
            NameError::LockName {
                text: String::from("--help"),
            },
            NameError::ApplicationName {
                text: String::from("a b"),
            },
        ];

        let text = error.map(|error| error.to_string());

        assert_eq!(
            text,
            [
                "`--help` is no name of a lock, which contains only letters, digits, `_` and `-`, never begins with `-` and is never `host`.",
                "`a b` is no name of an application, which contains only letters, digits, `_` and `-` and never begins with `-`."
            ]
        );
    }
}
