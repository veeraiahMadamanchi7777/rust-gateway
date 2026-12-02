//! What a change of each record kind feeds on an instance.

use gw_core::ports::{EntityKind, Feeds};

#[test]
fn each_kind_feeds_one_thing() {
    assert_eq!(EntityKind::Deployment.feeds(), Feeds::Snapshot);
    assert_eq!(EntityKind::ProxyRevision.feeds(), Feeds::SnapshotBundle);
    assert_eq!(EntityKind::Credential.feeds(), Feeds::ConsumerCache);
    assert_eq!(EntityKind::KeyValueMap.feeds(), Feeds::KvmCache);
    assert_eq!(EntityKind::AccessToken.feeds(), Feeds::Nothing);
}
