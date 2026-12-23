use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelFormat {
    Onnx,
    Gguf,
    Tflite,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelState {
    Discovered,
    Ready,
    Loaded,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelDescriptor {
    pub id: String,
    pub format: ModelFormat,
    pub state: ModelState,
    pub supports_text: bool,
}

#[derive(Debug, Default)]
pub struct ModelRegistry {
    models: BTreeMap<String, ModelDescriptor>,
}

impl ModelRegistry {
    pub fn register(&mut self, model: ModelDescriptor) -> Result<(), &'static str> {
        if model.id.trim().is_empty() {
            return Err("model id cannot be empty");
        }
        self.models.insert(model.id.clone(), model);
        Ok(())
    }

    pub fn get(&self, id: &str) -> Option<&ModelDescriptor> {
        self.models.get(id)
    }

    pub fn ready_text_models(&self) -> impl Iterator<Item = &ModelDescriptor> {
        self.models.values().filter(|model| {
            model.state == ModelState::Ready && model.supports_text
        })
    }

    pub fn len(&self) -> usize {
        self.models.len()
    }

    pub fn is_empty(&self) -> bool {
        self.models.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_ids_and_lists_ready_text_models() {
        let mut registry = ModelRegistry::default();
        let invalid = ModelDescriptor {
            id: " ".into(),
            format: ModelFormat::Gguf,
            state: ModelState::Ready,
            supports_text: true,
        };
        assert!(registry.register(invalid).is_err());

        registry.register(ModelDescriptor {
            id: "local-small".into(),
            format: ModelFormat::Gguf,
            state: ModelState::Ready,
            supports_text: true,
        }).unwrap();

        assert_eq!(registry.ready_text_models().count(), 1);
    }
}
