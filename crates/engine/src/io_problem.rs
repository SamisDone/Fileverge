use std::io;

use crate::model::IoProblem;

/// Windows `ERROR_SHARING_VIOLATION` and `ERROR_LOCK_VIOLATION`.
const WINDOWS_IN_USE_CODES: [i32; 2] = [32, 33];

impl IoProblem {
    pub fn classify(error: &io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::PermissionDenied => Self::PermissionDenied,
            io::ErrorKind::NotFound => Self::NotFound,
            _ if cfg!(windows) && error.raw_os_error().is_some_and(|c| WINDOWS_IN_USE_CODES.contains(&c)) => {
                Self::InUse
            }
            _ => Self::Other,
        }
    }
}
