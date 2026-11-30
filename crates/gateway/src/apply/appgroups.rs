//! AppGroups, their apps and imported keys (`appGroups`,
//! `appGroupApps`, `importAppGroupAppKeys`).

use super::org::{owned_apps, owned_keys};
use super::{name_of, upsert, Counts, Section};
use crate::client::MgmtClient;

pub async fn apply(client: &MgmtClient, section: &Section) -> Result<Counts, String> {
    let groups = section.items("appGroups");
    for group in &groups {
        upsert(client, "/appgroups", &name_of(group, "name")?, group).await?;
    }
    let apps = owned_apps(client, section, "appGroupApps", "appgroups").await?;
    let keys = owned_keys(client, section, "importAppGroupAppKeys", "appgroups").await?;
    Ok(vec![
        ("app groups".into(), groups.len()),
        ("app group apps".into(), apps),
        ("imported app group keys".into(), keys),
    ])
}
