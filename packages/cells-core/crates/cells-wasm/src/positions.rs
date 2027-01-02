//! Where each DAST node the core numbers is written in the source, for the
//! test that a diagnostic names the right node
//! ([`cells_core::Diagnostic::node`]): the core keeps no positions.

use cells_core::fx::HashMap;

use cells_core::dast::{Dast, NodeId, NodeKind};
use serde_json::Value;

/// The `position` of each node of `dast` that the parser's JSON it was
/// loaded from gives one, by node: the core's DAST and that JSON walked
/// together. `json` must be the JSON `dast` was loaded from.
pub fn node_positions(dast: &Dast, json: &Value) -> HashMap<NodeId, Value> {
    let mut out = HashMap::default();
    walk(dast, Dast::ROOT, json, &mut out);
    out
}

fn list(j: &Value) -> &[Value] {
    j.as_array().map(Vec::as_slice).unwrap_or(&[])
}

/// Each node of `nodes` with its JSON in `js`, in order.
fn pair(dast: &Dast, nodes: &[NodeId], js: &[Value], out: &mut HashMap<NodeId, Value>) {
    for (&k, jk) in nodes.iter().zip(js) {
        walk(dast, k, jk, out);
    }
}

fn walk(dast: &Dast, n: NodeId, j: &Value, out: &mut HashMap<NodeId, Value>) {
    if let Some(p) = j.get("position").filter(|p| p.is_object()) {
        out.insert(n, p.clone());
    }
    if j["type"] == "function" {
        // `$$f(a, b)`, read as `<evaluate function="$f" input="a, b"/>`
        // (`dast/json.rs`): the macro and the commas between arguments
        // are the function macro's own.
        let commas_and_args: Vec<Value> = list(&j["input"])
            .iter()
            .enumerate()
            .flat_map(|(i, arg)| {
                let comma = (i > 0).then(|| j.clone());
                comma.into_iter().chain(list(arg).iter().cloned())
            })
            .collect();
        for a in dast.attrs(n) {
            match dast.attr_name(a) {
                "function" => {
                    for &k in dast.attr_children(a) {
                        walk(dast, k, j, out);
                    }
                }
                "input" => pair(dast, dast.attr_children(a), &commas_and_args, out),
                _ => {}
            }
        }
        return;
    }
    match dast.kind(n) {
        NodeKind::Element => {
            for a in dast.attrs(n) {
                // A name the JSON does not have reads as null, as an index would.
                let attr = j
                    .get("attributes")
                    .and_then(|attrs| attrs.get(dast.attr_name(a)))
                    .unwrap_or(&serde_json::Value::Null);
                pair(dast, dast.attr_children(a), list(&attr["children"]), out);
            }
            pair(dast, dast.children(n), list(&j["children"]), out);
        }
        NodeKind::Macro => {
            for (part, jpart) in dast.macro_parts(n).zip(list(&j["path"])) {
                for (index, jindex) in dast.part_indices(part).zip(list(&jpart["index"])) {
                    pair(dast, index, list(&jindex["value"]), out);
                }
            }
        }
        _ => {
            if n == Dast::ROOT {
                pair(dast, dast.children(n), list(&j["children"]), out);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write as _;
    use std::process::{Command, Stdio};

    use cells_core::dast::NodeId;
    use cells_core::testing::test_utils::repo_root;
    use serde_json::Value;

    /// `source` parsed to DAST JSON with its positions, as a renderer's
    /// worker receives it.
    fn dast_with_positions(source: &str) -> String {
        let mut child = Command::new("node")
            .arg(repo_root().join("scripts/parse-dast.mjs"))
            .arg("--positions")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("node must be on PATH to parse DoenetML");
        child
            .stdin
            .take()
            .unwrap()
            .write_all(source.as_bytes())
            .unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success(), "parse-dast.mjs failed");
        String::from_utf8(out.stdout).unwrap()
    }

    /// Each diagnostic's node is found in the source: an element, an
    /// attribute's value, a reference, and a reference in an index.
    #[test]
    fn marks_each_diagnostic_at_its_node() {
        let source = r#"<p><bogus/>$nothing</p><math foo="1">x</math><list name="l">1 2</list><p>$l[$nope]</p>"#;
        let json = dast_with_positions(source);
        let dast = cells_core::dast::load(json.as_bytes()).unwrap();
        let positions = super::node_positions(&dast, &serde_json::from_str(&json).unwrap());
        let utf16: Vec<u16> = source.encode_utf16().collect();
        let diagnostics: Vec<Value> =
            serde_json::from_str(&super::super::diagnose_json(json.as_bytes()).unwrap()).unwrap();
        let marks: Vec<String> = diagnostics
            .iter()
            .filter(|d| d["kind"] != "accessibility")
            .map(|d| {
                let node = d["node"].as_u64().unwrap() as u32;
                let p = &positions[&NodeId::new(node)];
                let (s, e) = (
                    p["start"]["offset"].as_u64().unwrap() as usize,
                    p["end"]["offset"].as_u64().unwrap() as usize,
                );
                String::from_utf16_lossy(&utf16[s..e])
            })
            .collect();
        for want in ["<bogus/>", "$nothing", "$nope"] {
            assert!(marks.iter().any(|m| m == want), "{want} in {marks:?}");
        }
    }
}
