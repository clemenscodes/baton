#![no_std]

extern crate alloc;

mod application_name;
mod error;
mod lock_name;

pub use application_name::ApplicationName;
pub use error::NameError;
pub use lock_name::LockName;
