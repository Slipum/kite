//! Pure logic of Kite: no UI, no network.

pub mod checks;
pub mod model;
pub mod pretty;
pub mod storage;
pub mod variables;

/// Version of the Kite workspace, taken from `Cargo.toml`.
#[must_use]
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_not_empty() {
        assert_ne!(version(), "");
    }
}
