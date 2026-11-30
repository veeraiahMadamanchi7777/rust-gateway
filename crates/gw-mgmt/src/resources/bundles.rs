//! Import and read API proxies and shared flows; both are stored alike.

use crate::error::{ApiError, ApiResult};
use crate::records;
use crate::state::MgmtState;
use gw_bundle::{BundleContent, ZipSource};
use gw_control::records::{now_millis, org_key, Bundle, BundleType, Revision};
use gw_core::ports::{EntityKey, Scope};

pub fn revision_key(org: &str, kind: BundleType, name: &str, rev: &str) -> EntityKey {
    EntityKey::new(
        org,
        Scope::Proxy(name.to_string()),
        kind.revision_kind(),
        rev,
    )
}

fn describe(bundle: &gw_bundle::Bundle, name: &str) -> Revision {
    let mut record = Revision {
        name: name.to_string(),
        policies: bundle.policies().keys().cloned().collect(),
        kind: "Application".to_string(),
        ..Default::default()
    };
    match &bundle.content {
        BundleContent::Proxy(proxy) => {
            let endpoints = proxy.proxy_endpoints.iter();
            record.basepaths = endpoints.clone().map(|e| e.base_path.clone()).collect();
            record.proxies = endpoints.map(|e| e.name.clone()).collect();
            record.targets = proxy
                .target_endpoints
                .iter()
                .map(|t| t.name.clone())
                .collect();
        }
        BundleContent::SharedFlow(flow) => {
            record.shared_flows = flow.flows.iter().map(|f| f.name.clone()).collect();
        }
    }
    record
}

/// Check the zip is a bundle of the right kind; describe it.
pub fn validate(kind: BundleType, name: &str, zip: Vec<u8>) -> ApiResult<Revision> {
    let bundle = gw_bundle::load_from(&ZipSource::from_bytes(zip))
        .map_err(|e| ApiError::invalid(format!("bundle is invalid: {e}")))?;
    let wanted = matches!(
        (&bundle.content, kind),
        (BundleContent::Proxy(_), BundleType::Proxy)
            | (BundleContent::SharedFlow(_), BundleType::SharedFlow)
    );
    if !wanted {
        let message = format!("not a {} bundle", kind.collection());
        return Err(ApiError::invalid(message));
    }
    Ok(describe(&bundle, name))
}

/// Store a valid zip as the next revision and return the revision record.
pub async fn import(
    state: &MgmtState,
    kind: BundleType,
    name: &str,
    zip: Vec<u8>,
) -> ApiResult<Revision> {
    let mut record = validate(kind, name, zip.clone())?;
    let (org, store) = (&state.organization, state.entities.as_ref());
    let key = org_key(org, kind.bundle_kind(), name);
    let current = records::find::<Bundle>(store, &key).await?;
    let mut meta = current.as_ref().map(|c| c.body.clone()).unwrap_or_default();
    let next = meta
        .revision
        .iter()
        .filter_map(|r| r.parse::<u64>().ok())
        .max();
    let rev = (next.unwrap_or(0) + 1).to_string();
    record.revision = rev.clone();
    record.created_at = now_millis();
    record.last_modified_at = record.created_at.clone();
    record.bundle = kind.blob_key(org, name, &rev);
    state.blobs.put(&record.bundle, zip).await?;
    records::create(store, &revision_key(org, kind, name, &rev), &record).await?;
    meta.name = name.to_string();
    meta.revision.push(rev.clone());
    meta.latest_revision_id = rev;
    if meta.meta_data.created_at.is_empty() {
        meta.meta_data.created_at = record.created_at.clone();
    }
    meta.meta_data.last_modified_at = record.created_at.clone();
    match current {
        Some(current) => records::update(store, &key, &meta, current.version).await?,
        None => records::create(store, &key, &meta).await?,
    };
    Ok(record)
}

pub async fn get(state: &MgmtState, kind: BundleType, name: &str) -> ApiResult<Bundle> {
    let key = org_key(&state.organization, kind.bundle_kind(), name);
    Ok(records::get::<Bundle>(state.entities.as_ref(), &key)
        .await?
        .body)
}

pub async fn list(state: &MgmtState, kind: BundleType) -> ApiResult<Vec<Bundle>> {
    let store = state.entities.as_ref();
    records::list(
        store,
        &state.organization,
        &Scope::Organization,
        kind.bundle_kind(),
    )
    .await
}

pub async fn revision(
    state: &MgmtState,
    kind: BundleType,
    name: &str,
    rev: &str,
) -> ApiResult<Revision> {
    let key = revision_key(&state.organization, kind, name, rev);
    Ok(records::get::<Revision>(state.entities.as_ref(), &key)
        .await?
        .body)
}

/// The zip of a revision, for `?format=bundle`.
pub async fn archive(
    state: &MgmtState,
    kind: BundleType,
    name: &str,
    rev: &str,
) -> ApiResult<Vec<u8>> {
    let record = revision(state, kind, name, rev).await?;
    let zip = state.blobs.get(&record.bundle).await?;
    zip.ok_or_else(|| ApiError::not_found(format!("bundle of {name} revision {rev}")))
}
