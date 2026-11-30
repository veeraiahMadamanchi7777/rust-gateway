use super::{keys::Keys, unavailable};
use crate::expected;
use async_trait::async_trait;
use gw_core::ports::{
    EntityKey, EntityKind, EntityStore, Expected, Record, Scope, StoreError, StoreResult,
};
use redis::aio::ConnectionManager;
use redis::Script;

/// Checks the version, writes, indexes and announces in one atomic step.
/// KEYS: record, index. ARGV: mode, expected version, body, key json, channel.
const PUT: &str = r"
local cur = redis.call('HGET', KEYS[1], 'v')
if ARGV[1] == 'absent' and cur then return {0, cur} end
if ARGV[1] == 'version' and cur ~= ARGV[2] then return {0, cur or ''} end
local v = redis.call('HINCRBY', KEYS[1], 'v', 1)
redis.call('HSET', KEYS[1], 'body', ARGV[3], 'key', ARGV[4])
redis.call('SADD', KEYS[2], KEYS[1])
redis.call('PUBLISH', ARGV[5], 'P' .. v .. '\n' .. ARGV[4])
return {1, tostring(v)}
";

/// KEYS: record, index. ARGV: key json, channel.
const DELETE: &str = r"
local n = redis.call('DEL', KEYS[1])
if n == 1 then
  redis.call('SREM', KEYS[2], KEYS[1])
  redis.call('PUBLISH', ARGV[2], 'D\n' .. ARGV[1])
end
return n
";

/// KEYS: index. Returns {key json, version, body} per record.
const LIST: &str = r"
local out = {}
for _, k in ipairs(redis.call('SMEMBERS', KEYS[1])) do
  local r = redis.call('HMGET', k, 'key', 'v', 'body')
  if r[1] and r[2] and r[3] then out[#out + 1] = r end
end
return out
";

/// Records as Redis hashes (`v`, `body`, `key`), with one set per org,
/// scope and kind for listing.
pub struct RedisEntityStore {
    conn: ConnectionManager,
    keys: Keys,
}

impl RedisEntityStore {
    pub(crate) fn new(conn: ConnectionManager, keys: Keys) -> Self {
        RedisEntityStore { conn, keys }
    }

    fn index_of(&self, key: &EntityKey) -> String {
        self.keys.index(&key.org, &key.scope, key.kind)
    }
}

fn invalid(error: impl std::fmt::Display) -> StoreError {
    StoreError::Invalid(format!("stored record: {error}"))
}

fn record(key: EntityKey, version: &str, body: &str) -> StoreResult<Record> {
    Ok(Record {
        key,
        version: version.parse().map_err(invalid)?,
        body: serde_json::from_str(body).map_err(invalid)?,
    })
}

fn mode(expected: Expected) -> (&'static str, u64) {
    match expected {
        Expected::Any => ("any", 0),
        Expected::Absent => ("absent", 0),
        Expected::Version(version) => ("version", version),
    }
}

#[async_trait]
impl EntityStore for RedisEntityStore {
    async fn get(&self, key: &EntityKey) -> StoreResult<Option<Record>> {
        let found: (Option<String>, Option<String>) = redis::cmd("HMGET")
            .arg(self.keys.entity(key))
            .arg(&["v", "body"])
            .query_async(&mut self.conn.clone())
            .await
            .map_err(unavailable)?;
        match found {
            (Some(version), Some(body)) => record(key.clone(), &version, &body).map(Some),
            _ => Ok(None),
        }
    }

    async fn list(&self, org: &str, scope: &Scope, kind: EntityKind) -> StoreResult<Vec<Record>> {
        let rows: Vec<(String, String, String)> = Script::new(LIST)
            .key(self.keys.index(org, scope, kind))
            .invoke_async(&mut self.conn.clone())
            .await
            .map_err(unavailable)?;
        let mut found = Vec::with_capacity(rows.len());
        for (key, version, body) in rows {
            let key = serde_json::from_str(&key).map_err(invalid)?;
            found.push(record(key, &version, &body)?);
        }
        found.sort_by(|a, b| a.key.name.cmp(&b.key.name));
        Ok(found)
    }

    async fn put(
        &self,
        key: &EntityKey,
        body: serde_json::Value,
        expected: Expected,
    ) -> StoreResult<u64> {
        let (mode, version) = mode(expected);
        let key_json = serde_json::to_string(key).map_err(invalid)?;
        let (written, stored): (u8, String) = Script::new(PUT)
            .key(self.keys.entity(key))
            .key(self.index_of(key))
            .arg(mode)
            .arg(version)
            .arg(body.to_string())
            .arg(key_json)
            .arg(self.keys.channel())
            .invoke_async(&mut self.conn.clone())
            .await
            .map_err(unavailable)?;
        let stored = stored.parse::<u64>().ok();
        if written == 1 {
            return stored.ok_or_else(|| invalid("no version returned"));
        }
        Err(expected::conflict(key, expected, stored))
    }

    async fn delete(&self, key: &EntityKey) -> StoreResult<bool> {
        let key_json = serde_json::to_string(key).map_err(invalid)?;
        let removed: u8 = Script::new(DELETE)
            .key(self.keys.entity(key))
            .key(self.index_of(key))
            .arg(key_json)
            .arg(self.keys.channel())
            .invoke_async(&mut self.conn.clone())
            .await
            .map_err(unavailable)?;
        Ok(removed == 1)
    }
}
