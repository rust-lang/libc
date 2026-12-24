#![cfg(any(
    target_os = "android",
    target_os = "cygwin",
    target_os = "hurd",
    target_os = "linux",
))]

use libc::{
    c_int,
    size_t,
};

extern "C" {
    fn cpu_alloc_size_ffi(count: c_int) -> size_t;
}

#[test]
fn test_cpu_alloc_size() {
    for count in 0..=1024 {
        let expected = unsafe { cpu_alloc_size_ffi(count) };
        let actual = unsafe { libc::CPU_ALLOC_SIZE(count) };
        assert_eq!(actual, expected, "count = {count}");
    }
}
