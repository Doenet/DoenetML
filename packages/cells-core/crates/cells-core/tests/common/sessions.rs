//! Documents with inputs of every kind and the sessions a student might
//! make on them: what `safe_edits.rs` and `release_contract.rs` (ADR 0148)
//! drive.
#![allow(dead_code)]

use cells_core::CompIdx;
use cells_core::components::ComponentType;
use cells_core::testing::test_utils::{repo_root, stem};
use cells_core::{Document, Request, ValueType};

/// Documents with inputs of every kind, beside the golden set.
pub const DOCS: &[(&str, &str)] = &[
    (
        "inputs",
        r#"<numberInput name="n" value="1"/><mathInput name="mi" prefill="x"/><textInput name="ti"/>
<booleanInput name="b"/><slider name="s" from="0" to="10"/>
<choiceInput name="c"><choice>a</choice><choice>b</choice><choice>c</choice></choiceInput>
<number name="k">2</number><number name="twice">$k $n</number>"#,
    ),
    (
        "graph",
        r#"<numberInput name="n" value="1"/><number name="k">2</number>
<graph name="g" xMin="-10" xMax="10" yMin="-10" yMax="10">
  <point name="p" x="1" y="2"/><point name="q" x="$k $n" y="3"/>
  <point name="c" extend="$p"/><polygon name="poly" vertices="(0,0) (1,0) (0,1)"/>
</graph>"#,
    ),
    (
        "repeat",
        r#"<numberInput name="n" value="2"/>
<repeatForSequence name="r" length="$n"><numberInput name="x" value="0"/></repeatForSequence>"#,
    ),
    (
        "answer",
        r#"<answer name="a"><mathInput name="mi"/><award><math>x+1</math></award></answer>
<answer name="t" type="text"><textInput name="ti"/><award>yes</award></answer>"#,
    ),
    (
        "choice",
        r#"<numberInput name="n" value="5"/>
<conditionalContent name="cc">
  <case name="pos" condition="$n > 0"><numberInput name="w" value="1"/></case>
  <else><numberInput name="w" value="2"/></else>
</conditionalContent>
<select name="sel"><option><numberInput name="v" value="1"/></option><option><numberInput name="v" value="2"/></option></select>"#,
    ),
];

/// A small deterministic generator: the test is the same every run.
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

/// The corpus: [`DOCS`] and the golden documents, each with its name.
pub fn corpus() -> Vec<(String, String)> {
    let mut docs: Vec<(String, String)> = DOCS
        .iter()
        .map(|(n, s)| (n.to_string(), s.to_string()))
        .collect();
    let golden = repo_root().join("crates/cells-bench/golden");
    let mut paths: Vec<_> = std::fs::read_dir(&golden)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .collect();
    paths.sort();
    for p in &paths {
        docs.push((stem(p), std::fs::read_to_string(p).unwrap()));
    }
    docs
}

/// Requests on interactive cells, with values of their types, a submit
/// of every answer and a press of every trigger.
/// `n` of them.
pub fn session(doc: &mut Document, rng: &mut Rng, n: usize) {
    for _ in 0..n {
        // A request may rebuild, which numbers the cells anew.
        let cells = doc.interactive_cells();
        if cells.is_empty() {
            break;
        }
        let cell = cells[rng.below(cells.len())];
        let k = rng.below(17) as f64 / 2.0 - 4.0;
        let value = match doc.value_types[cell.index()] {
            ValueType::Number => k,
            ValueType::Text => doc.intern(&format!("t{k}")),
            ValueType::Math => match doc.parse_math(&format!("x+{k}")) {
                Ok(h) => h,
                Err(_) => continue,
            },
        };
        doc.request(&[Request { cell, value }]);
    }
    let answers: Vec<_> = CompIdx::below(doc.n_components())
        .filter(|&c| doc.component_type(c) == ComponentType::Answer)
        .collect();
    for a in answers {
        doc.submit(a);
    }
    let triggers: Vec<_> = CompIdx::below(doc.n_components())
        .filter(|&c| match doc.component_type(c) {
            ComponentType::TriggerSet => true,
            ComponentType::UpdateValue => doc
                .parent(c)
                .is_none_or(|p| doc.component_type(p) != ComponentType::TriggerSet),
            _ => false,
        })
        .collect();
    for t in triggers {
        // A press may rebuild, which numbers the components anew.
        if t.index() < doc.n_components() {
            doc.trigger(t);
        }
    }
}
