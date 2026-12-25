//! Header: `sys/mman.h`
//!
//! <https://github.com/apache/nuttx/blob/4268617f28ad0ed7e900a081ea1b33c9347458b3/include/sys/mman.h>

use crate::prelude::*;

pub const PROT_NONE: c_int = 0x0000;
pub const PROT_READ: c_int = 0x0001;
pub const PROT_WRITE: c_int = 0x0002;
pub const PROT_EXEC: c_int = 0x0004;

pub const MAP_SHARED: c_int = 0x0001;
pub const MAP_PRIVATE: c_int = 0x0002;
pub const MAP_TYPE: c_int = 0x0003;
pub const MAP_FIXED: c_int = 0x0004;
pub const MAP_FILE: c_int = 0x0008;
pub const MAP_ANONYMOUS: c_int = 0x0010;
pub const MAP_ANON: c_int = MAP_ANONYMOUS;
pub const MAP_GROWSDOWN: c_int = 0x0020;
pub const MAP_DENYWRITE: c_int = 0x0040;
pub const MAP_EXECUTABLE: c_int = 0x0080;
pub const MAP_LOCKED: c_int = 0x0100;
pub const MAP_NORESERVE: c_int = 0x0200;
pub const MAP_POPULATE: c_int = 0x0400;
pub const MAP_NONBLOCK: c_int = 0x0800;
pub const MAP_UNINITIALIZED: c_int = 0x4000000;
pub const MAP_XIP_STRICT: c_int = 0x8000000;

pub const MAP_FAILED: *mut c_void = !0 as *mut c_void;

pub const MS_ASYNC: c_int = 0x01;
pub const MS_SYNC: c_int = 0x02;
pub const MS_INVALIDATE: c_int = 0x04;

pub const MCL_CURRENT: c_int = 0x01;
pub const MCL_FUTURE: c_int = 0x02;

pub const POSIX_MADV_NORMAL: c_int = 0;
pub const POSIX_MADV_SEQUENTIAL: c_int = 1;
pub const POSIX_MADV_RANDOM: c_int = 2;
pub const POSIX_MADV_WILLNEED: c_int = 3;
pub const POSIX_MADV_DONTNEED: c_int = 4;

pub const MADV_NORMAL: c_int = 0;
pub const MADV_SEQUENTIAL: c_int = 1;
pub const MADV_RANDOM: c_int = 2;
pub const MADV_WILLNEED: c_int = 3;
pub const MADV_DONTNEED: c_int = 4;
pub const MADV_HUGEPAGE: c_int = 14;
pub const MADV_NOHUGEPAGE: c_int = 15;

pub const MFD_CLOEXEC: c_uint = 0x80000;
pub const MFD_ALLOW_SEALING: c_uint = 0x10000;
pub const MFD_HUGETLB: c_uint = 0x20000;

pub const MFD_HUGE_SHIFT: c_uint = 26;
pub const MFD_HUGE_MASK: c_uint = 63;
pub const MFD_HUGE_64KB: c_uint = 0x40000000;
pub const MFD_HUGE_512KB: c_uint = 0x4c000000;
pub const MFD_HUGE_1MB: c_uint = 0x50000000;
pub const MFD_HUGE_2MB: c_uint = 0x54000000;
pub const MFD_HUGE_8MB: c_uint = 0x5c000000;
pub const MFD_HUGE_16MB: c_uint = 0x60000000;
pub const MFD_HUGE_32MB: c_uint = 0x64000000;
pub const MFD_HUGE_256MB: c_uint = 0x70000000;
pub const MFD_HUGE_512MB: c_uint = 0x74000000;
pub const MFD_HUGE_1GB: c_uint = 0x78000000;
pub const MFD_HUGE_2GB: c_uint = 0x7c000000;
pub const MFD_HUGE_16GB: c_uint = 0x88000000;

extern "C" {
    pub fn mprotect(addr: *mut c_void, len: size_t, prot: c_int) -> c_int;
    pub fn msync(addr: *mut c_void, len: size_t, flags: c_int) -> c_int;
    pub fn posix_madvise(addr: *mut c_void, len: size_t, advice: c_int) -> c_int;
    pub fn memfd_create(name: *const c_char, flags: c_uint) -> c_int;
}
