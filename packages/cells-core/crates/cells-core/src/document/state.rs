//! Saved state: the essential cells a session changed, as JSON, so a
//! document can be reloaded where the student left it.
//!
//! The form is `{"v": 3, "core": release, "doc": signature, "state":
//! [[path, element, prop, kind, value, view default?], ...]}` with one entry
//! per essential cell a student touched. A graph's own bounds are view
//! state, saved with the default they had and dropped on restore when the
//! default changed. Only the release in `core` restores it; `doc` is a hash
//! of the source it was made in.
//!
//! An entry names its cell by keys an ordinary edit does not move: `path`
//! is the cell's scope, one level per repeat iteration (`[repeat, k]`),
//! conditional branch (`[choice, branch]`) or select pick (`[select,
//! option, m]`); `element` is the element's stable key and `prop` the
//! prop's name. `kind` is `"n"` (a number; an infinite one the text
//! `"Infinity"` or `"-Infinity"`), `"t"` (text) or `"m"` (an expression as
//! text), and a value is restored only into a cell of its kind. `null` is
//! no value: in a number or a text the blank, what an emptied input
//! leaves, and in a math NaN. A number or a text that is NaN, computed
//! with no result, is `{"nan": true}`, and a math that is the blank, an
//! empty response submitted, `{"blank": true}`.
//!
//! What a student changed in an iteration or a branch the document no longer
//! holds is saved as it was when it was dropped, after the entries of the
//! cells there are, so it comes back though the reload came between (#3795).

use crate::fx::HashMap;
use crate::order::InOrder as _;
use std::sync::Arc;

use serde_json::{Value, json};

use super::{CellIdx, Document};
use crate::Error;
use crate::build::{ScopeId, TemplateSlot};
use crate::compile::ir::ElemKey;
use crate::program::ValueType;
use crate::session::Parked;

/// The saved state format `save_state` writes and `restore_state` reads.
const FORMAT: u64 = 3;

/// The essential cells by what they are saved under.
type CellsByKey = HashMap<(ScopeId, ElemKey, u32), CellIdx>;

/// Saved state: the essential cells a session changed, saved as JSON and
/// restored, keyed by scope path.
impl Document {
    /// The essential values a student touched, as JSON,
    /// whether or not they equal their defaults; view state with the
    /// default it had.
    pub fn save_state(&self) -> String {
        let st = &self.structure;
        // Reads a math's text back, to tell whether text keeps it.
        let mut scratch = crate::sym::Engine::new();
        // A made copy's snapshot where it differs from its source, and
        // which copies are made (ADR 0056, decision 6).
        let mut snapshots = crate::fx::HashSet::default();
        let mut made = Vec::new();
        for copy in self.copies_made() {
            if !self.copy_is_made(copy.key) {
                continue;
            }
            for &(cell, source) in &copy.seeds {
                let (a, b) = (self.cells[cell.index()], self.cells[source.index()]);
                // Two NaNs differ only as the maths two symbolic numbers
                // stand for (ADR 0139).
                let differ = if a.is_nan() && b.is_nan() {
                    crate::program::symbolic_handle(a) != crate::program::symbolic_handle(b)
                } else {
                    a != b
                };
                if differ {
                    snapshots.insert(cell.index() - self.n_const);
                }
            }
            let (scope, key) = copy.key;
            made.push(json!([
                self.scope_path(scope),
                self.loaded.keys.key_text(key)
            ]));
        }
        let cells = self.cells_by_key();
        let mut out = Vec::new();
        for (i, at) in st.essential_slots.iter().enumerate() {
            if (self.session.touched.contains(at) || snapshots.contains(&i))
                && let Some(entry) = self.saved_entry(i, &cells, &mut scratch)
            {
                out.push(entry);
            }
        }
        // What the student changed in a scope the document no longer holds.
        // By its text, so the order is the same after a reload.
        let mut withheld: Vec<(String, &Value)> = self
            .session
            .withheld
            .iter()
            .filter(|(at, _)| !cells.contains_key(at))
            .map(|(_, entry)| (entry.to_string(), entry))
            .collect();
        withheld.order_by(|a, b| a.0.cmp(&b.0));
        out.extend(withheld.into_iter().map(|(_, entry)| entry.clone()));
        // The copies made in such a scope are made still (ADR 0056).
        let live: crate::fx::HashSet<_> = self.copies_made().iter().map(|c| c.key).collect();
        let mut gone: Vec<String> = self
            .session
            .made
            .iter()
            .filter(|key| !live.contains(key))
            .map(|&(scope, key)| {
                json!([self.scope_path(scope), self.loaded.keys.key_text(key)]).to_string()
            })
            .collect();
        gone.order();
        made.extend(gone.iter().filter_map(|c| serde_json::from_str(c).ok()));
        let doc = format!("{:016x}", self.loaded.version);
        let mut saved = json!({ "v": FORMAT, "core": crate::RELEASE, "doc": doc, "state": out });
        if !made.is_empty() {
            saved["made"] = Value::Array(made);
        }
        // The seed the samplers the variant does not determine drew from,
        // so a reload draws the same (CHOICES-1.1, #3908): it comes from
        // the variant requested, which the host saves only as the index the
        // core chose.
        if let Some(v) = &self.session.variant {
            saved["sampleSeed"] = json!(format!("{:016x}", v.sample_seed));
        }
        saved.to_string()
    }

    /// PROBE
    pub fn zz_unnamed(&self) -> Vec<String> {
        let st = &self.structure;
        (0..st.essential_keys.len())
            .filter_map(|i| {
                let (key, prop) = st.essential_keys[i];
                self.loaded.keys.prop_key(key, prop).is_none().then(|| {
                    format!(
                        "{} {} {prop} of {} = {:?}",
                        self.loaded.keys.key_type(key).tag(),
                        self.loaded.keys.key_text(key),
                        self.loaded.keys.public_ports(key),
                        st.essential_defaults[i]
                    )
                })
            })
            .collect()
    }

    /// Every essential cell by what it is saved under: its scope, element
    /// key and position.
    fn cells_by_key(&self) -> CellsByKey {
        let st = &self.structure;
        st.essential_slots
            .iter()
            .zip(&st.essential_keys)
            .enumerate()
            .map(|(i, (&(scope, _), &(key, prop)))| {
                ((scope, key, prop), CellIdx::from_index(self.n_const + i))
            })
            .collect()
    }

    /// The entry essential cell `i` is saved as, whether or not it was
    /// touched; none for one that is never saved. An edit's base is saved as
    /// the value it was typed over (SAVING-2.4), found in `cells`.
    fn saved_entry(
        &self,
        i: usize,
        cells: &CellsByKey,
        scratch: &mut crate::sym::Engine,
    ) -> Option<Value> {
        let st = &self.structure;
        let (scope, _) = st.essential_slots[i];
        let (key, prop) = st.essential_keys[i];
        // A hidden slot that holds no shared state has no name to save
        // it by.
        let prop = self.loaded.keys.prop_key(key, prop)?;
        // Where the reader's focus is is not saved, as the current core
        // does not save it (`doNotSave`): a reload starts unfocused.
        if prop == "focused" {
            return None;
        }
        // The essential cells follow the constants.
        let c = self.n_const + i;
        let cell = CellIdx::from_index(c);
        let v = self.cells[c];
        // An edit typed over the value entered (`immediateBase` as
        // that value): saved as the prop it equals, not as a handle,
        // which a reload makes anew (CORE-REQUESTS row 43).
        let entered = (prop == "immediateBase")
            .then(|| {
                ["expr", "value"].into_iter().find(|name| {
                    self.loaded
                        .keys
                        .prop_named(key, name)
                        .and_then(|p| cells.get(&(scope, key, p)))
                        .is_some_and(|&e| self.cells[e.index()].to_bits() == v.to_bits())
                })
            })
            .flatten();
        let (kind, value) = match self.value_types[c] {
            _ if let Some(name) = entered => ("e", json!(name)),
            // A coordinate that is no number, as the math it stands
            // for (ADR 0139).
            _ if let Some(h) = crate::program::symbolic_handle(v) => (
                "s",
                self.math
                    .engine
                    .saved_form(crate::sym::Handle::new(h), scratch),
            ),
            // What was computed with no value is told from the blank, which
            // shows another way; an older save's `null` was either.
            ty if v.is_nan() => {
                let value = match (ty, crate::program::is_missing(v)) {
                    (ValueType::Math, true) => json!({ "blank": true }),
                    (ValueType::Math, false) | (_, true) => Value::Null,
                    (_, false) => json!({ "nan": true }),
                };
                (kind_of(ty), value)
            }
            // A number with the exact number a reader typed beside it
            // (ADR 0141): both.
            ValueType::Number if let Some(&h) = self.sym.exact.get(&cell) => (
                "x",
                json!({
                    "n": number(v),
                    "m": self.math.engine.saved_form(h.typed(), scratch),
                }),
            ),
            ValueType::Number => ("n", number(v)),
            ValueType::Text => ("t", json!(self.text_value(cell))),
            ValueType::Math => ("m", self.saved_math(cell, scratch)),
        };
        let mut entry = vec![
            self.scope_path(scope),
            json!(self.loaded.keys.key_text(key)),
            json!(prop),
            json!(kind),
            value,
        ];
        if self.loaded.keys.is_view(key, &prop) {
            entry.push(number(st.essential_defaults[i]));
        }
        Some(Value::Array(entry))
    }

    /// The entries of what a student changed that `built`, about to take
    /// this build's place, has no cell for, by what each is saved under
    /// (#3795): encoded now, while the cells holding it are here. A made
    /// copy's own values are among them, whatever its source holds by the
    /// time it is made again.
    pub(super) fn withheld_by(
        &self,
        built: &super::Built,
        carry: Option<&super::recompile::Carry<'_>>,
    ) -> Vec<((ScopeId, ElemKey, u32), Value)> {
        let st = &self.structure;
        let mut gone: HashMap<(ScopeId, TemplateSlot), usize> = HashMap::default();
        for (i, at) in st.essential_slots.iter().enumerate() {
            if self.session.touched.contains(at) {
                gone.insert(*at, i);
            }
        }
        for &(_, cell, _) in &st.copy_seeds {
            let i = cell.index() - self.n_const;
            let (scope, _) = st.essential_slots[i];
            if self.copy_is_made((scope, st.essential_keys[i].0)) {
                gone.insert(st.essential_slots[i], i);
            }
        }
        if gone.is_empty() {
            return Vec::new();
        }
        match carry {
            None => {
                for at in &built.structure.essential_slots {
                    gone.remove(at);
                }
            }
            // By the slot each is in `built`'s compile.
            Some(carry) => {
                let has: crate::fx::HashSet<_> =
                    built.structure.essential_slots.iter().copied().collect();
                gone.retain(|&(scope, slot), _| {
                    !(carry.slot(scope, slot)).is_some_and(|to| has.contains(&(scope, to)))
                });
            }
        }
        if gone.is_empty() {
            return Vec::new();
        }
        let cells = self.cells_by_key();
        let mut scratch = crate::sym::Engine::new();
        let mut at: Vec<usize> = gone.into_values().collect();
        at.order();
        at.into_iter()
            .filter_map(|i| {
                let ((scope, _), (key, prop)) = (st.essential_slots[i], st.essential_keys[i]);
                let entry = self.saved_entry(i, &cells, &mut scratch)?;
                let (key, prop) = match carry {
                    None => (key, prop),
                    Some(carry) => carry.port(key, prop)?,
                };
                Some(((scope, key, prop), entry))
            })
            .collect()
    }

    /// Apply saved state to a freshly loaded document and recompute,
    /// rebuilding if a count changed. Entries whose scope is not live wait
    /// for the build that stamps it, so an iteration that comes back finds
    /// them. Where it gives a collection more items than what reads it was
    /// compiled for, the document is compiled again to read them all, and
    /// the state applied to that (#3847).
    pub fn restore_state(&mut self, state: &str) -> crate::Result<()> {
        let saved: Value = serde_json::from_str(state)?;
        self.restore_saved(&saved)?;
        while let Some(mut doc) = self.recompiled_for_state()? {
            doc.restore_saved(&saved)?;
            *self = doc;
        }
        // Or fewer, where they were too many for what reads them.
        self.recompile_for_shorter();
        Ok(())
    }

    /// Applies `saved` to the document as it is compiled.
    fn restore_saved(&mut self, saved: &Value) -> crate::Result<()> {
        // Nothing is read from state another format, another minor
        // release or a later patch wrote; an earlier patch of its own
        // restores it (ADR 0148, no rollback).
        let version = saved.get("v").and_then(Value::as_u64);
        if version != Some(FORMAT) {
            return Err(Error::Unsupported(format!(
                "saved state of format {}, not {FORMAT}",
                version.map_or("none".to_string(), |v| v.to_string())
            )));
        }
        let core = saved.get("core").and_then(Value::as_str).unwrap_or("");
        if !crate::restores_release(core, crate::RELEASE) {
            return Err(Error::OtherRelease {
                saved: core.to_string(),
                core: crate::RELEASE.to_string(),
            });
        }
        let older = super::older_log::with_logs(&self.loaded.keys, saved);
        let saved = older.as_ref().unwrap_or(saved);
        // The samplers' seed the state was saved with: drawn again from it
        // before anything else is restored.
        if let Some(seed) = saved
            .get("sampleSeed")
            .and_then(Value::as_str)
            .and_then(|s| u64::from_str_radix(s, 16).ok())
            && let Some(v) = &mut self.session.variant
            && v.sample_seed != seed
        {
            Arc::make_mut(v).sample_seed = seed;
            self.rebuild()?;
        }
        let entries = saved
            .get("state")
            .and_then(Value::as_array)
            .ok_or_else(|| Error::Unsupported("saved state without a `state` array".into()))?;
        // The live cells by the key they are saved under.
        let by_element = self.cells_by_key();
        let keys = self.loaded.keys.clone();
        let by_text = keys.by_text();
        let mut bases = Vec::new();
        // The same of an iteration waiting for its scope.
        let mut parked_bases = Vec::new();
        // Exact numbers restored beside their numbers (ADR 0141).
        let mut exact: Vec<(CellIdx, u32)> = Vec::new();
        for e in entries {
            let bad = || Error::Unsupported(format!("malformed saved state entry {e}"));
            let path = e.get(0).and_then(Value::as_array).ok_or_else(bad)?;
            let element = e.get(1).and_then(Value::as_str).ok_or_else(bad)?;
            let prop = e.get(2).and_then(Value::as_str).ok_or_else(bad)?;
            let kind = e.get(3).and_then(Value::as_str).ok_or_else(bad)?;
            let raw = e.get(4).ok_or_else(bad)?;
            let ty = match kind {
                "n" | "e" | "s" | "x" => ValueType::Number,
                "t" => ValueType::Text,
                "m" => ValueType::Math,
                _ => return Err(bad()),
            };
            // An element, prop or scope this version does not have holds
            // nothing to restore.
            let Some(&key) = by_text.get(element) else {
                continue;
            };
            let Some(prop) = keys.prop_named(key, prop) else {
                continue;
            };
            let Some(scope) = self.scope_at(path) else {
                continue;
            };
            // View state carries the default it had (ADR 0017, step 2).
            let view_default = match e.get(5) {
                None => None,
                Some(d) if d.is_null() => Some(f64::NAN),
                Some(d) => Some(number_from(d).ok_or_else(bad)?),
            };
            let parked_kind = Parked {
                value: f64::NAN,
                ty,
                view_default,
            };
            let live = by_element.get(&(scope, key, prop)).copied();
            // A value goes only into a cell of the type it was saved as, and
            // view state only while its default is the one it had.
            if let Some(cell) = live {
                let c = cell.index();
                let default = self.structure.essential_defaults[c - self.n_const];
                if !parked_kind.fits(self.value_types[c], default) {
                    continue;
                }
            } else {
                // Saved again as it is until its scope is made (#3795).
                Arc::make_mut(&mut self.session.withheld).insert((scope, key, prop), e.clone());
            }
            // An edit's base saved as the value it was typed over: that
            // value, once every entry is restored.
            if kind == "e" {
                let entered = raw.as_str().ok_or_else(bad)?;
                if let Some(of) = keys.prop_named(key, entered) {
                    match live {
                        Some(cell) => bases.push((cell, (scope, key, of))),
                        None => parked_bases.push(((scope, key, prop), of, parked_kind)),
                    }
                }
                continue;
            }
            let value = match ty {
                ValueType::Text | ValueType::Number if raw.is_null() => crate::program::MISSING,
                ValueType::Math if raw.get("blank").is_some() => crate::program::MISSING,
                _ if raw.is_null() || raw.get("nan").is_some() => f64::NAN,
                // A symbolic number, from the math it stands for.
                // A number with its exact form beside it (ADR 0141).
                _ if kind == "x" => {
                    let m = raw.get("m").ok_or_else(bad)?;
                    let h = match m.get("tree") {
                        Some(tree) => self
                            .math
                            .engine
                            .from_saved_tree(tree)
                            .map_err(Error::Unsupported)?
                            .to_value(),
                        None => self
                            .parse_saved_math(m.as_str().ok_or_else(bad)?)
                            .map_err(Error::Unsupported)?,
                    };
                    if let Some(cell) = live {
                        exact.push((cell, crate::sym::Handle::from_value(h).get()));
                    }
                    raw.get("n").and_then(number_from).unwrap_or(f64::NAN)
                }
                _ if kind == "s" => {
                    let h = match raw.get("tree") {
                        Some(tree) => self
                            .math
                            .engine
                            .from_saved_tree(tree)
                            .map_err(Error::Unsupported)?
                            .to_value(),
                        None => self
                            .parse_saved_math(raw.as_str().ok_or_else(bad)?)
                            .map_err(Error::Unsupported)?,
                    };
                    self.math
                        .engine
                        .symbolic_number(crate::sym::Handle::from_value(h))
                }
                ValueType::Number => number_from(raw).unwrap_or(f64::NAN),
                ValueType::Text => self.intern(raw.as_str().ok_or_else(bad)?),
                // Its text, or its tree where text can't say it.
                ValueType::Math => match raw.get("tree") {
                    Some(tree) => self
                        .math
                        .engine
                        .from_saved_tree(tree)
                        .map_err(Error::Unsupported)?
                        .to_value(),
                    None => self
                        .parse_saved_math(raw.as_str().ok_or_else(bad)?)
                        .map_err(Error::Unsupported)?,
                },
            };
            match live {
                Some(cell) => {
                    self.built.cells[cell.index()] = value;
                    // The exact number it was written as is no longer its
                    // value; one saved with it is put back below (ADR 0141).
                    self.built.sym.exact.remove(&cell);
                    // What was saved was touched, and stays so.
                    let at = self.structure.essential_slots[cell.index() - self.n_const];
                    Arc::make_mut(&mut self.session.touched).insert(at);
                }
                None => {
                    let parked = Parked {
                        value,
                        ..parked_kind
                    };
                    self.session.parked.insert((scope, key, prop), parked);
                }
            }
        }
        for (cell, of) in bases {
            if let Some(&entered) = by_element.get(&of) {
                self.built.cells[cell.index()] = self.built.cells[entered.index()];
                let at = self.structure.essential_slots[cell.index() - self.n_const];
                Arc::make_mut(&mut self.session.touched).insert(at);
            }
        }
        for (at, of, kind) in parked_bases {
            // Over a value never entered, which the iteration makes anew:
            // NaN until then ([`Self::enter_restored_edits`]). The entry is
            // saved again as it was read, never as this.
            let entered = self.session.parked.get(&(at.0, at.1, of));
            let base = Parked {
                value: entered.map_or(f64::NAN, |e| e.value),
                ..kind
            };
            self.session.parked.insert(at, base);
        }
        // The copies made before the reload are made (ADR 0056).
        if let Some(made) = saved.get("made").and_then(Value::as_array) {
            for m in made {
                let bad = || Error::Unsupported(format!("malformed saved copy {m}"));
                let path = m.get(0).and_then(Value::as_array).ok_or_else(bad)?;
                let element = m.get(1).and_then(Value::as_str).ok_or_else(bad)?;
                if let (Some(&key), Some(scope)) = (by_text.get(element), self.scope_at(path)) {
                    Arc::make_mut(&mut self.session.made).insert((scope, key));
                }
            }
        }
        for (cell, h) in exact {
            let h =
                crate::program::Exact::of_typed(&mut self.math.engine, crate::sym::Handle::new(h));
            self.built.sym.exact.insert(cell, h);
        }
        self.recompute();
        if !self.structure_settled() {
            self.rebuild()?;
        }
        self.reseed_restored_copies();
        self.follow_styles(&mut crate::tick::TickOutcome::default());
        // Nothing is being edited after a reload: an edit saved typed and
        // not entered is entered (SAVING-2.4).
        self.enter_restored_edits();
        Ok(())
    }

    /// `scope_path` as text, for a test naming a cell across versions.
    #[cfg(feature = "testing")]
    pub(crate) fn scope_path_text(&self, scope: ScopeId) -> String {
        match self.scope_path(scope) {
            Value::Array(levels) if levels.is_empty() => String::new(),
            path => format!("{path} "),
        }
    }

    /// `scope`'s path from the document, one stable level per repeat
    /// iteration or choice branch.
    fn scope_path(&self, mut scope: ScopeId) -> Value {
        let mut path = Vec::new();
        while scope != ScopeId::DOCUMENT {
            let (parent, node, k) = self.session.scopes[scope];
            path.push(self.loaded.keys.scope_level(node, k));
            scope = parent;
        }
        path.reverse();
        Value::Array(path)
    }

    /// The scope a saved path names, made in the scope table if no build
    /// has stamped it yet (its values wait for the iteration); None when
    /// this version has no such repeat, choice or branch.
    fn scope_at(&mut self, path: &[Value]) -> Option<ScopeId> {
        let mut scope = ScopeId::DOCUMENT;
        for level in path {
            let (node, k) = self.loaded.keys.level_at(level)?;
            scope = self.session.scopes.get_or_insert(scope, node, k);
        }
        Some(scope)
    }
}

/// The kind saved state writes a value of type `ty` as.
fn kind_of(ty: ValueType) -> &'static str {
    match ty {
        ValueType::Number => "n",
        ValueType::Text => "t",
        ValueType::Math => "m",
    }
}

/// The infinite numbers as text: JSON has none, and `null` is no value.
const INFINITE: [(&str, f64); 2] = [
    ("Infinity", f64::INFINITY),
    ("-Infinity", f64::NEG_INFINITY),
];

/// A number as JSON: `null` for NaN, an infinite one its text.
fn number(v: f64) -> Value {
    if v.is_nan() {
        return Value::Null;
    }
    match INFINITE.iter().find(|(_, x)| *x == v) {
        Some((text, _)) => json!(text),
        None => json!(v),
    }
}

/// The number [`number`] wrote; None for `null` and what is no number.
fn number_from(raw: &Value) -> Option<f64> {
    raw.as_f64().or_else(|| {
        let text = raw.as_str()?;
        INFINITE.iter().find(|(t, _)| *t == text).map(|&(_, v)| v)
    })
}
