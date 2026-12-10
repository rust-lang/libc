//! Definitions specific to QNX8's version of io_sock
//!
//! This module applies to:
//!
//! * `aarch64-unknown-qnx`
//! * `x86_64-pc-qnx`

use crate::prelude::*;

pub const SO_TS_PTP: c_int = 4;

/// Constants may change across releases. See the [usage guidelines](crate#usage-guidelines) for details.
pub const SO_TS_CLOCK_MAX: c_int = SO_TS_PTP;
