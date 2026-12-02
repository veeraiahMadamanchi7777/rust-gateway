//! Runs a policy's operations in document order against one map.

use super::config::Operation;
use super::record::Entry;
use super::store::MapStore;
use super::KeyValueMapOperations;
use gw_core::MessageContext;
use std::sync::atomic::Ordering;

pub async fn run(
    policy: &KeyValueMapOperations,
    ctx: &mut MessageContext,
    store: &MapStore<'_>,
) -> Result<(), String> {
    let failed = |e: gw_core::ports::StoreError| e.to_string();
    if policy.must_exist && !store.exists().await.map_err(failed)? {
        return Err(format!(
            "the key value map `{}` does not exist",
            store.key.name
        ));
    }
    if !policy.seeds.is_empty() && !policy.seeded.swap(true, Ordering::SeqCst) {
        store.put(&policy.seeds, true).await.map_err(failed)?;
    }
    for operation in &policy.operations {
        apply(operation, ctx, store).await.map_err(failed)?;
    }
    Ok(())
}

async fn apply(
    operation: &Operation,
    ctx: &mut MessageContext,
    store: &MapStore<'_>,
) -> Result<(), gw_core::ports::StoreError> {
    match operation {
        Operation::Get {
            assign_to,
            index,
            key,
        } => {
            let values = store.get(&key.resolve(ctx)).await?.unwrap_or_default();
            if let Some(value) = pick(&values, *index) {
                ctx.set_named(assign_to, value);
            }
        }
        Operation::Put {
            overwrite,
            key,
            values,
        } => {
            let entry = Entry {
                name: key.resolve_for_put(ctx),
                values: values.iter().filter_map(|v| v.resolve(ctx)).collect(),
            };
            store.put(&[entry], *overwrite).await?;
        }
        Operation::Delete { key } => store.delete(&key.resolve(ctx)).await?,
    }
    Ok(())
}

/// A key's value is one comma-separated list, as Apigee stores it: `index`
/// picks one item (from 1), no index takes the whole value.
fn pick(values: &[String], index: Option<usize>) -> Option<String> {
    if values.is_empty() {
        return None;
    }
    let joined = values.join(",");
    match index {
        Some(index) => joined.split(',').nth(index - 1).map(str::to_string),
        None => Some(joined),
    }
}
