//! Header: `sys/select.h`
//!
//! <https://github.com/openbsd/src/blob/master/sys/sys/select.h>

use crate::c_int;

pub const NBBY: c_int = 8;

pub const fn howmany(x: c_int, y: c_int) -> c_int {
    x.wrapping_add(y - 1) / y
}
