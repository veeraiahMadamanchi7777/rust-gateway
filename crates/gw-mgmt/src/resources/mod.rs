//! The management API resources, one file per resource, grouped by area. Every
//! resource module is re-exported here, so `crate::resources::<module>` names it.

pub mod app_groups_api;
pub mod catalog;
pub mod debugging;
pub mod developer_apps;
pub mod environment;
pub mod kvm;
pub mod proxies;
pub mod tls;
pub mod tokens;

pub use app_groups_api::{app_group_apps, app_group_keys, app_group_store, app_groups};
pub use catalog::{
    api_products, attribute_owner, attributes, consumers, developer_list, developers, view,
};
pub use debugging::{debug_data, debug_points, debug_sessions, debug_store};
pub use developer_apps::{app_key_update, app_keys, app_list, app_update, apps, new_key};
pub use environment::{
    attachments, caches, env_groups, environment_update, environments, flow_hooks, resource_files,
    target_servers,
};
pub use kvm::{kvm_entries, kvm_scope, kvms};
pub use proxies::{
    bundle_routes, bundles, deployment_lists, deployment_reports, deployments, import_body,
};
pub use tls::{
    alias_cert, alias_form, alias_info, alias_pem, alias_pkcs12, alias_self_signed,
    keystore_aliases, keystores, references,
};
