//! AI-FUSION local orchestration core.
//! This crate deliberately contains no network or model-runtime dependency.
//! Android/JNI and inference adapters are layered on top in later milestones.

pub mod model_registry;
pub mod router;
pub mod task;

pub const ENGINE_NAME: &str = "AI-FUSION Native Core";
pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineStatus {
    pub initialized: bool,
    pub version: &'static str,
    pub registered_models: usize,
}

pub fn status(registry: &model_registry::ModelRegistry) -> EngineStatus {
    EngineStatus {
        initialized: true,
        version: ENGINE_VERSION,
        registered_models: registry.len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_initialized_status() {
        let registry = model_registry::ModelRegistry::default();
        let state = status(&registry);
        assert!(state.initialized);
        assert_eq!(state.registered_models, 0);
    }
}
