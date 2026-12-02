//! MuleSoft `ip-blocklist` to AccessControl: the listed addresses and
//! ranges are refused with 403, as MuleSoft does; the others get through.

use super::ip;
use crate::prelude::*;

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    ip::access_control(cfg, out, false)
}
