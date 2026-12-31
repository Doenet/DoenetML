//! A reader's style overrides (`styleOverrides`, INHERITANCE-1.13): the
//! last layer of every scope's table, which a host gives a viewer and
//! never an author (`readerOverrides.ts`, `applyReaderStyleOverrides`).
//!
//! A palette the reader names replaces every scope's table, the author's
//! palettes and definitions set aside, and its size is what a style past
//! its last cycles through. The reader's values for a style number apply
//! to the table's style of that number, where there is one, over what the
//! author wrote; a dark-mode color is derived from a light one given
//! alone, and each value's word is derived again, so a description names
//! the reader's color. Style 0, the page's text, no table holds, so a
//! reader's values for it change nothing.

use crate::fx::HashMap;
use crate::order::InOrder as _;
use std::collections::BTreeMap;
use std::sync::Arc;

use serde_json::Value as Json;

use super::table::{Key, Kind, Style, Val};
use super::{Scope, StyleTables, palette_styles, palettes};

/// A reader's overrides, read from their JSON.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct ReaderOverrides {
    /// The palette that replaces every table, when one is named that is
    /// one (`resolveReaderPaletteName`); a name that isn't is ignored.
    palette: Option<usize>,
    /// The values for each style number, with dark-mode colors and words
    /// derived.
    styles: BTreeMap<u32, Style>,
}

impl ReaderOverrides {
    /// The overrides `json` gives: `{ palette?, styles?: { [n]: {key:
    /// value} } }`, a key that is no style key, a word, or a value of the
    /// wrong kind passed over as the JavaScript core passes it; none for
    /// `null` or nothing to override.
    pub(crate) fn of(json: &Json) -> Option<ReaderOverrides> {
        let o = json.as_object()?;
        let palette = o.get("palette").and_then(Json::as_str).and_then(|name| {
            let lower = name.trim().to_lowercase();
            palettes::PALETTES
                .iter()
                .position(|p| p.name.to_lowercase() == lower)
        });
        let mut styles = BTreeMap::new();
        if let Some(by_number) = o.get("styles").and_then(Json::as_object) {
            for (n, values) in by_number {
                let Ok(n) = n.trim().parse::<u32>() else {
                    continue;
                };
                let Some(values) = values.as_object() else {
                    continue;
                };
                let mut block = Style::default();
                for (name, v) in values {
                    let Some(&key) = Key::ALL.iter().find(|k| k.name() == name) else {
                        continue;
                    };
                    if name.contains("Word") {
                        continue;
                    }
                    if let Some(val) = value_of(key, v) {
                        block.set(key, val, None);
                    }
                }
                if block == Style::default() {
                    continue;
                }
                block.add_missing_child_color_fields();
                block.derive_missing_words();
                styles.insert(n, block);
            }
        }
        (palette.is_some() || !styles.is_empty()).then_some(ReaderOverrides { palette, styles })
    }

    /// `tables` with these overrides as every scope's last layer.
    pub(crate) fn over(&self, tables: &StyleTables) -> StyleTables {
        let mut done: HashMap<*const Scope, Arc<Scope>> = HashMap::default();
        let mut scopes = HashMap::with_capacity_and_hasher(tables.scopes.len(), Default::default());
        let mut nodes: Vec<_> = tables.scopes.iter().collect();
        nodes.order_by_key(|(n, _)| **n);
        for (&node, scope) in nodes {
            let over = done
                .entry(Arc::as_ptr(scope))
                .or_insert_with(|| Arc::new(self.over_scope(scope)))
                .clone();
            scopes.insert(node, over);
        }
        // A document with no root table is drawn in the default one.
        scopes
            .entry(crate::dast::Dast::ROOT)
            .or_insert_with(|| Arc::new(self.over_scope(&Scope::root())));
        StyleTables {
            scopes,
            headings: tables.headings.clone(),
            placed: tables.placed.clone(),
        }
    }

    /// The table of `scope` with these overrides over it.
    pub(crate) fn over_scope(&self, scope: &Scope) -> Scope {
        let mut styles = match self.palette {
            Some(p) => palette_styles(p),
            None => scope.styles.clone(),
        };
        for (n, block) in &self.styles {
            if let Some(s) = styles.get_mut(n) {
                s.assign(block);
            }
        }
        Scope {
            styles,
            palette: self.palette.or(scope.palette),
        }
    }
}

/// `normalizeReaderStyleValue`: a number (or a string of one), a boolean
/// (or `"true"`/`"false"`), or a text, lowercased.
fn value_of(key: Key, v: &Json) -> Option<Val> {
    match key.kind() {
        Kind::Number => {
            let n = match v {
                Json::Number(n) => n.as_f64()?,
                Json::String(s) if !s.trim().is_empty() => s.trim().parse().ok()?,
                _ => return None,
            };
            n.is_finite().then_some(Val::Num(n))
        }
        Kind::Boolean => match v {
            Json::Bool(b) => Some(Val::Bool(*b)),
            Json::String(s) => match s.to_lowercase().as_str() {
                "true" => Some(Val::Bool(true)),
                "false" => Some(Val::Bool(false)),
                _ => None,
            },
            _ => None,
        },
        Kind::Text => v.as_str().map(|s| Val::Str(s.to_lowercase())),
    }
}
