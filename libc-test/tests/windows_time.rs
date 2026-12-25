//! Ensures Windows `time`-related routines align with `libc`'s interface. By
//! default, both MSVC and GNU (under `mingw`) expose 64-bit symbols, but in
//! stable we need to cope with a 32-bit `time-t`, so the routines should link
//! to their 32-bit variants.

#![cfg(windows)]

/// Ensures a 64-bit write is performed on values that should always be 64 bits,
/// and that a corresponding 32-bit write is performed on values that should be
/// 32 bits. This basically makes sure `time_t`'s bit-width aligns with those of
/// functions that expect it as a parameter.
#[test]
fn test_bitwidth_store() {
    if cfg!(all(
        target_arch = "x86",
        target_env = "gnu",
        not(gnu_time_bits64),
    )) {
        assert_eq!(size_of::<libc::time_t>(), 4);
    } else {
        assert_eq!(size_of::<libc::time_t>(), 8);
    }

    let mut time_values: [libc::time_t; 2] = [123, 456];
    let ptr = time_values.as_mut_ptr();

    unsafe { libc::time(ptr) };

    // Succeeds if the first array value is written. Fails if both elements are
    // overwritten. That would imply:
    // - We are linking a `time()` that expects a 64-bit `time_t`.
    // - We are exposing and using here a 32-bit `time_t`.
    assert_ne!(time_values[0], 123);
    assert_eq!(time_values[1], 456);
}

#[test]
fn test_mktime() {
    for year in [2024, 2040] {
        let mut tm = libc::tm {
            tm_year: year - 1900,
            tm_mon: 0,
            tm_mday: 1,
            tm_hour: 12,
            tm_min: 0,
            tm_sec: 0,
            tm_wday: 0,
            tm_yday: 0,
            tm_isdst: -1,
        };

        let time = unsafe { libc::mktime(&mut tm) };
        if year == 2040 && size_of::<libc::time_t>() == 4 {
            assert_eq!(time, -1);
        } else {
            assert_eq!(unsafe { libc::localtime_s(&mut tm, &time) }, 0);
            assert_eq!(tm.tm_year, year - 1900);
        }
    }
}
