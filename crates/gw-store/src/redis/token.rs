use super::{keys::Keys, unavailable, unix_millis};
use crate::token_purge::purge_at;
use async_trait::async_trait;
use gw_core::ports::{Clock, StoreResult, TokenEntry, TokenFilter, TokenKind, TokenStore};
use redis::aio::ConnectionManager;
use redis::Script;
use std::sync::Arc;
use std::time::Duration;

/// Writes a token and files it under its app and end user sets. A set
/// lives as long as its longest-lived member.
/// KEYS: record, index sets. ARGV: value, ttl ms (0: never), name.
const PUT: &str = r"
local ttl = tonumber(ARGV[2])
if ttl > 0 then redis.call('SET', KEYS[1], ARGV[1], 'PX', ttl)
else redis.call('SET', KEYS[1], ARGV[1]) end
for i = 2, #KEYS do
  local existed = redis.call('EXISTS', KEYS[i])
  local left = redis.call('PTTL', KEYS[i])
  redis.call('SADD', KEYS[i], ARGV[3])
  if ttl <= 0 then redis.call('PERSIST', KEYS[i])
  elseif existed == 0 or (left >= 0 and left < ttl) then redis.call('PEXPIRE', KEYS[i], ttl) end
end
return 1
";

/// OAuth tokens shared by every instance. Each value is stored behind
/// eight bytes giving its purge time (ms by the `Clock` port, 0: never),
/// like the cache; Redis's own expiry frees the key as well. Tokens are
/// listed through one set per app and one per end user.
pub struct RedisTokenStore {
    conn: ConnectionManager,
    keys: Keys,
    clock: Arc<dyn Clock>,
    purge: Duration,
}

impl RedisTokenStore {
    pub(crate) fn new(
        conn: ConnectionManager,
        keys: Keys,
        clock: Arc<dyn Clock>,
        purge: Duration,
    ) -> Self {
        RedisTokenStore {
            conn,
            keys,
            clock,
            purge,
        }
    }

    fn key(&self, org: &str, kind: TokenKind, name: &str) -> String {
        self.keys.token(org, kind.as_str(), name)
    }

    /// The body, if `stored` is a value that is not yet purged.
    fn live(&self, stored: Option<Vec<u8>>) -> Option<Vec<u8>> {
        let stored = stored?;
        let (until, body) = stored.split_first_chunk::<8>()?;
        let until = u64::from_be_bytes(*until);
        let alive = until == 0 || until > unix_millis(self.clock.now());
        alive.then(|| body.to_vec())
    }

    async fn query<T: redis::FromRedisValue>(&self, cmd: &mut redis::Cmd) -> StoreResult<T> {
        cmd.query_async(&mut self.conn.clone())
            .await
            .map_err(unavailable)
    }
}

#[async_trait]
impl TokenStore for RedisTokenStore {
    async fn put(
        &self,
        org: &str,
        kind: TokenKind,
        name: &str,
        entry: TokenEntry,
    ) -> StoreResult<()> {
        let key = self.key(org, kind, name);
        let until = purge_at(&entry, self.purge);
        let left = until.map(|until| until.duration_since(self.clock.now()).unwrap_or_default());
        if left == Some(Duration::ZERO) {
            return self.query(redis::cmd("DEL").arg(&key)).await;
        }
        let mut value = until.map_or(0, unix_millis).to_be_bytes().to_vec();
        value.extend(&entry.body);
        let ttl = left.map_or(0, |left| left.as_millis().max(1) as u64);
        let kind = kind.as_str();
        let script = Script::new(PUT);
        let mut call = script.key(&key);
        let owners = [("app", &entry.app_id), ("user", &entry.end_user)];
        for (by, owner) in owners.into_iter().filter(|(_, owner)| !owner.is_empty()) {
            call.key(self.keys.token_index(org, kind, by, owner));
        }
        call.arg(value).arg(ttl).arg(name);
        call.invoke_async::<()>(&mut self.conn.clone())
            .await
            .map_err(unavailable)
    }

    async fn get(&self, org: &str, kind: TokenKind, name: &str) -> StoreResult<Option<Vec<u8>>> {
        let stored = self
            .query(redis::cmd("GET").arg(self.key(org, kind, name)))
            .await?;
        Ok(self.live(stored))
    }

    async fn delete(&self, org: &str, kind: TokenKind, name: &str) -> StoreResult<bool> {
        let key = self.key(org, kind, name);
        let live = self
            .live(self.query(redis::cmd("GET").arg(&key)).await?)
            .is_some();
        let removed: u64 = self.query(redis::cmd("DEL").arg(&key)).await?;
        Ok(removed == 1 && live)
    }

    async fn list(
        &self,
        org: &str,
        kind: TokenKind,
        filter: TokenFilter<'_>,
    ) -> StoreResult<Vec<Vec<u8>>> {
        let (by, owner) = match filter {
            TokenFilter::App(app) => ("app", app),
            TokenFilter::EndUser(user) => ("user", user),
        };
        let index = self.keys.token_index(org, kind.as_str(), by, owner);
        let names: Vec<String> = self.query(redis::cmd("SMEMBERS").arg(&index)).await?;
        if names.is_empty() {
            return Ok(Vec::new());
        }
        let keys: Vec<String> = names.iter().map(|n| self.key(org, kind, n)).collect();
        let values: Vec<Option<Vec<u8>>> = self.query(redis::cmd("MGET").arg(&keys)).await?;
        let mut found = Vec::new();
        let mut gone = Vec::new();
        for (name, value) in names.iter().zip(values) {
            match self.live(value) {
                Some(body) => found.push(body),
                None => gone.push(name),
            }
        }
        if !gone.is_empty() {
            self.query::<()>(redis::cmd("SREM").arg(&index).arg(gone))
                .await?;
        }
        Ok(found)
    }
}
