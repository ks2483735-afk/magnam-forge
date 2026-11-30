pub mod types;
pub mod bus;
pub mod session;
pub mod context;

use tracing::info;

pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

pub fn init_logging() {
    tracing_subscriber::fmt::init();
    info!("magnam-forge core v{}", version());
}
