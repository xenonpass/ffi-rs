// raw c bindings
pub mod ffi;

// error types
mod error;
pub use error::ButaneError;

// raii wrapper
mod safe;
pub use safe::{Argon2Params, Butane, CipherMode, EncryptedData};
