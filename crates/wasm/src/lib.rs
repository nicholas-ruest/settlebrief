//! wasm-bindgen surface. All behaviour lives in `sb-app`.
#![forbid(unsafe_code)]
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
