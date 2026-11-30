//! The control plane's records and the loader that turns them into a
//! deployment. The management API writes the records; every gateway
//! instance reads them through [`StoreLoader`] and rebuilds its snapshot
//! when the change feed reports one changed.

pub mod records;

mod check;
mod loader;
mod version_check;

pub use check::{BuildCheck, DeployCheck};
pub use loader::StoreLoader;
pub use version_check::VersionCheck;
