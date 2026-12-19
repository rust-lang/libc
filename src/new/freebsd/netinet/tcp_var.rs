//! Header: `netinet/tcp_var.h`
//!
//! <https://github.com/freebsd/freebsd-src/blob/main/sys/netinet/tcp_var.h>

use crate::prelude::*;

s_no_extra_traits! {
    #[cfg(not(any(freebsd10, freebsd11)))]
    #[repr(align(8))]
    pub struct xtcpcb {
        pub xt_len: crate::ksize_t,
        pub xt_inp: crate::xinpcb,
        pub xt_stack: [c_char; crate::TCP_FUNCTION_NAME_LEN_MAX as usize],
        pub xt_logid: [c_char; crate::TCP_LOG_ID_LEN as usize],
        pub xt_cc: [c_char; crate::TCP_CA_NAME_MAX as usize],
        _spare64: Padding<[i64; 6]>,
        pub t_state: i32,
        pub t_flags: u32,
        pub t_sndzerowin: i32,
        pub t_sndrexmitpack: i32,
        pub t_rcvoopack: i32,
        pub t_rcvtime: i32,
        pub tt_rexmt: i32,
        pub tt_persist: i32,
        pub tt_keep: i32,
        pub tt_2msl: i32,
        pub tt_delack: i32,
        pub t_logstate: i32,
        pub t_snd_cwnd: u32,
        pub t_snd_ssthresh: u32,
        pub t_maxseg: u32,
        pub t_rcv_wnd: u32,
        pub t_snd_wnd: u32,
        pub xt_ecn: u32,
        _spare32: Padding<[i32; 26]>,
    }
}

pub const TCPCTL_PCBLIST: c_int = 11;
