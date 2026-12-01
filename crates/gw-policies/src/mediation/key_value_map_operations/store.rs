use super::record::{self, Entry};
use gw_core::ports::{EntityKey, Expected, StoreError, StoreResult};
use gw_core::Services;
use std::time::Duration;

/// One key value map, read through the cache and written with a version
/// check so concurrent writers do not lose each other's entries.
pub struct MapStore<'a> {
    pub services: &'a Services,
    pub key: EntityKey,
    pub ttl: Duration,
}

const WRITE_ATTEMPTS: usize = 5;

impl MapStore<'_> {
    fn cache_key(&self, entry: &str) -> String {
        gw_domain::kvm_cache::entry_key(&self.key, entry)
    }

    async fn cache(&self, entry: &str, values: &[String]) -> StoreResult<()> {
        let bytes = serde_json::to_vec(values).unwrap_or_default();
        let cache = &self.services.cache;
        cache.put(&self.cache_key(entry), bytes, self.ttl).await
    }

    /// The values of a key: from the cache, else from the store (and then
    /// cached for the expiry time).
    pub async fn get(&self, entry: &str) -> StoreResult<Option<Vec<String>>> {
        if let Some(bytes) = self.services.cache.get(&self.cache_key(entry)).await? {
            if let Ok(values) = serde_json::from_slice(&bytes) {
                return Ok(Some(values));
            }
        }
        let Some(stored) = self.services.entities.get(&self.key).await? else {
            return Ok(None);
        };
        let found = record::entries(&stored.body)
            .into_iter()
            .find(|e| e.name == entry);
        match found {
            Some(found) => {
                self.cache(entry, &found.values).await?;
                Ok(Some(found.values))
            }
            None => Ok(None),
        }
    }

    /// Whether the map's record exists.
    pub async fn exists(&self) -> StoreResult<bool> {
        Ok(self.services.entities.get(&self.key).await?.is_some())
    }

    /// Read the map, let `change` edit its entries, and write it back.
    /// `change` returns false when there is nothing to write.
    async fn update(&self, change: impl Fn(&mut Vec<Entry>) -> bool) -> StoreResult<()> {
        let mut last = Ok(());
        for _ in 0..WRITE_ATTEMPTS {
            let stored = self.services.entities.get(&self.key).await?;
            let mut entries = stored
                .as_ref()
                .map_or_else(Vec::new, |r| record::entries(&r.body));
            if !change(&mut entries) {
                return Ok(());
            }
            let expected = stored.map_or(Expected::Absent, |r| Expected::Version(r.version));
            let body = record::body(&self.key.name, &entries);
            last = match self.services.entities.put(&self.key, body, expected).await {
                Err(StoreError::Conflict {
                    key,
                    expected,
                    found,
                }) => Err(StoreError::Conflict {
                    key,
                    expected,
                    found,
                }),
                other => return other.map(|_| ()),
            };
        }
        last
    }

    /// Write entries. Without `overwrite` an existing key keeps its values.
    pub async fn put(&self, new: &[Entry], overwrite: bool) -> StoreResult<()> {
        self.update(|entries| {
            let mut changed = false;
            for entry in new {
                match entries.iter_mut().find(|e| e.name == entry.name) {
                    Some(existing) if overwrite => *existing = entry.clone(),
                    Some(_) => continue,
                    None => entries.push(entry.clone()),
                }
                changed = true;
            }
            changed
        })
        .await?;
        for entry in new {
            self.services
                .cache
                .remove(&self.cache_key(&entry.name))
                .await?;
            if let Some(values) = self.get(&entry.name).await? {
                self.cache(&entry.name, &values).await?;
            }
        }
        Ok(())
    }

    pub async fn delete(&self, entry: &str) -> StoreResult<()> {
        self.update(|entries| {
            let before = entries.len();
            entries.retain(|e| e.name != entry);
            entries.len() != before
        })
        .await?;
        self.services.cache.remove(&self.cache_key(entry)).await
    }
}
