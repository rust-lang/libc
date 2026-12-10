//! Definitions specific to QNX7.1's version of io_sock
//!
//! This module applies to:
//!
//! * `aarch64-unknown-nto-qnx710_iosock`
//! * `x86_64-pc-nto-qnx710_iosock`

use crate::prelude::*;

/// Constants may change across releases. See the [usage guidelines](crate#usage-guidelines) for details.
pub const SO_TS_CLOCK_MAX: c_int = crate::SO_TS_MONOTONIC;
