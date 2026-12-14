//! Kellos (`target_os = "kellos"`, e.g. `x86_64-unknown-kellos`).
//!
//! Kellos is an x86_64 kernel whose native system call ABI is, in its version 1,
//! the Linux x86_64 one, and whose C library is a musl fork (the Kellos libc): the
//! C types, constants and functions programs use are Linux's with musl's userland
//! ABI. So for now this module compiles the `linux_like` definitions inside itself
//! and re-exports them (`target_env = "musl"`). Kellos-specific definitions go here,
//! next to that re-export (local items take precedence over the glob), as the Kellos
//! ABI diverges from Linux's.

use crate::prelude::*;

// The Kellos ABI (Kellos's docs/abi.md): kellos_abi_info(2), a Kellos-only system
// call, and its structure, as the Kellos libc's <kellos/abi.h> declares them.
s! {
    pub struct kellos_abi_info {
        pub size: u32,
        pub abi_version: u32,
        pub abi_min: u32,
        pub abi_max: u32,
        pub personality: u32,
        pub cpus: u32,
        pub features: u64,
        pub release: [c_char; 32],
        pub build_id: [c_char; 64],
    }
}

pub const KELLOS_PERSONALITY_LINUX: u32 = 0;
pub const KELLOS_PERSONALITY_KELLOS: u32 = 1;
pub const KELLOS_FEATURE_LINUX_ABI: u64 = 1 << 0;
pub const KELLOS_FEATURE_FRAMEBUFFER: u64 = 1 << 1;
pub const KELLOS_FEATURE_NVIDIA_GPU: u64 = 1 << 2;
pub const KELLOS_FEATURE_IOMMU: u64 = 1 << 3;
pub const KELLOS_FEATURE_SOUND: u64 = 1 << 4;
pub const KELLOS_FEATURE_SWAP: u64 = 1 << 5;

// Kellos system call numbers: GENERATED from the Kellos syscall table
// (src/abi/kellos.tbl) by port-libc.py, which emits only the numbers that are not
// Linux's: the Kellos-only calls (1024 and up). Every number below 1024 is the Linux
// x86_64 one for the same call, so those SYS_* come from linux_like; Linux calls Kellos
// lacks give ENOSYS. If Kellos ever gives a shared call another number, it is defined
// here and the linux_like one is gated off for Kellos.
pub const SYS_create_module: c_long = 174;
pub const SYS_get_kernel_syms: c_long = 177;
pub const SYS_query_module: c_long = 178;
pub const SYS_cachestat: c_long = 451;
pub const SYS_kellos_abi_info: c_long = 1024;

extern "C" {
    pub fn kellos_abi_info(buf: *mut kellos_abi_info, len: size_t) -> c_int;
}

#[path = "../linux_like/mod.rs"]
mod linux_like;

pub use self::linux_like::*;
