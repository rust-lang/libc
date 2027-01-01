use crate::prelude::*;

// calls/weirdtypes.h

pub type blksize_t = i64;
pub type nlink_t = u64;

// sysv/consts/o.h

pub const O_DIRECTORY: c_int = 0x00010000;
pub const O_NOFOLLOW: c_int = 0x00020000;
pub const O_DIRECT: c_int = 0x00004000;
pub const O_LARGEFILE: c_int = 0x00008000;
