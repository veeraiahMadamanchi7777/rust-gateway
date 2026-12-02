//! InvalidateToken on a refresh token issued with a JWT access token.
//! Apigee: security/oauth/validating-and-invalidating-access-tokens
//! (revokingaccessandrefreshtokens-tokenstokenelement): "it is not
//! possible to use the OAuthV2 policy to revoke a refresh token that is
//! associated to an access token that is in JWT format. A runtime error
//! will occur".
//! @assumed: the page names no fault; invalid_refresh_token (401), the
//! fault for a refresh token InvalidateToken cannot act on.

use crate::common::{fault, policy, World};
use crate::oauth_support::{field, password_grant};
use crate::seed;
use gw_domain::entities::tokens;

const INVALIDATE: &str = r#"<OAuthV2 name="OA-Invalidate">
    <Operation>InvalidateToken</Operation>
    <Tokens><Token type="refreshtoken" cascade="true">request.header.token</Token></Tokens>
  </OAuthV2>"#;

#[tokio::test]
async fn a_refresh_token_of_a_jwt_access_token_cannot_be_invalidated() {
    let world = World::new();
    seed::consumer(&world).await;
    let issued = password_grant(&world).await;
    let token = field(&issued, "refresh_token").to_string();
    let services = &world.services;
    let mut refresh = tokens::refresh(services, &token).await.unwrap().unwrap();
    refresh.jwt_access_token = true;
    tokens::save_refresh(services, &refresh).await.unwrap();

    let mut ctx = seed::call(&world, "POST", "/revoke");
    ctx.request.headers.set("token", &token);
    let f = fault(&policy(INVALIDATE), &mut ctx).await;
    assert_eq!(f.0, "invalid_refresh_token");
    assert_eq!(f.2, 401);
    let kept = tokens::refresh(services, &token).await.unwrap().unwrap();
    assert_eq!(
        kept.status, refresh.status,
        "the refresh token is unchanged"
    );
}
