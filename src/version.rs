//! version.rs — konstanta versi aplikasi (sinkron dengan Cargo.toml).

pub const APP_VERSION: &str = "2.0.0";
pub const APP_NAME: &str = "zigma-rust";

/// Build stamp di-inject saat build (build.sh), default "dev".
pub fn build_stamp() -> &'static str {
    option_env!("ZIGMA_BUILD_STAMP").unwrap_or("dev")
}

/// AppVersionString: "ZIGMA-rust v2.0.0" — dicetak oleh `--version`.
pub fn app_version_string() -> String {
    format!("ZIGMA-rust v{}", APP_VERSION)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_string_matches_contract() {
        assert_eq!(app_version_string(), "ZIGMA-rust v2.0.0");
        assert_eq!(APP_VERSION, "2.0.0");
        assert_eq!(APP_NAME, "zigma-rust");
    }
}
