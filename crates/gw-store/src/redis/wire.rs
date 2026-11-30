//! How a change travels over pub/sub. The put and delete scripts build
//! these messages inside Redis: `P<version>\n<key json>` for a put and
//! `D\n<key json>` for a delete.

use gw_core::ports::{Change, EntityKey};

/// Reads a message. One that cannot be read means something was missed,
/// so the subscriber is told to reload.
pub(crate) fn decode(payload: &[u8]) -> Change {
    parse(payload).unwrap_or(Change::Resync)
}

fn parse(payload: &[u8]) -> Option<Change> {
    let text = std::str::from_utf8(payload).ok()?;
    let (head, key) = text.split_once('\n')?;
    let key: EntityKey = serde_json::from_str(key).ok()?;
    if head == "D" {
        return Some(Change::Delete { key });
    }
    let version = head.strip_prefix('P')?.parse().ok()?;
    Some(Change::Put { key, version })
}
