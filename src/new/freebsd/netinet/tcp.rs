//! Header: `netinet/tcp.h`
//!
//! <https://github.com/freebsd/freebsd-src/blob/main/sys/netinet/tcp.h>

use crate::prelude::*;

/// Constants may change across releases. See the [usage guidelines](crate#usage-guidelines)
/// for details.
pub const TCP_CA_NAME_MAX: c_int = 16;

pub const TCP_LOG_ID_LEN: c_int = 64;
