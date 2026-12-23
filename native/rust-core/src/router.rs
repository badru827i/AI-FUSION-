use crate::model_registry::{ModelRegistry, ModelState};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteRequest {
    pub preferred_model_id: Option<String>,
    pub requires_text: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RouteError {
    NoCompatibleModel,
    PreferredModelUnavailable,
}

pub fn select_model(
    registry: &ModelRegistry,
    request: &RouteRequest,
) -> Result<String, RouteError> {
    if let Some(preferred) = request.preferred_model_id.as_deref() {
        return registry
            .get(preferred)
            .filter(|model| model.state == ModelState::Ready)
            .filter(|model| !request.requires_text || model.supports_text)
            .map(|model| model.id.clone())
            .ok_or(RouteError::PreferredModelUnavailable);
    }

    registry
        .ready_text_models()
        .find(|model| !request.requires_text || model.supports_text)
        .map(|model| model.id.clone())
        .ok_or(RouteError::NoCompatibleModel)
}
