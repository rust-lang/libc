//! Header: `netinet/if_ether.h`
//!
//! <https://github.com/openbsd/src/blob/master/sys/netinet/if_ether.h>

use crate::{
    arphdr,
    c_int,
    c_uchar,
    c_uint,
    c_ulonglong,
    in_addr,
    RTF_PROTO1,
    RTF_PROTO3,
};
pub const ETHER_ADDR_LEN: c_int = 6;
pub const ETHER_TYPE_LEN: c_int = 2;
pub const ETHER_CRC_LEN: c_int = 4;
pub const ETHER_HDR_LEN: c_int = (ETHER_ADDR_LEN * 2) + ETHER_TYPE_LEN;
pub const ETHER_MIN_LEN: c_int = 64;
pub const ETHER_MAX_LEN: c_int = 1518;
/// Constants may change across releases. See the
/// [usage guidelines](crate#usage-guidelines) for details.
pub const ETHER_MAX_DIX_LEN: c_int = 1536;

pub const ETHER_VLAN_ENCAP_LEN: c_int = 4;

pub const ETHER_ALIGN: c_int = 2;

pub const ETHER_MAX_HARDMTU_LEN: c_int = 65435;

s2! {
    pub struct ether_addr {
        pub ether_addr_octet: [u8; ETHER_ADDR_LEN as usize],
    }

    pub struct ether_header {
        pub ether_dhost: [u8; ETHER_ADDR_LEN as usize],
        pub ether_shost: [u8; ETHER_ADDR_LEN as usize],
        pub ether_type: u16,
    }

    pub struct ether_vlan_header {
        pub evl_dhost: [c_uchar; ETHER_ADDR_LEN as usize],
        pub evl_shost: [c_uchar; ETHER_ADDR_LEN as usize],
        pub evl_encap_proto: u16,
        pub evl_tag: u16,
        pub evl_proto: u16,
    }
}

pub const EVL_VLID_MASK: c_int = 0xFFF;
pub const EVL_VLID_NULL: c_int = 0x000;
pub const EVL_VLID_MIN: c_int = 0x001;
/// Constants may change across releases. See the
/// [usage guidelines](crate#usage-guidelines) for details.
pub const EVL_VLID_MAX: c_int = 0xFFE;

/// Constants may change across releases. See the
/// [usage guidelines](crate#usage-guidelines) for details.
pub const EVL_PRIO_MAX: c_int = 7;
pub const EVL_PRIO_BITS: c_int = 13;

pub const EVL_ENCAPLEN: c_int = 4;

pub const ETH64_8021_RSVD_PREFIX: c_ulonglong = 0x0180c2000000;
pub const ETH64_8021_RSVD_MASK: c_ulonglong = 0xfffffffffff0;

pub const ETHERMTU: c_int = ETHER_MAX_LEN - ETHER_HDR_LEN - ETHER_CRC_LEN;
pub const ETHERMIN: c_int = ETHER_MIN_LEN - ETHER_HDR_LEN - ETHER_CRC_LEN;

pub const ETHER_CRC_POLY_LE: c_uint = 0xedb88320;
pub const ETHER_CRC_POLY_BE: c_uint = 0x04c11db6;

s! {
    pub struct ether_arp {
        pub ea_hdr: arphdr,
        pub arp_sha: [u8; ETHER_ADDR_LEN as usize],
        pub arp_spa: [u8; 4],
        pub arp_tha: [u8; ETHER_ADDR_LEN as usize],
        pub arp_tpa: [u8; 4],
    }

    pub struct sockaddr_inarp {
        pub sin_len: u8,
        pub sin_family: u8,
        pub sin_port: u16,
        pub sin_addr: in_addr,
        pub sin_srcaddr: in_addr,
        pub sin_tos: u16,
        pub sin_other: u16,
    }
}

pub const SIN_PROXY: c_int = 1;

pub const RTF_USETRAILERS: c_int = RTF_PROTO1;
pub const RTF_PERMANENT_ARP: c_int = RTF_PROTO3;
