//! API product enforcement: does one of the consumer's products allow
//! this request? Matching is on environment, proxy name, the path after
//! the proxy base path, and the HTTP method.

use super::faults;
use gw_core::ports::{EntityKind, StoreResult};
use gw_core::{MessageContext, Services, Variables};
use gw_domain::entities::{self, ApiProduct, OperationConfig, ProductRef};
use gw_expr::pattern::{compile, PatternKind};
use gw_kit::FaultSpec;
use std::time::Duration;

/// What a request asks for, as far as products are concerned.
pub struct RequestTarget {
    pub environment: String,
    pub proxy: String,
    pub path: String,
    pub verb: String,
}

impl RequestTarget {
    pub fn of(ctx: &MessageContext, services: &Services) -> RequestTarget {
        let var = |name: &str| {
            ctx.get(name)
                .map(|v| v.to_string())
                .filter(|v| !v.is_empty())
        };
        RequestTarget {
            environment: services.environment.clone(),
            proxy: var("apiproxy.name").unwrap_or_default(),
            path: var("proxy.pathsuffix").unwrap_or_else(|| ctx.request.path.clone()),
            verb: ctx.request.verb.clone(),
        }
    }
}

/// The product that allowed the request, and the operation config that
/// matched when the product defines operations.
pub struct Authorized {
    pub product: ApiProduct,
    pub operation: Option<usize>,
}

impl Authorized {
    pub fn operation_config(&self) -> Option<&OperationConfig> {
        let group = self.product.operation_group.as_ref()?;
        group.operation_configs.get(self.operation?)
    }
}

/// True when a product resource path covers a request path.
pub fn path_matches(resource: &str, path: &str) -> bool {
    let path = if path.is_empty() { "/" } else { path };
    if matches!(resource, "" | "/" | "/**") {
        return true;
    }
    // `/a/**` also covers `/a` itself.
    if resource.strip_suffix("/**") == Some(path) {
        return true;
    }
    compile(PatternKind::Path, resource).is_ok_and(|regex| regex.is_match(path))
}

fn contains(list: &[String], value: &str) -> bool {
    list.is_empty() || list.iter().any(|item| item.eq_ignore_ascii_case(value))
}

/// `Some(operation index)` when the product allows the request.
fn allows(product: &ApiProduct, target: &RequestTarget) -> Option<Option<usize>> {
    if !contains(&product.environments, &target.environment) {
        return None;
    }
    let configs = product
        .operation_group
        .as_ref()
        .map(|g| &g.operation_configs);
    if let Some(configs) = configs.filter(|c| !c.is_empty()) {
        let fits = |config: &&OperationConfig| {
            let operations = config.operations.iter();
            let covered = |o: &entities::Operation| {
                path_matches(&o.resource, &target.path) && contains(&o.methods, &target.verb)
            };
            config.api_source == target.proxy && operations.clone().any(covered)
        };
        return configs.iter().position(|c| fits(&c)).map(Some);
    }
    let paths = &product.api_resources;
    let path_ok = paths.is_empty() || paths.iter().any(|r| path_matches(r, &target.path));
    (contains(&product.proxies, &target.proxy) && path_ok).then_some(None)
}

/// The first approved product of a credential that allows the request.
pub async fn authorize(
    services: &Services,
    products: &[ProductRef],
    target: &RequestTarget,
) -> StoreResult<Result<Authorized, FaultSpec>> {
    authorize_within(services, products, target, None).await
}

/// As [`authorize`], accepting products cached no more than `max_age` ago.
pub async fn authorize_within(
    services: &Services,
    products: &[ProductRef],
    target: &RequestTarget,
    max_age: Option<Duration>,
) -> StoreResult<Result<Authorized, FaultSpec>> {
    if products.is_empty() {
        return Ok(Err(faults::MISSING_PRODUCT_ASSOCIATION));
    }
    let approved = products
        .iter()
        .filter(|p| p.status.eq_ignore_ascii_case("approved"));
    for name in approved.map(|p| p.apiproduct.as_str()) {
        let product =
            entities::load_within::<ApiProduct>(services, EntityKind::ApiProduct, name, max_age);
        let product = product.await?;
        let allowed = product.and_then(|p| allows(&p, target).map(|operation| (p, operation)));
        if let Some((product, operation)) = allowed {
            return Ok(Ok(Authorized { product, operation }));
        }
    }
    Ok(Err(faults::INVALID_API_KEY_FOR_RESOURCE))
}
