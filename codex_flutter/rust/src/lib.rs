use flutter_rust_bridge::frb;

/// Initialize the Codex engine
#[frb(sync)]
pub fn init_codex() -> String {
    "Codex Engine Initialized".to_string()
}

/// Get Codex version information
#[frb(sync)]
pub fn get_version() -> String {
    "Codex v1.0.0".to_string()
}

/// Execute a prompt through Codex
#[frb(sync)]
pub fn execute_prompt(prompt: String) -> String {
    format!("Executing prompt: {}", prompt)
}

/// Check if Codex is configured
#[frb(sync)]
pub fn is_configured() -> bool {
    // TODO: Check actual configuration
    true
}

/// Get configuration status
#[frb(sync)]
pub fn get_config_status() -> ConfigStatus {
    ConfigStatus {
        has_api_key: false,
        model: "o4-mini".to_string(),
        sandbox_mode: "workspace-write".to_string(),
    }
}

pub struct ConfigStatus {
    pub has_api_key: bool,
    pub model: String,
    pub sandbox_mode: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_init() {
        let result = init_codex();
        assert!(!result.is_empty());
    }
}
