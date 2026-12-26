//! Compare libc's SUN_LEN function against the actual C macro, for various inputs.

#![cfg(all(
    target_os = "linux",
    any(target_env = "gnu", target_env = "musl"),
    not(target_arch = "wasm32"),
))]

use libc::{
    c_char,
    size_t,
    sockaddr_un,
};

extern "C" {
    fn sun_len_ffi(s: *const sockaddr_un) -> size_t;
}

#[test]
fn test_sun_len() {
    let mut s: sockaddr_un = unsafe { core::mem::zeroed() };
    for len in 0..s.sun_path.len() {
        let expected = unsafe { sun_len_ffi(&s) };
        let actual = unsafe { libc::SUN_LEN(s) };
        assert_eq!(actual, expected, "path length = {len}");
        s.sun_path[len] = b'a' as c_char;
    }
}
