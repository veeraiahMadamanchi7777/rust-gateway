//! DecodeJWT: reads a JWT's header and claims into flow variables
//! without checking its signature. Of an encrypted JWT only the
//! unencrypted header can be read.

use super::faults::{fail, refuse, Refusal, FAILED_TO_DECODE};
use super::token_source::TokenSource;
use super::vars;
use async_trait::async_trait;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef};
use gw_kit::{jwe, DecodedJwt, ElementReader, JwtCodec};
use std::sync::Arc;

struct DecodeJwt {
    name: String,
    source: TokenSource,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    Ok(Arc::new(DecodeJwt {
        name: def.name.clone(),
        source: TokenSource::read(&reader)?,
    }))
}

fn decode(token: &str) -> Result<DecodedJwt, Refusal> {
    if !jwe::is_encrypted(token) {
        return JwtCodec::decode(token).map_err(|e| refuse(FAILED_TO_DECODE, format!("{e:?}")));
    }
    let header = jwe::header(token).map_err(|e| refuse(FAILED_TO_DECODE, format!("{e:?}")))?;
    Ok(DecodedJwt::from_parts(header, Default::default()))
}

#[async_trait]
impl Policy for DecodeJwt {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let now = ctx.services()?.clock.now();
        let decoded = self.source.token(ctx).and_then(|token| decode(&token));
        match decoded {
            Ok(jwt) => {
                vars::set_decoded(ctx, &self.name, &jwt, now);
                Ok(())
            }
            Err(refusal) => Err(fail(ctx, &self.name, refusal)),
        }
    }
}
