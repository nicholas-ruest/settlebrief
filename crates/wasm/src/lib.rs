//! wasm-bindgen surface. All behaviour lives in `sb-app`.
#![forbid(unsafe_code)]
#[cfg(target_arch = "wasm32")]
mod storage;
use sb_app::Session;
use sb_kernel_error::to_js;
use wasm_bindgen::prelude::*;

mod sb_kernel_error {
    use wasm_bindgen::JsValue;
    pub fn to_js(e: impl std::fmt::Display) -> JsValue {
        JsValue::from_str(&e.to_string())
    }
}

#[wasm_bindgen]
#[derive(Default)]
pub struct Engine(Session);

#[wasm_bindgen]
impl Engine {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Engine {
        Engine::default()
    }
    /// Apply a JSON command and return the JSON view.
    pub fn apply(&mut self, command: &str) -> Result<String, JsValue> {
        let view = self.0.apply(command).map_err(to_js)?;
        Ok(sb_app::encode(&view))
    }
    pub fn load(&mut self, bytes: &[u8]) -> Result<String, JsValue> {
        let view = self.0.load(bytes).map_err(to_js)?;
        Ok(sb_app::encode(&view))
    }
    pub fn save(&self) -> Result<Vec<u8>, JsValue> {
        self.0.save().map_err(to_js)
    }
    /// Start from browser storage. Returns `{view, notice}`.
    #[cfg(target_arch = "wasm32")]
    pub fn restore(&mut self) -> Result<String, JsValue> {
        let start = self.0.restore(&mut storage::Local).map_err(to_js)?;
        serde_json::to_string(&start).map_err(to_js)
    }
    #[cfg(target_arch = "wasm32")]
    pub fn persist(&self) -> Result<(), JsValue> {
        self.0.persist(&mut storage::Local).map_err(to_js)
    }
    /// Take up another tab's save and return the JSON view.
    #[cfg(target_arch = "wasm32")]
    pub fn adopt(&mut self) -> Result<String, JsValue> {
        let view = self.0.adopt(&storage::Local).map_err(to_js)?;
        Ok(sb_app::encode(&view))
    }
    #[cfg(target_arch = "wasm32")]
    pub fn storage_key() -> String {
        storage::KEY.into()
    }
    pub fn docx(&self) -> Result<Vec<u8>, JsValue> {
        self.0.docx().map_err(to_js)
    }
    pub fn markdown(&self) -> Result<String, JsValue> {
        self.0.markdown().map_err(to_js)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn engine_delegates_to_the_session() {
        let mut e = Engine::new();
        let view = e.apply(r#"{"type":"sample"}"#).expect("sample loads");
        assert!(view.contains("\"queue\""));
        assert!(!e.save().expect("saved").is_empty());
    }
}
