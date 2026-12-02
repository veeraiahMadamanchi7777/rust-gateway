//! The safety net behind the change feed: a periodic look at the
//! versions of the records the snapshot is built from. A record whose
//! version differs from what the feed announced (a message lost between
//! the store and this instance) is reported as the change that was
//! missed, so the instance reloads just that record.

use async_trait::async_trait;
use gw_core::ports::{Change, ChangeStream, EntityKey, EntityKind, EntityStore, Feeds, Scope};
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::Duration;
use tokio::time::Instant;

/// Where each kind that feeds the snapshot (`Feeds::Snapshot`) is
/// listed: at the organization or in each environment.
const ORG_KINDS: [EntityKind; 3] = [
    EntityKind::Environment,
    EntityKind::EnvGroup,
    EntityKind::EnvGroupAttachment,
];
const ENV_KINDS: [EntityKind; 5] = [
    EntityKind::Deployment,
    EntityKind::FlowHook,
    EntityKind::TargetServer,
    EntityKind::Reference,
    EntityKind::Keystore,
];

type Versions = HashMap<EntityKey, u64>;

/// A change stream that also yields the changes the feed never sent.
pub struct VersionCheck {
    feed: Box<dyn ChangeStream>,
    entities: Arc<dyn EntityStore>,
    org: String,
    every: Duration,
    next_check: Instant,
    known: Option<Versions>,
    found: VecDeque<Change>,
}

impl VersionCheck {
    /// Follow `feed`, checking the store every `every`.
    pub fn new(
        feed: Box<dyn ChangeStream>,
        entities: Arc<dyn EntityStore>,
        org: &str,
        every: Duration,
    ) -> Self {
        VersionCheck {
            feed,
            entities,
            org: org.to_string(),
            every,
            next_check: Instant::now() + every,
            known: None,
            found: VecDeque::new(),
        }
    }

    /// Compare the store with what is known and queue what differs.
    async fn check(&mut self) {
        self.next_check = Instant::now() + self.every;
        // A store that cannot be read now is checked again next time.
        let Some(current) = versions(self.entities.as_ref(), &self.org).await else {
            return;
        };
        if let Some(known) = &self.known {
            for (key, version) in &current {
                if known.get(key) != Some(version) {
                    let (key, version) = (key.clone(), *version);
                    self.found.push_back(Change::Put { key, version });
                }
            }
            let gone = known.keys().filter(|key| !current.contains_key(*key));
            let gone = gone.map(|key| Change::Delete { key: key.clone() });
            self.found.extend(gone);
        }
        self.known = Some(current);
    }

    /// Keep what is known in step with what the feed announces.
    fn note(&mut self, change: &Change) {
        match (change, &mut self.known) {
            (Change::Put { key, version }, Some(known)) if watched(key) => {
                known.insert(key.clone(), *version);
            }
            (Change::Delete { key }, Some(known)) => {
                known.remove(key);
            }
            // The subscriber reloads everything; learn the versions afresh.
            (Change::Resync, _) => self.known = None,
            _ => {}
        }
    }
}

/// The version of every checked record in the store.
async fn versions(entities: &dyn EntityStore, org: &str) -> Option<Versions> {
    let mut versions = Versions::new();
    let mut scopes = vec![(Scope::Organization, &ORG_KINDS[..])];
    let envs = entities.list(org, &Scope::Organization, EntityKind::Environment);
    for env in envs.await.ok()? {
        scopes.push((Scope::Environment(env.key.name), &ENV_KINDS[..]));
    }
    for (scope, kinds) in scopes {
        for kind in kinds {
            let records = entities.list(org, &scope, *kind).await.ok()?;
            versions.extend(records.into_iter().map(|r| (r.key, r.version)));
        }
    }
    Some(versions)
}

fn watched(key: &EntityKey) -> bool {
    key.kind.feeds() == Feeds::Snapshot
}

#[async_trait]
impl ChangeStream for VersionCheck {
    async fn next(&mut self) -> Option<Change> {
        loop {
            if let Some(found) = self.found.pop_front() {
                return Some(found);
            }
            tokio::select! {
                change = self.feed.next() => {
                    let change = change?;
                    self.note(&change);
                    return Some(change);
                }
                _ = tokio::time::sleep_until(self.next_check) => self.check().await,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_listed_kinds_are_the_ones_that_feed_the_snapshot() {
        let listed = ORG_KINDS.iter().chain(ENV_KINDS.iter());
        assert!(listed.clone().all(|kind| kind.feeds() == Feeds::Snapshot));
        assert_eq!(listed.count(), 8);
    }
}
