//! Header: `net80211/ieee80211.h`
//!
//! <https://github.com/openbsd/src/blob/master/sys/net80211/ieee80211.h>

use crate::c_int;

pub const IEEE80211_ADDR_LEN: c_int = 6;
pub const IEEE80211_NWID_LEN: c_int = 32;
