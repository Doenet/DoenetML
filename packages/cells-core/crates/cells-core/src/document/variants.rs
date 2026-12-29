//! What variant a loaded document is (ADR 0085), as the current core
//! reports it: `generatedVariantInfo`.

use serde_json::{Value, json};

use super::*;
use crate::compile::variants::VKind;

impl Document {
    /// Every variant the document may be (`allPossibleVariants`, by name,
    /// in order) and every name its control names or makes, whether or not
    /// it was loaded as one: what a host lists before it picks one.
    pub fn all_possible_variants(&self) -> (Vec<String>, Vec<String>) {
        let doc = self.loaded.variants.document();
        (doc.names, doc.all_names)
    }

    /// The variant the document was loaded as and what its variant
    /// components picked, as the current core's `generatedVariantInfo`:
    /// `{index, name, meta: {createdBy}, subvariants}`, a subvariant per
    /// variant component under the document. None for a document loaded
    /// at a seed, or one holding any variant component but a selection
    /// from a sequence of literal parameters, a select and a `<shuffle>`
    /// (`generated_of`), whose picks this core does not report yet: a
    /// section, problem or feedback, a group, a repeat or conditional
    /// content, a choice input (shuffled or not), or a random number's
    /// selection or sample, even one with no variant component in it. In a
    /// select, only the options it picked count.
    pub fn generated_variant(&self) -> Option<Value> {
        let chosen = self.session.variant.as_ref()?;
        let variants = &self.loaded.variants;
        let root = variants.root?;
        let subvariants = variants.nodes[root]
            .children
            .iter()
            .map(|&k| self.generated_of(k, ScopeId::DOCUMENT))
            .collect::<Option<Vec<Value>>>()?;
        Some(json!({
            "index": chosen.index,
            "name": chosen.name,
            "meta": { "createdBy": self.built.root.index() },
            "subvariants": subvariants,
        }))
    }

    /// What variant component `k`, made in `scope`, picked, as the current
    /// core's `generatedVariantInfo` of it: a selection from a sequence's
    /// and a shuffle's `indices`, a select's options picked, with what the
    /// variant components in them picked as its `subvariants`. None for any
    /// other kind, whose picks this core does not report yet.
    fn generated_of(&self, k: usize, scope: ScopeId) -> Option<Value> {
        let node = &self.loaded.variants.nodes[k];
        match &node.kind {
            // A selection of primes reports its values, as the current
            // core's does.
            VKind::Sequence {
                primes: Some(_), ..
            } => {
                let c = self.made_in(node.node, scope)?;
                let values: Vec<f64> = self
                    .built
                    .prop_cells(c, "values")?
                    .iter()
                    .map(|&cell| self.built.cells[cell.index()])
                    .collect();
                Some(json!({
                    "values": values,
                    "meta": { "createdBy": c.index() },
                }))
            }
            VKind::Sequence { from, step, .. } => {
                let c = self.made_in(node.node, scope)?;
                let cells = self.built.prop_cells(c, "values")?;
                let indices = cells
                    .iter()
                    .map(|&cell| {
                        let v = self.built.cells[cell.index()];
                        let v = if self.built.value_types[cell.index()] == ValueType::Text {
                            let s = self.text_of(v).unwrap_or_default();
                            crate::program::texts::letters_number(s)?
                        } else {
                            v
                        };
                        Some(((v - from) / step).round() + 1.0)
                    })
                    .collect::<Option<Vec<f64>>>()?;
                Some(json!({
                    "indices": indices,
                    "meta": { "createdBy": c.index() },
                }))
            }
            VKind::Shuffle { .. } => {
                let c = self.made_in(node.node, scope)?;
                // A `<shuffle>`'s order, a `<cardSort>`'s, a `<parsons>`'s or a
                // `<pretzel>`'s.
                let order = [
                    "componentOrder",
                    "premiseOrder",
                    "initialOrder",
                    "problemOrder",
                ]
                .into_iter()
                .find_map(|p| self.built.prop_cells(c, p))?;
                let indices: Vec<f64> = order
                    .iter()
                    .map(|&cell| self.built.cells[cell.index()])
                    .collect();
                let subvariants = node
                    .children
                    .iter()
                    .map(|&k| self.generated_of(k, scope))
                    .collect::<Option<Vec<Value>>>()?;
                Some(json!({
                    "indices": indices,
                    "meta": { "createdBy": c.index() },
                    "subvariants": subvariants,
                }))
            }
            VKind::Matching { .. } => {
                let c = self.made_in(node.node, scope)?;
                let mut indices: Vec<f64> = Vec::new();
                for prop in ["premiseOrder", "responseOrder"] {
                    let cells = self.built.prop_cells(c, prop)?;
                    indices.extend(cells.iter().map(|&cell| self.built.cells[cell.index()]));
                }
                let subvariants = node
                    .children
                    .iter()
                    .map(|&k| self.generated_of(k, scope))
                    .collect::<Option<Vec<Value>>>()?;
                Some(json!({
                    "indices": indices,
                    "meta": { "createdBy": c.index() },
                    "subvariants": subvariants,
                }))
            }
            VKind::Select { .. } => {
                let c = self.made_in(node.node, scope)?;
                // Each pick is a scope of its own under the select's, made
                // in pick order, its position the option and which pick of
                // it this is (`pick_position`).
                let scopes = &self.session.scopes;
                let picks: Vec<(ScopeId, usize)> = (1..scopes.len())
                    .map(ScopeId::from_index)
                    .filter(|&s| scopes[s].0 == scope && scopes[s].1 == node.node)
                    .map(|s| {
                        let b = (scopes[s].2 >> crate::compile::keys::PICK_SHIFT) as usize;
                        (s, b)
                    })
                    .collect();
                let mut subvariants = Vec::new();
                for &(s, b) in &picks {
                    let option = node.children.get(b)?;
                    for &k in &self.loaded.variants.nodes[*option].children {
                        subvariants.push(self.generated_of(k, s)?);
                    }
                }
                let indices: Vec<f64> = picks.iter().map(|&(_, b)| (b + 1) as f64).collect();
                Some(json!({
                    "indices": indices,
                    "meta": { "createdBy": c.index() },
                    "subvariants": subvariants,
                }))
            }
            _ => None,
        }
    }

    /// The component made from source node `node` in `scope`.
    fn made_in(&self, node: crate::dast::NodeId, scope: ScopeId) -> Option<CompIdx> {
        let components = &self.built.components;
        (0..components.dast_node.len())
            .find(|&c| components.dast_node[c] == node && components.scope[c] == scope)
            .map(CompIdx::from_index)
    }
}
