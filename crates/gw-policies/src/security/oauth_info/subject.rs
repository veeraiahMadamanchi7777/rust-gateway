//! What a token information policy is asked about: an element such as
//! `<AccessToken ref="variable">literal</AccessToken>`, read from the
//! variable, else the literal, else the element's default form parameter.

use crate::security::consumer::Consumer;
use crate::security::oauth_v2::{denied, read_variable, Refusal};
use crate::security::product_match::{self, RequestTarget};
use gw_core::ports::StoreResult;
use gw_core::{MessageContext, Services};
use gw_kit::ElementReader;

pub struct Subject {
    reference: Option<String>,
    literal: Option<String>,
    default: &'static str,
}

impl Subject {
    /// The child element, when the policy has it. `default` is the
    /// variable used when the element gives neither a `ref` nor a value.
    pub fn read(reader: &ElementReader, child: &str, default: &'static str) -> Option<Subject> {
        let element = reader.child(child)?;
        let filled = |text: &str| Some(text.trim().to_string()).filter(|t| !t.is_empty());
        Some(Subject {
            reference: element.attr("ref").and_then(filled),
            literal: filled(&element.element().text),
            default,
        })
    }

    /// The value, or `None` when nothing resolves.
    pub fn resolve(&self, ctx: &MessageContext) -> Option<String> {
        let referenced = self.reference.as_ref().and_then(|r| read_variable(ctx, r));
        let fallback = || match self.reference.is_some() || self.literal.is_some() {
            true => None,
            false => read_variable(ctx, self.default),
        };
        referenced
            .or_else(|| self.literal.clone())
            .or_else(fallback)
    }
}

/// The consumer of a token's client, when one of its products covers
/// the proxy path the policy runs on.
pub async fn covered_consumer(
    ctx: &MessageContext,
    services: &Services,
    client_id: &str,
) -> StoreResult<Result<Consumer, Refusal>> {
    let no_match = || denied(super::faults::NO_PRODUCT_MATCH);
    let Ok(consumer) = Consumer::find(services, client_id).await? else {
        return Ok(Err(no_match()));
    };
    let target = RequestTarget::of(ctx, services);
    let products = &consumer.credential.api_products;
    let allowed = product_match::authorize(services, products, &target).await?;
    Ok(allowed.map(|_| consumer).map_err(|_| no_match()))
}
