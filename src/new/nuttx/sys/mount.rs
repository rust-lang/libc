//! Header: `sys/mount.h`
//!
//! <https://github.com/apache/nuttx/blob/4268617f28ad0ed7e900a081ea1b33c9347458b3/include/sys/mount.h>

use crate::prelude::*;

pub const MS_RDONLY: c_ulong = 0x0001;
pub const MS_NOSUID: c_ulong = 0x0002;
pub const MS_NODEV: c_ulong = 0x0004;
pub const MS_NOEXEC: c_ulong = 0x0008;
pub const MS_SYNCHRONOUS: c_ulong = 0x0010;
pub const MS_REMOUNT: c_ulong = 0x0020;
pub const MS_MANDLOCK: c_ulong = 0x0040;
pub const MS_DIRSYNC: c_ulong = 0x0080;
pub const MS_NOSYMFOLLOW: c_ulong = 0x0100;
pub const MS_NOATIME: c_ulong = 0x0400;

pub const MNT_FORCE: c_uint = 0x0001;
pub const MNT_DETACH: c_uint = 0x0002;
pub const MNT_EXPIRE: c_uint = 0x0004;
pub const UMOUNT_NOFOLLOW: c_uint = 0x0000;

extern "C" {
    pub fn mount(
        source: *const c_char,
        target: *const c_char,
        filesystemtype: *const c_char,
        mountflags: c_ulong,
        data: *const c_void,
    ) -> c_int;
    pub fn umount2(target: *const c_char, flags: c_uint) -> c_int;
}
