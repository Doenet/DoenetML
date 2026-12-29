//! An analysis for the language server (ADR 0120, Decision 7): the names
//! of a source, resolved as a document resolves them, without evaluating
//! it. The core API's `DoenetCore.analyze` wraps it.

use cells_core::api::FlatPathPart;
use wasm_bindgen::prelude::*;

/// A source's names, from its DAST in either wire format.
#[wasm_bindgen]
pub struct Analysis {
    inner: cells_core::Analysis,
}

#[wasm_bindgen]
impl Analysis {
    /// Analyze `dast`: outline it and walk its references. An error when
    /// the bytes are no DAST.
    #[wasm_bindgen(constructor)]
    pub fn new(dast: &[u8]) -> Result<Analysis, JsError> {
        let dast = cells_core::dast::load(dast).map_err(|e| JsError::new(&e.to_string()))?;
        Ok(Analysis {
            inner: cells_core::Analysis::new(dast),
        })
    }

    /// `path`, a JSON array of `{ name, index }` parts, resolved from the
    /// DAST node `origin`: an `AnalysisResolution` as JSON.
    pub fn resolve_path_json(
        &self,
        path: &str,
        origin: u32,
        skip_parent_search: bool,
    ) -> Result<String, JsError> {
        let path: Vec<FlatPathPart> =
            serde_json::from_str(path).map_err(|e| JsError::new(&e.to_string()))?;
        let resolution = self.inner.resolve_path(&path, origin, skip_parent_search);
        serde_json::to_string(&resolution).map_err(|e| JsError::new(&e.to_string()))
    }

    /// The names a step after the DAST node `node` reaches, in document
    /// order.
    pub fn names_under(&self, node: u32) -> Vec<String> {
        self.inner.names_under(node)
    }

    /// How many nodes the DAST has: each node's index is below it.
    pub fn dast_len(&self) -> u32 {
        self.inner.dast().len() as u32
    }

    /// The name-level diagnostics as a JSON array, each as
    /// `diagnose_json`'s are.
    pub fn diagnostics_json(&self) -> Result<String, JsError> {
        serde_json::to_string(self.inner.diagnostics()).map_err(|e| JsError::new(&e.to_string()))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use cells_core::testing::test_utils::dast_binary;
    use serde_json::{Value, json};

    /// What the binding takes and returns is the API's JSON.
    #[test]
    fn resolves_and_reports_as_json() {
        let a = super::Analysis::new(&dast_binary(
            r#"<section name="s"><point name="P"/></section><p>$nope</p>"#,
        ))
        .unwrap();
        let root = serde_json::to_string(&json!([{ "name": "s", "index": [] }, { "name": "P", "index": [] }, { "name": "x", "index": [] }])).unwrap();
        let out: Value =
            serde_json::from_str(&a.resolve_path_json(&root, 0, false).unwrap()).unwrap();
        assert_eq!(out["status"], "resolved");
        assert_eq!(out["unresolved"], json!([{ "name": "x", "index": [] }]));
        let missing = r#"[{ "name": "t", "index": [] }]"#;
        let out: Value =
            serde_json::from_str(&a.resolve_path_json(missing, 0, false).unwrap()).unwrap();
        assert_eq!(out, json!({ "status": "notFound" }));
        assert_eq!(a.names_under(0), ["s", "P"]);
        let diagnostics: Value = serde_json::from_str(&a.diagnostics_json().unwrap()).unwrap();
        assert_eq!(diagnostics.as_array().unwrap().len(), 1);
        assert_eq!(diagnostics[0]["kind"], "error");
    }
}
