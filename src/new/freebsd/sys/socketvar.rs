//! Header: `sys/socketvar.h`
//!
//! <https://github.com/freebsd/freebsd-src/blob/main/sys/sys/socketvar.h>

use crate::prelude::*;

s! {
    pub struct xsockbuf {
        pub sb_cc: u32,
        pub sb_hiwat: u32,
        pub sb_mbcnt: u32,
        _sb_spare0: Padding<u32>,
        _sb_spare1: Padding<u32>,
        pub sb_mbmax: u32,
        pub sb_lowat: i32,
        pub sb_timeo: i32,
        pub sb_flags: i16,
    }

    pub struct xsocket {
        pub xso_len: crate::ksize_t,
        pub xso_so: crate::kvaddr_t,
        pub so_pcb: crate::kvaddr_t,
        pub so_oobmark: u64,
        _so_spare64: Padding<[i64; 8]>,
        pub xso_protocol: i32,
        pub xso_family: i32,
        pub so_qlen: u32,
        pub so_incqlen: u32,
        pub so_qlimit: u32,
        pub so_pgid: crate::pid_t,
        pub so_uid: crate::uid_t,
        _so_spare32: Padding<[i32; 8]>,
        pub so_type: i16,
        pub so_options: i16,
        pub so_linger: i16,
        pub so_state: i16,
        pub so_timeo: i16,
        pub so_error: u16,
        pub so_rcv: crate::xsockbuf,
        pub so_snd: crate::xsockbuf,
    }
}
