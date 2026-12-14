pub mod contract;
pub mod error;
pub mod msg;
pub mod proof;
pub mod state;

#[cfg(feature = "lookup-preview")]
pub mod lookup;

#[cfg(not(feature = "lookup-preview"))]
pub(crate) const VERSION: &str = env!("CARGO_PKG_VERSION");
#[cfg(feature = "lookup-preview")]
pub(crate) const VERSION: &str = lookup::PREVIEW_VERSION;
