//! Header: `netinet/in_pcb.h`
//!
//! <https://github.com/freebsd/freebsd-src/blob/main/sys/netinet/in_pcb.h>

#[cfg(not(any(freebsd10, freebsd11)))]
use crate::prelude::*;

s_no_extra_traits! {
    #[cfg(not(any(freebsd10, freebsd11)))]
    #[repr(align(8))]
    pub struct xinpcb {
        pub xi_len: crate::ksize_t,
        pub xi_socket: crate::xsocket,
        pub inp_inc: crate::in_conninfo,
        pub inp_gencnt: u64,
        _inp_spare64: Padding<[i64; 5]>,
        pub inp_flow: u32,
        pub inp_flowid: u32,
        pub inp_flowtype: u32,
        pub inp_flags: i32,
        pub inp_flags2: i32,
        _inp_unused: Padding<u32>,
        pub in6p_cksum: i32,
        _inp_spare32: Padding<[i32; 4]>,
        pub in6p_hops: u16,
        pub inp_ip_tos: u8,
        _pad8: Padding<i8>,
        pub inp_vflag: u8,
        pub inp_ip_ttl: u8,
        pub inp_ip_p: u8,
        pub inp_ip_minttl: u8,
        _inp_spare8: Padding<[i8; 4]>,
    }
}

pub const INP_IPV4: u8 = 0x1;
pub const INP_IPV6: u8 = 0x2;
pub const INP_IPV6PROTO: u8 = 0x4;
