//! The exact sliding-window log of the counter store: a sorted set of
//! `sequence:weight` members scored by arrival time, and a hash with the
//! running total. Both scripts are atomic, so instances sharing the Redis
//! agree on every count.

use super::{expiry_millis, unavailable, unix_millis};
use gw_core::ports::{StoreResult, WindowAdd, WindowTotal};
use redis::aio::ConnectionManager;
use redis::Script;

/// KEYS: log, meta. ARGV: now, window length (ms), weight, limit (-1: none).
const ADD: &str = r"
local now, len, weight, limit = tonumber(ARGV[1]), tonumber(ARGV[2]), tonumber(ARGV[3]), tonumber(ARGV[4])
local total = tonumber(redis.call('HGET', KEYS[2], 'n') or '0')
local old = redis.call('ZRANGEBYSCORE', KEYS[1], '-inf', now - len)
for _, member in ipairs(old) do
  total = total - tonumber(string.match(member, ':(%d+)$'))
end
if #old > 0 then redis.call('ZREMRANGEBYSCORE', KEYS[1], '-inf', now - len) end
local recorded = 0
if weight > 0 and (limit < 0 or total + weight <= limit) then
  local seq = redis.call('HINCRBY', KEYS[2], 'seq', 1)
  redis.call('ZADD', KEYS[1], now, seq .. ':' .. ARGV[3])
  total = total + weight
  recorded = 1
end
redis.call('HSET', KEYS[2], 'n', string.format('%.0f', total))
redis.call('PEXPIRE', KEYS[1], ARGV[5])
redis.call('PEXPIRE', KEYS[2], ARGV[5])
return {string.format('%.0f', total), recorded}
";

/// KEYS: log, meta. ARGV: amount to take from the oldest entries.
const TAKE: &str = r"
local amount = tonumber(ARGV[1])
local total = tonumber(redis.call('HGET', KEYS[2], 'n') or '0')
while amount > 0 do
  local first = redis.call('ZRANGE', KEYS[1], 0, 0, 'WITHSCORES')
  if #first == 0 then break end
  local seq, weight = string.match(first[1], '^(%d+):(%d+)$')
  weight = tonumber(weight)
  local taken = math.min(amount, weight)
  redis.call('ZREM', KEYS[1], first[1])
  if weight > taken then
    redis.call('ZADD', KEYS[1], first[2], seq .. ':' .. string.format('%.0f', weight - taken))
  end
  total = total - taken
  amount = amount - taken
end
redis.call('HSET', KEYS[2], 'n', string.format('%.0f', total))
return 1
";

fn capped(value: u64) -> i64 {
    value.min(i64::MAX as u64) as i64
}

pub(super) async fn add(
    conn: &ConnectionManager,
    keys: (String, String),
    add: &WindowAdd,
) -> StoreResult<WindowTotal> {
    let length = add.length.as_millis().min(i64::MAX as u128) as u64;
    let (total, recorded): (String, u8) = Script::new(ADD)
        .key(keys.0)
        .key(keys.1)
        .arg(unix_millis(add.now))
        .arg(length)
        .arg(capped(add.weight))
        .arg(add.limit.map_or(-1, capped))
        .arg(expiry_millis(add.length))
        .invoke_async(&mut conn.clone())
        .await
        .map_err(unavailable)?;
    Ok(WindowTotal {
        total: total.parse().unwrap_or(0),
        recorded: recorded == 1,
    })
}

pub(super) async fn take(
    conn: &ConnectionManager,
    keys: (String, String),
    amount: Option<u64>,
) -> StoreResult<()> {
    let mut conn = conn.clone();
    let Some(amount) = amount else {
        let mut delete = redis::cmd("DEL");
        delete.arg(keys.0).arg(keys.1);
        return delete.query_async(&mut conn).await.map_err(unavailable);
    };
    let script = Script::new(TAKE);
    let mut take = script.key(keys.0);
    take.key(keys.1).arg(capped(amount));
    let _: i64 = take.invoke_async(&mut conn).await.map_err(unavailable)?;
    Ok(())
}
