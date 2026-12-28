use alloc::string::String;
use core::error;
use core::fmt;
use core::num::ParseIntError;
use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AddressError {
    AddressText { text: String },
    HexadecimalText { text: String, error: ParseIntError },
}

impl Layer for AddressError {
    type Layer = DomainLayer;
}

impl fmt::Display for AddressError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AddressText { text } => write!(
                formatter,
                "`{text}` is no PCI address of a device, which reads like `0000:03:00.0`."
            ),
            Self::HexadecimalText { text, error } => write!(
                formatter,
                "`{text}` is no PCI address of a device, a part is not hexadecimal, {error}."
            ),
        }
    }
}

impl error::Error for AddressError {}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn an_error_of_an_address_reads_as_a_sentence() {
        let parse_error = u8::from_str_radix("0g", 16).unwrap_err();
        let error = [
            AddressError::AddressText {
                text: String::from("03:00.0"),
            },
            AddressError::HexadecimalText {
                text: String::from("0000:0g:00.0"),
                error: parse_error,
            },
        ];

        let text = error.map(|error| error.to_string());

        assert_eq!(
            text,
            [
                "`03:00.0` is no PCI address of a device, which reads like `0000:03:00.0`.",
                "`0000:0g:00.0` is no PCI address of a device, a part is not hexadecimal, invalid digit found in string."
            ]
        );
    }
}
