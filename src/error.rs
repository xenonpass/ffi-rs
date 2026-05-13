use std::fmt;
use std::os::raw::c_int;

use crate::ffi;

// error codes
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButaneError {
    // mem alloc or mlock-protected buffer failed
    OutOfMemory,
    // invalid param passed to the engine
    InvalidParam,
    // mlock failed, system refused to lock pages
    MlockFailed,
    // auth tag mismatch during decryption
    AuthFailed,
    // context allocation returned null
    InitFailed,
    // if no idea what the code is
    Unknown(c_int),
}

impl ButaneError {
    // c result -> rust result
    pub(crate) fn from_code(code: c_int) -> Result<(), Self> {
        match code {
            ffi::BUTANE_OK => Ok(()),
            ffi::BUTANE_ERR_NOMEM => Err(Self::OutOfMemory),
            ffi::BUTANE_ERR_PARAM => Err(Self::InvalidParam),
            ffi::BUTANE_ERR_MLOCK => Err(Self::MlockFailed),
            ffi::BUTANE_ERR_AUTH => Err(Self::AuthFailed),
            other => Err(Self::Unknown(other)),
        }
    }
}

impl fmt::Display for ButaneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfMemory => write!(f, "butane: memory allocation failed"),
            Self::InvalidParam => write!(f, "butane: invalid parameter"),
            Self::MlockFailed => write!(f, "butane: mlock failed"),
            Self::AuthFailed => write!(f, "butane: authentication failed"),
            Self::InitFailed => write!(f, "butane: context initialization returned null"),
            Self::Unknown(code) => write!(f, "butane: unknown error (code {})", code),
        }
    }
}

impl std::error::Error for ButaneError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_code_ok() {
        assert!(ButaneError::from_code(ffi::BUTANE_OK).is_ok());
    }

    #[test]
    fn from_code_maps_all_known_errors() {
        assert_eq!(
            ButaneError::from_code(ffi::BUTANE_ERR_NOMEM),
            Err(ButaneError::OutOfMemory)
        );
        assert_eq!(
            ButaneError::from_code(ffi::BUTANE_ERR_PARAM),
            Err(ButaneError::InvalidParam)
        );
        assert_eq!(
            ButaneError::from_code(ffi::BUTANE_ERR_MLOCK),
            Err(ButaneError::MlockFailed)
        );
        assert_eq!(
            ButaneError::from_code(ffi::BUTANE_ERR_AUTH),
            Err(ButaneError::AuthFailed)
        );
    }

    #[test]
    fn from_code_unknown() {
        assert_eq!(
            ButaneError::from_code(-99),
            Err(ButaneError::Unknown(-99))
        );
    }

    #[test]
    fn display_formatting() {
        assert_eq!(
            format!("{}", ButaneError::AuthFailed),
            "butane: authentication failed"
        );
    }
}
