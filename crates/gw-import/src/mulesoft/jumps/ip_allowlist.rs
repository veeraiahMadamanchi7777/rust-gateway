//! MuleSoft `ip-allowlist` to AccessControl: only the listed addresses
//! and ranges get through; the others are refused with 403, as MuleSoft
//! does.

use super::ip;
use crate::prelude::*;

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    ip::access_control(cfg, out, true)
}
