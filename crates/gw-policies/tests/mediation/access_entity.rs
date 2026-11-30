use crate::medext_support::fakes::Fakes;
use crate::medext_support::{config_error, policy, var};
use gw_core::ports::{EntityKind, Scope};
use serde_json::{json, Value};

/// A developer with two apps of the same name owned by different
/// developers, and one API product.
fn consumers() -> Fakes {
    let fakes = Fakes::default();
    let seed = |kind, name: &str, body| fakes.seed(Scope::Organization, kind, name, body);
    let developer = json!({"email": "jane@example.com", "developerId": "dev-1",
                           "firstName": "Jane", "apps": ["weather"]});
    seed(EntityKind::Developer, "jane@example.com", developer);
    let credentials = json!([{"consumerKey": "abc", "status": "approved",
                              "apiProducts": [{"apiproduct": "premium", "status": "approved"}]}]);
    let app = json!({"appId": "app-1", "name": "weather", "developerId": "dev-1",
                     "credentials": credentials});
    seed(EntityKind::App, "app-1", app);
    let other = json!({"appId": "app-2", "name": "weather", "developerId": "dev-2",
                       "credentials": [{"consumerKey": "zzz",
                                        "apiProducts": [{"apiproduct": "basic"}]}]});
    seed(EntityKind::App, "app-2", other);
    for (key, app) in [("abc", "app-1"), ("zzz", "app-2")] {
        let index = json!({"consumerKey": key, "appId": app});
        seed(EntityKind::Credential, key, index);
    }
    seed(
        EntityKind::ApiProduct,
        "premium",
        json!({"name": "premium", "quota": "100"}),
    );
    seed(EntityKind::ApiProduct, "basic", json!({"name": "basic"}));
    fakes
}

#[tokio::test]
async fn a_developer_profile_is_found_by_consumer_key_and_stored_as_xml() {
    let fakes = consumers();
    let mut ctx = fakes.ctx();
    policy("access_entity/developer_by_key.xml")
        .execute(&mut ctx)
        .await
        .unwrap();
    let profile = var(&ctx, "AccessEntity.GetDeveloperProfile").expect("the profile is set");
    assert!(profile.starts_with("<Developer>"), "{profile}");
    assert!(
        profile.contains("<Email>jane@example.com</Email>"),
        "{profile}"
    );
    assert!(profile.contains("<FirstName>Jane</FirstName>"), "{profile}");
}

#[tokio::test]
async fn a_secondary_identifier_narrows_the_match() {
    let fakes = consumers();
    let mut ctx = fakes.ctx();
    ctx.set("developer.app.name", "weather");
    ctx.set("developer.id", "dev-2");
    policy("access_entity/product_by_app_name.xml")
        .execute(&mut ctx)
        .await
        .unwrap();
    let profile = var(&ctx, "AccessEntity.GetAPIProduct").unwrap();
    let product: Value = serde_json::from_str(&profile).unwrap();
    assert_eq!(product["ApiProduct"]["name"], "basic");
}

#[tokio::test]
async fn an_entity_that_does_not_exist_sets_no_variable_and_raises_no_fault() {
    let fakes = consumers();
    let mut ctx = fakes.ctx();
    ctx.set("app.id", "no-such-app");
    let get_app = policy("access_entity/app_by_id.xml");
    get_app.execute(&mut ctx).await.unwrap();
    assert_eq!(var(&ctx, "AccessEntity.GetApp"), None);
    ctx.set("app.id", "app-1");
    get_app.execute(&mut ctx).await.unwrap();
    let app: Value = serde_json::from_str(&var(&ctx, "AccessEntity.GetApp").unwrap()).unwrap();
    assert_eq!(app["App"]["credentials"][0]["consumerKey"], "abc");
}

#[test]
fn an_unknown_entity_type_is_a_deployment_error() {
    let error = config_error("access_entity/invalid_type.xml");
    assert!(
        error.contains("Invalid type widget in ACCESSENTITYStepDefinition GetWidget"),
        "{error}"
    );
}
