//! Styles, settled at load (ADR 0084): each `<styleDefinition>` and
//! `<stylePalette>` of the document and of each section, read from the
//! source into a table of constants per scope (made again when a value
//! written as a reference changes, #4203), as the JavaScript
//! core's `authoredStyleDefinitions` merges them (`style.ts`): a scope
//! starts from its palette, else its parent scope's table, else the
//! default palette, and its definitions apply over it in document order.
//! The contrast diagnostics are read off each table
//! (`styleContrastAccessibility.ts`). A component's `selectedStyle` is
//! its scope's style for its style number with its own override
//! attributes over it ([`crate::Document::selected_style`]).

use crate::fx::HashMap;
use crate::order::Gather;
use std::collections::BTreeMap;
use std::sync::Arc;

use crate::components::ComponentType;
use crate::dast::{Dast, NodeId, NodeKind};
use crate::diagnostics::Sink;

pub(crate) mod color;
pub(crate) mod describe;
mod headings;
mod names;
mod palettes;
mod reader;
pub(crate) mod table;

pub(crate) use reader::ReaderOverrides;

pub(crate) use table::{Key, Style, Val};

/// The styles of one scope: the table its definitions make, and the
/// palette it or a parent scope selected, whose size out-of-range style
/// numbers cycle through.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Scope {
    styles: BTreeMap<u32, Style>,
    palette: Option<usize>,
}

impl Scope {
    /// The default palette's table, with no palette selected.
    fn root() -> Scope {
        Scope {
            styles: palette_styles(0),
            palette: None,
        }
    }

    /// `styleDefinitionForStyleNumber`: the style number `n` names, the
    /// palette's cycled one when a palette is selected, else the defaults.
    pub(crate) fn style(&self, n: f64) -> Style {
        // Style 0 is the page's text (INHERITANCE-1.5): no table or palette restyles it.
        if n == 0.0 {
            return Style::page_text();
        }
        let found = whole(n).and_then(|k| {
            self.styles.get(&k).or_else(|| {
                let p = self.palette?;
                let size = palettes::PALETTES[p].styles.len() as u32;
                self.styles.get(&((k - 1) % size + 1))
            })
        });
        found.cloned().unwrap_or_else(Style::default_style)
    }

    /// The highest style number the table holds.
    pub(crate) fn max(&self) -> u32 {
        self.styles.keys().next_back().copied().unwrap_or(0)
    }

    /// The size of the palette numbers past the table cycle through; 0
    /// with none selected.
    pub(crate) fn cycle(&self) -> u32 {
        self.palette
            .map_or(0, |p| palettes::PALETTES[p].styles.len() as u32)
    }
}

/// `n` as a style number a table may hold: a whole number from 1.
fn whole(n: f64) -> Option<u32> {
    (n.fract() == 0.0 && n >= 1.0 && n <= u32::MAX as f64).then_some(n as u32)
}

/// A palette's styles, numbered from 1.
fn palette_styles(p: usize) -> BTreeMap<u32, Style> {
    palettes::PALETTES[p]
        .styles
        .iter()
        .enumerate()
        .map(|(i, s)| (i as u32 + 1, Style::preset(s)))
        .gathered()
}

/// The style tables of a document: one per element that is a scope (the
/// root, the document, each section), keyed by its DAST node.
#[derive(Debug, Clone, Default)]
pub(crate) struct StyleTables {
    scopes: HashMap<NodeId, Arc<Scope>>,
    /// Each section's heading colors, by its node.
    headings: BTreeMap<NodeId, headings::HeadingColors>,
    /// The `<styleDefinition>`s and `<stylePalette>`s a repeat, a case or
    /// an option puts in their scope, each its scope's only while it is
    /// there ([`PLACED`]).
    pub(crate) placed: crate::fx::HashSet<NodeId>,
}

impl StyleTables {
    /// The scope element `node` makes, when it is one that defines a style.
    pub(crate) fn scope(&self, node: NodeId) -> Option<&Scope> {
        self.scopes.get(&node).map(|s| &**s)
    }

    /// The heading colors of the section at `node`, as JSON: `light` and
    /// `dark`, each the colors of the completion states in
    /// [`headings::STATES`]' order.
    pub(crate) fn heading_colors(&self, node: NodeId) -> Option<serde_json::Value> {
        let h = self.headings.get(&node)?;
        Some(serde_json::json!({ "light": h.light, "dark": h.dark }))
    }

    /// The table of a document with no scope: the default palette's.
    pub(crate) fn fallback() -> Scope {
        Scope::root()
    }
}

/// The text each value of a `<styleDefinition>` or `<stylePalette>`
/// written as a reference has now, by its node and setting
/// ([`setting_key`]): one with no value has no entry (#4203).
pub(crate) type LiveSettings = HashMap<(NodeId, u8), String>;

/// The setting number of a `<stylePalette>`'s `palette`, after those of
/// the overrides and of every key of a `<styleDefinition>`.
pub(crate) const PALETTE: u8 = (OVERRIDES.len() + Key::ALL.len()) as u8;

/// The setting number that says a definition or a palette a repeat or a
/// case puts in its scope is there now (#4195).
pub(crate) const PLACED: u8 = PALETTE + 1;

/// The setting number of a `styleNumber` written as a reference on what
/// draws in a style's colors: what the reference holds, before a 0 gives
/// way to the style around it (INHERITANCE-1.5, #5172).
pub(crate) const STYLE_NUMBER: u8 = PLACED + 1;

/// The setting number of `key` of a `<styleDefinition>`.
pub(crate) fn definition_setting(key: Key) -> u8 {
    let at = Key::ALL.iter().position(|&k| k == key).unwrap_or(0);
    (OVERRIDES.len() + at) as u8
}

/// What setting number `k` sets: a component's own override, or a
/// definition's value; none for a palette.
pub(crate) fn setting_key(k: u8) -> Option<Key> {
    let k = usize::from(k);
    OVERRIDES
        .get(k)
        .or_else(|| Key::ALL.get(k - OVERRIDES.len()))
        .copied()
}

/// Whether setting number `k` is a scope's, read into its table: a
/// definition's or a palette's, not a component's override.
pub(crate) fn is_scope_setting(k: u8) -> bool {
    usize::from(k) >= OVERRIDES.len() && k != STYLE_NUMBER
}

/// Whether attribute `name` of definition or palette `n` is a reference
/// whose value only the running document has.
pub(crate) fn is_live_setting(d: &Dast, n: NodeId, name: &str) -> bool {
    matches!(literal_or_text(d, n, name), Some(Err(())))
}

/// Settle the styles of `dast`: every scope's table, telling `diags` what
/// reading them finds (contrast, a second palette, an unknown palette). A
/// value written as a reference is its text in `live`; one with none
/// there, or that its key can't take, is read as not written. The compile
/// keeps what it finds, a run discards it ([`Sink::discarding`]): the
/// tables made anew from a reader's values say nothing (step D).
pub(crate) fn settle(dast: &Dast, live: &LiveSettings, diags: &mut Sink) -> StyleTables {
    let mut tables = StyleTables::default();
    let root = Arc::new(Scope::root());
    let names = names(dast);
    let (scope, _) = scope_of(dast, live, &names, Dast::ROOT, &root, &mut tables, diags);
    tables.scopes.insert(Dast::ROOT, scope.clone());
    visit(dast, live, &names, Dast::ROOT, &scope, &mut tables, diags);
    headings::settle(dast, &mut tables.headings, diags);
    tables
}

pub(super) fn element_type(d: &Dast, n: NodeId) -> Option<ComponentType> {
    (d.kind(n) == NodeKind::Element)
        .then(|| ComponentType::from_tag(d.str(n)))
        .flatten()
}

fn visit(
    d: &Dast,
    live: &LiveSettings,
    names: &Names,
    n: NodeId,
    inherited: &Arc<Scope>,
    tables: &mut StyleTables,
    diags: &mut Sink,
) {
    for &c in d.children(n) {
        if d.kind(c) != NodeKind::Element {
            continue;
        }
        match element_type(d, c) {
            Some(t) if t.def().flags.style_scope => {
                let (scope, may) = scope_of(d, live, names, c, inherited, tables, diags);
                // One that never defines a style has the table around it,
                // where a copy of it sits too.
                if may || !Arc::ptr_eq(&scope, inherited) {
                    tables.scopes.insert(c, scope.clone());
                }
                visit(d, live, names, c, &scope, tables, diags);
            }
            _ => visit(d, live, names, c, inherited, tables, diags),
        }
    }
}

/// The literal text of attribute `name` of `n`, marked read; `Err` when
/// it holds a reference.
pub(super) fn literal(d: &Dast, n: NodeId, name: &str) -> Option<Result<String, ()>> {
    let a = d.attr(n, name)?;
    let mut text = String::new();
    for &c in d.attr_children(a) {
        match d.kind(c) {
            NodeKind::Text => text.push_str(d.str(c)),
            _ => return Some(Err(())),
        }
    }
    Some(Ok(text))
}

/// [`literal`], or for one reference to a `<text>` written as literal
/// text, the one element of its name, that text, known at load as a
/// literal is (`fillColor="$c"`, `<text name="c">#633075</text>`): a
/// style value of a definition (styleDefinition.reference). A reference
/// that can change is read as it is now ([`LiveSettings`]).
fn literal_or_text(d: &Dast, n: NodeId, name: &str) -> Option<Result<String, ()>> {
    let a = d.attr_peek(n, name)?;
    if let &[m] = d.attr_children(a)
        && d.kind(m) == NodeKind::Macro
        && let Some(text) = literal_text_named(d, m)
    {
        d.attr(n, name);
        return Some(Ok(text));
    }
    literal(d, n, name)
}

/// The text of the `<text>` macro `m` names by one name, no index and no
/// prop, where it is the one element of that name and holds only literal
/// text; none otherwise.
fn literal_text_named(d: &Dast, m: NodeId) -> Option<String> {
    let &[name] = d.macro_path(m) else {
        return None;
    };
    if d.macro_has_index(m) {
        return None;
    }
    let k = only_named(d, name)?;
    if d.str(k) != "text" || d.attrs(k).any(|a| d.attr_name(a) != "name") {
        return None;
    }
    let mut text = String::new();
    for &c in d.children(k) {
        match d.kind(c) {
            NodeKind::Text => text.push_str(d.str(c)),
            _ => return None,
        }
    }
    Some(text.trim().to_string())
}

/// The one element named `name`; none where several are.
fn only_named(d: &Dast, name: crate::dast::StrId) -> Option<NodeId> {
    let name = d.strings.get(name);
    let mut found = NodeId::below(d.len()).filter(|&k| {
        d.kind(k) == NodeKind::Element
            && d.attr_peek(k, "name").is_some_and(|a| {
                let cs = d.attr_children(a);
                matches!(cs, [c] if d.kind(*c) == NodeKind::Text && d.str(*c).trim() == name)
            })
    });
    match (found.next(), found.next()) {
        (Some(k), None) => Some(k),
        _ => None,
    }
}

/// The element of each name, none where several have it; empty where the
/// document defines no style, which leaves none to copy.
type Names<'a> = HashMap<&'a str, Option<NodeId>>;

fn names(d: &Dast) -> Names<'_> {
    let mut names = Names::default();
    let defines = |n: NodeId| {
        element_type(d, n)
            .is_some_and(|t| t.def().flags.style_definition || t.def().flags.style_palette)
    };
    if !NodeId::below(d.len()).any(defines) {
        return names;
    }
    for n in NodeId::below(d.len()) {
        if d.kind(n) == NodeKind::Element
            && let Some(a) = d.attr_peek(n, "name")
            && let &[c] = d.attr_children(a)
            && d.kind(c) == NodeKind::Text
        {
            names
                .entry(d.str(c).trim())
                .and_modify(|k| *k = None)
                .or_insert(Some(n));
        }
    }
    names
}

/// What element `n` extends or copies, or reference `n` stands for, whose
/// content it has too: the one element of the name it writes; none for a
/// longer path.
fn copied(d: &Dast, names: &Names, n: NodeId) -> Option<NodeId> {
    let m = match d.kind(n) {
        NodeKind::Macro => n,
        NodeKind::Element => {
            let a = d
                .attr_peek(n, "extend")
                .or_else(|| d.attr_peek(n, "copy"))?;
            let &[m] = d.attr_children(a) else {
                return None;
            };
            m
        }
        _ => return None,
    };
    if d.kind(m) != NodeKind::Macro || d.macro_has_index(m) {
        return None;
    }
    let &[name] = d.macro_path(m) else {
        return None;
    };
    *names.get(d.strings.get(name))?
}

/// [`copied`], where it is a scope too.
fn copied_scope(d: &Dast, names: &Names, n: NodeId) -> Option<NodeId> {
    copied(d, names, n).filter(|&k| is_scope(d, k))
}

fn is_scope(d: &Dast, n: NodeId) -> bool {
    element_type(d, n).is_some_and(|t| t.def().flags.style_scope)
}

/// The value a copy of a module gives the attribute one of the module's
/// definitions reads (`lineColor="$c"`, copied with `c="red"`), where it
/// writes it as text: the outermost of `copies` that does.
fn given_by_copy(d: &Dast, def: NodeId, name: &str, copies: &[NodeId]) -> Option<String> {
    let &[m] = d.attr_children(d.attr_peek(def, name)?) else {
        return None;
    };
    if copies.is_empty() || d.kind(m) != NodeKind::Macro || d.macro_has_index(m) {
        return None;
    }
    let &[read] = d.macro_path(m) else {
        return None;
    };
    let declared = only_named(d, read)?;
    let in_module = NodeId::below(d.len()).any(|k| {
        d.kind(k) == NodeKind::Element
            && d.str(k) == "moduleAttributes"
            && d.children(k).contains(&declared)
    });
    let read = d.strings.get(read);
    in_module
        .then(|| copies.iter().find_map(|&c| literal(d, c, read)?.ok()))
        .flatten()
}

/// The table of scope element `n`: its own `<styleDefinition>`s and
/// `<stylePalette>`s (as its children, or a `<setup>`'s), in document
/// order, over its parent scope's; and whether it may come to have one a
/// repeat or a case puts there.
fn scope_of(
    d: &Dast,
    live: &LiveSettings,
    names: &Names,
    n: NodeId,
    parent: &Arc<Scope>,
    tables: &mut StyleTables,
    diags: &mut Sink,
) -> (Arc<Scope>, bool) {
    let mut may = false;
    let mut definitions = Vec::new();
    let mut palettes = Vec::new();
    let mut take = |c: NodeId, placed: bool, copies: &[NodeId]| {
        let Some(flags) = element_type(d, c).map(|t| t.def().flags) else {
            return;
        };
        if !flags.style_definition && !flags.style_palette {
            return;
        }
        // One a repeat, a case or an option puts here is the scope's while
        // it is there, which the running document says.
        if placed {
            may = true;
            tables.placed.insert(c);
            if !live.contains_key(&(c, PLACED)) {
                match flags.style_palette {
                    true => drop(palette_of(d, live, c, diags)),
                    false => drop(definition(d, live, c, &[], diags)),
                }
                return;
            }
        }
        match flags.style_palette {
            true => palettes.push(c),
            false => definitions.push((c, copies.to_vec())),
        }
    };
    // A `<setup>`'s, and a `<styleDefinitions>`' inside it, are the
    // scope's own, and so is what a group holds, or a repeat or a case
    // puts here (PLACEMENT-1.2). So is what a module or a group copied
    // here holds, wherever its source is.
    type Take<'a> = &'a mut dyn FnMut(NodeId, bool, &[NodeId]);
    fn walk(
        d: &Dast,
        names: &Names,
        n: NodeId,
        depth: u8,
        placed: bool,
        copies: &mut Vec<NodeId>,
        take: Take,
    ) {
        for &c in d.children(n) {
            let source = copied(d, names, c).filter(|k| !is_scope(d, *k) && !copies.contains(&c));
            let ty = element_type(d, source.unwrap_or(c));
            let (depth, placed) = match ty {
                Some(t) if t.def().flags.style_holder && depth < 2 => (depth + 1, placed),
                Some(t) if t.structure_kind().is_some() => (depth, placed || t.tag() != "group"),
                _ => {
                    take(c, placed, copies);
                    continue;
                }
            };
            if let Some(k) = source {
                copies.push(c);
                // Its source's own source first, as a scope's.
                walk_one(d, names, k, depth, placed, copies, take);
                copies.pop();
            }
            walk(d, names, c, depth, placed, copies, take);
        }
    }
    // What `n` holds, after what it copies.
    fn walk_one(
        d: &Dast,
        names: &Names,
        n: NodeId,
        depth: u8,
        placed: bool,
        copies: &mut Vec<NodeId>,
        take: Take,
    ) {
        if let Some(k) = copied(d, names, n).filter(|k| !is_scope(d, *k) && !copies.contains(&n)) {
            copies.push(n);
            walk_one(d, names, k, depth, placed, copies, take);
            copies.pop();
        }
        walk(d, names, n, depth, placed, copies, take);
    }
    // What it extends or copies has its content before its own, its
    // definitions with it.
    let mut chain = vec![n];
    while let Some(k) = copied_scope(d, names, *chain.last().unwrap_or(&n))
        && !chain.contains(&k)
    {
        chain.push(k);
    }
    for &k in chain.iter().rev() {
        walk(d, names, k, 0, false, &mut Vec::new(), &mut take);
    }
    if definitions.is_empty() && palettes.is_empty() {
        return (parent.clone(), may);
    }
    // The last palette wins; each before it is reported.
    let mut local = None;
    for (i, &p) in palettes.iter().enumerate() {
        let index = palette_of(d, live, p, diags);
        if i + 1 < palettes.len() {
            diags.warning(
                "doenet-w0083",
                Some(p),
                "A section can select only one <stylePalette>; using the last one.".into(),
            );
        }
        local = Some(index);
    }
    let mut styles = match local {
        Some(p) => palette_styles(p),
        None => parent.styles.clone(),
    };
    let palette = local.or(parent.palette);
    for (def, copies) in &definitions {
        let Some((number, new)) = definition(d, live, *def, copies, diags) else {
            continue;
        };
        let seed = |styles: &BTreeMap<u32, Style>| {
            palette
                .and_then(|p| {
                    let size = palettes::PALETTES[p].styles.len() as u32;
                    styles.get(&((number - 1) % size + 1)).cloned()
                })
                .unwrap_or_else(Style::default_style)
        };
        if !styles.contains_key(&number) {
            let s = seed(&styles);
            styles.insert(number, s);
        }
        styles.get_mut(&number).unwrap().assign(&new);
    }
    for (&k, s) in &styles {
        for f in table::contrast_findings(k, s) {
            let mut args = Vec::new();
            for (name, v) in f.args {
                args.push((name, v));
            }
            // The attribute that sets it, written last in the document
            // (#4611): an element's attributes in the order written.
            let mark = f
                .keys
                .iter()
                .filter_map(|&key| {
                    let node = s.at(key)?;
                    let attr = d.attr_peek(node, key.name())?;
                    Some(((node, attr), key))
                })
                .max_by_key(|&(at, _)| at);
            let said = diags.accessibility(1, f.code, f.at, f.message, args);
            if let Some(((node, _), key)) = mark {
                said.at(node).attribute(key.name());
            }
        }
    }
    (Arc::new(Scope { styles, palette }), may)
}

/// The place in [`palettes::PALETTES`] of the palette `<stylePalette>` `p`
/// selects: the default for one that is none.
fn palette_of(d: &Dast, live: &LiveSettings, p: NodeId, diags: &mut Sink) -> usize {
    let name = match literal_or_text(d, p, "palette") {
        None => "default".to_string(),
        Some(Ok(t)) => t,
        // The palette its value names now, else the default: no
        // diagnostic, since what the document computes makes none
        // (ADR 0013).
        Some(Err(())) => live
            .get(&(p, PALETTE))
            .map(|t| t.trim().to_lowercase())
            .filter(|t| {
                palettes::PALETTES
                    .iter()
                    .any(|pal| pal.name.to_lowercase() == *t)
            })
            .unwrap_or_else(|| "default".to_string()),
    };
    let lower = name.trim().to_lowercase();
    let found = palettes::PALETTES
        .iter()
        .position(|pal| pal.name.to_lowercase() == lower);
    // A palette that is none is an error at the attribute, and the
    // default is selected (DIAGNOSTICS-2.8, #3072).
    found.unwrap_or_else(|| {
        // Written empty, it is read as not written (#4199).
        if lower.is_empty() {
            diags
                .warning(
                    "doenet-e0072",
                    Some(p),
                    "the `palette` attribute is empty, so it is read as not written".into(),
                )
                .attribute("palette")
                .args(vec![("attribute", "palette".to_string())]);
            return 0;
        }
        let said = diags.error(
            Some(p),
            &crate::Error::BadKeyword {
                attr: "palette".into(),
                text: name.trim().to_string(),
                allowed: palettes::PALETTES
                    .iter()
                    .map(|pal| pal.name)
                    .collect::<Vec<_>>()
                    .join(", "),
            },
        );
        if let Some(a) = d.attr_peek(p, "palette") {
            said.attribute(d.attr_name(a));
        }
        0
    })
}

/// The style number `<styleDefinition>` `def` sets, and its keys; none
/// where the number is an error. `copies` are the copies it is read
/// through, the outermost first.
fn definition(
    d: &Dast,
    live: &LiveSettings,
    def: NodeId,
    copies: &[NodeId],
    diags: &mut Sink,
) -> Option<(u32, Style)> {
    let number = match literal(d, def, "styleNumber") {
        Some(Ok(t)) => match t.trim().parse::<f64>() {
            // Style 0 is the page's text, which no definition reaches,
            // and none is below it (INHERITANCE-1.5): an error at the
            // attribute, and the definition changes no style.
            Ok(v) if v.is_finite() && v.round() <= 0.0 => {
                let shown = t.trim();
                diags
                    .warning(
                        "doenet-e0107",
                        Some(def),
                        format!(
                            "Style {shown} can't be redefined: style 0 is the page's text. A <styleDefinition> sets style numbers 1 and up."
                        ),
                    )
                    .raised_to_error()
                    .args(Vec::from([("styleNumber", shown.to_string())]))
                    .attribute("styleNumber");
                return None;
            }
            Ok(v) => v.round().max(1.0),
            Err(_) => 1.0,
        },
        // Read at load, before references are: an error at the
        // attribute, and the definition changes no style.
        Some(Err(())) => {
            diags.error(
                Some(def),
                &crate::Error::AttributeWrittenAsReference {
                    attr: "styleNumber".into(),
                },
            );
            return None;
        }
        None => 1.0,
    };
    let number = whole(number).unwrap_or(1);
    let mut new = Style::default();
    for a in d.attrs(def) {
        let name = d.attr_name(a).to_string();
        let Some(key) = Key::of(&name) else {
            continue;
        };
        let given = given_by_copy(d, def, &name, copies).map(Ok);
        match given.or_else(|| literal_or_text(d, def, &name)) {
            Some(Ok(text)) => match checked_value(key, &text, true) {
                Ok(v) => new.set(key, v, Some(def)),
                Err(takes) => {
                    diags.error(
                        Some(def),
                        &crate::Error::BadStyleValue {
                            attr: name.clone(),
                            text: text.trim().to_string(),
                            takes: takes.to_string(),
                        },
                    );
                }
            },
            // Its value now, where the key takes it (#4203).
            Some(Err(())) => {
                if let Some(text) = live.get(&(def, definition_setting(key)))
                    && !text.trim().is_empty()
                    && let Ok(v) = checked_value(key, text, true)
                {
                    new.set(key, v, Some(def));
                }
            }
            None => {}
        }
    }
    new.add_missing_child_color_fields();
    new.derive_missing_words();
    Some((number, new))
}

/// The style keys a component may set on itself (`STYLE_OVERRIDE_CATEGORIES`
/// in `style.ts`): its marker, line and fill keys that are neither a
/// color nor an opacity a contrast check reads. A type takes those of its
/// categories as presentation attributes.
pub(crate) const OVERRIDES: [Key; 8] = [
    Key::MarkerStyle,
    Key::MarkerSize,
    Key::MarkerFilled,
    Key::LineStyle,
    Key::LineWidth,
    Key::FillOpacity,
    Key::FillPatternOpacity,
    Key::FillStyle,
];

/// Whether `name` is a style setting an object writes on itself, which a
/// reference in it follows (`Planned::style_overrides`).
pub(crate) fn is_override(name: &str) -> bool {
    (OVERRIDES.into_iter()).any(|k| k.name().eq_ignore_ascii_case(name))
}

/// The error for a style override attribute `a` of element `n` written
/// as literal text its key can't take; none for another attribute.
pub(crate) fn override_error(d: &Dast, a: crate::dast::AttrId) -> Option<crate::Error> {
    let name = d.attr_name(a);
    let key = OVERRIDES
        .into_iter()
        .find(|k| k.name().eq_ignore_ascii_case(name))?;
    let mut text = String::new();
    for &c in d.attr_children(a) {
        match d.kind(c) {
            NodeKind::Text => text.push_str(d.str(c)),
            _ => return None,
        }
    }
    let takes = checked_value(key, &text, false).err()?;
    Some(crate::Error::BadStyleValue {
        attr: name.to_string(),
        text: text.trim().to_string(),
        takes: takes.to_string(),
    })
}

/// The style value `text` written for `key`, or, when the DoenetML shows
/// the key can't take it, what it takes: a keyword it doesn't know, text
/// where it reads a number or a flag, an opacity outside 0 to 1, a
/// negative width or size, or text that is no color. Such a value is an
/// error at the attribute, and the style keeps its own (DIAGNOSTICS-2.8,
/// #3072). Text written empty is left to [`parse_value`].
pub(crate) fn checked_value(key: Key, text: &str, lower: bool) -> Result<Val, &'static str> {
    let t = text.trim();
    if t.is_empty() {
        return Ok(parse_value(key, text, lower));
    }
    match key.kind() {
        table::Kind::Number => {
            let n: f64 = t.parse().map_err(|_| "a number")?;
            if n.is_nan() {
                return Err("a number");
            }
            match key {
                Key::LineOpacity
                | Key::MarkerOpacity
                | Key::FillOpacity
                | Key::FillPatternOpacity
                    if !(0.0..=1.0).contains(&n) =>
                {
                    Err("a number from 0 to 1")
                }
                Key::LineWidth | Key::MarkerSize if n < 0.0 => Err("a number 0 or more"),
                _ => Ok(Val::Num(n)),
            }
        }
        table::Kind::Boolean => match t.to_ascii_lowercase().as_str() {
            "true" | "false" => Ok(parse_value(key, text, lower)),
            _ => Err("true or false"),
        },
        table::Kind::Text => {
            let lowered = t.to_ascii_lowercase();
            if let Some(takes) = keywords(key) {
                return if takes.contains(&lowered.as_str()) {
                    Ok(parse_value(key, text, lower))
                } else {
                    Err(keyword_list(key))
                };
            }
            if is_color_key(key) && color::parse(t).is_none() {
                return Err("a color: a CSS color name, a hex color, rgb(), hsl() or lch()");
            }
            Ok(parse_value(key, text, lower))
        }
    }
}

/// The keywords a keyword key takes, lowercased; none for another key.
pub(crate) fn keywords(key: Key) -> Option<&'static [&'static str]> {
    Some(match key {
        Key::MarkerStyle => &[
            "circle",
            "square",
            "triangle",
            "triangleup",
            "triangledown",
            "triangleleft",
            "triangleright",
            "diamond",
            "cross",
            "plus",
        ],
        Key::LineStyle => &["solid", "dashed", "dotted"],
        Key::FillStyle => &[
            "solid",
            "horizontal",
            "vertical",
            "diagonal",
            "backdiagonal",
            "dots",
            "diamonds",
        ],
        _ => return None,
    })
}

/// What a keyword key takes, as a diagnostic says it.
fn keyword_list(key: Key) -> &'static str {
    match key {
        Key::MarkerStyle => {
            "one of circle, square, triangle, triangleUp, triangleDown, triangleLeft, triangleRight, diamond, cross, plus"
        }
        Key::LineStyle => "one of solid, dashed, dotted",
        _ => "one of solid, horizontal, vertical, diagonal, backDiagonal, dots, diamonds",
    }
}

/// Whether `key` holds a color (not a word naming one).
fn is_color_key(key: Key) -> bool {
    let name = key.name();
    name.contains("Color") && !name.contains("Word")
}

/// A style value written as `text`: a number, a flag, or text, lowercased
/// as a `<styleDefinition>` lowercases every text (`lower`) or as a
/// component lowercases the keys that ask for it.
pub(crate) fn parse_value(key: Key, text: &str, lower: bool) -> Val {
    match key.kind() {
        table::Kind::Number => Val::Num(text.trim().parse().unwrap_or(f64::NAN)),
        table::Kind::Boolean => Val::Bool(!text.trim().eq_ignore_ascii_case("false")),
        table::Kind::Text => Val::Str(if lower || key.lowercased() {
            text.to_lowercase()
        } else {
            text.to_string()
        }),
    }
}

/// PreFigure's marker warning, decided from the source alone (CORE-REQUESTS
/// row 187): in a graph written `renderer="prefigure"`, not inside another
/// graph, a point drawn with a triangle marker is drawn as a diamond
/// (`doenet-w0093`), a warning at the point. Its marker is its own
/// `markerStyle`, else its style number's in its scope; a style number
/// given by reference is the run's, so warns of nothing (ADR 0013), as
/// does a point hidden as written; and a field drawn with a dashed or
/// dotted line or an opacity, whose marks PreFigure draws solid
/// (`doenet-w0175`) and opaque (`doenet-w0280`), a warning at the
/// attribute, or at the field where a style definition gives it. Every other marker, line and fill style
/// a style takes is one PreFigure draws (`doenet-w0091`, `w0092`,
/// `w0094` reach none).
pub(crate) fn prefigure_style_warnings(d: &Dast, tables: &StyleTables, out: &mut Sink) {
    struct At<'a> {
        scope: &'a Scope,
        /// The style number around, `None` once one is given by reference.
        number: Option<Option<f64>>,
        hidden: bool,
        /// Inside a graph PreFigure draws; inside any graph.
        drawn: bool,
        graph: bool,
    }
    fn flag(d: &Dast, n: NodeId, name: &str) -> bool {
        matches!(literal(d, n, name), Some(Ok(t)) if matches!(t.trim().to_ascii_lowercase().as_str(), "" | "true"))
    }
    fn walk(d: &Dast, n: NodeId, tables: &StyleTables, at: &At<'_>, out: &mut Sink) {
        for &c in d.children(n) {
            if d.kind(c) != NodeKind::Element {
                continue;
            }
            let ty = element_type(d, c);
            let tag = ty.map_or("", |t| t.tag());
            let number = match (at.number, literal(d, c, "styleNumber")) {
                (None, _) => None,
                (_, Some(Err(()))) => None,
                (_, Some(Ok(t))) => match t.trim().parse::<f64>().ok().map(f64::round) {
                    // A 0 on what draws is read as not written.
                    Some(v) if v != 0.0 || !ty.is_some_and(|t| t.draws_in_style_colors()) => {
                        Some(Some(v))
                    }
                    _ => at.number,
                },
                (Some(k), None) => Some(k),
            };
            let drawn = if tag == "graph" && !at.graph {
                matches!(literal(d, c, "renderer"), Some(Ok(t)) if t.trim().eq_ignore_ascii_case("prefigure"))
            } else {
                at.drawn
            };
            let inner = At {
                scope: tables.scope(c).unwrap_or(at.scope),
                number,
                hidden: at.hidden || flag(d, c, "hide"),
                drawn,
                graph: at.graph || tag == "graph",
            };
            if inner.drawn
                && !inner.hidden
                && matches!(tag, "point" | "endpoint" | "equilibriumPoint")
                && let Some(n) = inner.number
            {
                let own = match literal(d, c, "markerStyle") {
                    Some(Ok(t)) if !t.trim().is_empty() => Some(t.trim().to_string()),
                    Some(Err(())) => None,
                    _ => inner
                        .scope
                        .style(n.unwrap_or(1.0))
                        .text(Key::MarkerStyle)
                        .map(str::to_string),
                };
                if let Some(marker) = own.filter(|m| m.to_ascii_lowercase().starts_with("triangle"))
                {
                    let subject = match literal(d, c, "name") {
                        Some(Ok(name)) => format!("<{tag}> ({})", name.trim()),
                        _ => format!("<{tag}>"),
                    };
                    let message = format!(
                        "{subject}: marker style '{marker}' mapped to PreFigure style 'diamond'."
                    );
                    out.warning("doenet-w0093", Some(c), message)
                        .args(vec![("subject", subject), ("markerStyle", marker)]);
                }
            }
            // A field's marks are drawn solid (`doenet-w0175`).
            if inner.drawn
                && !inner.hidden
                && matches!(tag, "slopeField" | "vectorField")
                && let Some(n) = inner.number
            {
                let line = match literal(d, c, "lineStyle") {
                    Some(Ok(t)) if !t.trim().is_empty() => Some(t.trim().to_string()),
                    Some(Err(())) => None,
                    _ => inner
                        .scope
                        .style(n.unwrap_or(1.0))
                        .text(Key::LineStyle)
                        .map(str::to_string),
                };
                if let Some(line) =
                    line.filter(|l| matches!(l.to_ascii_lowercase().as_str(), "dashed" | "dotted"))
                {
                    let subject = match literal(d, c, "name") {
                        Some(Ok(name)) => format!("<{tag}> ({})", name.trim()),
                        _ => format!("<{tag}>"),
                    };
                    let message = format!(
                        "{subject}: PreFigure draws a field's marks as solid lines; `lineStyle` '{line}' is ignored."
                    );
                    let said = out
                        .warning("doenet-w0175", Some(c), message)
                        .args(vec![("subject", subject), ("lineStyle", line)]);
                    if d.attr_peek(c, "lineStyle").is_some() {
                        said.attribute("lineStyle");
                    }
                }
                // And opaque, whatever opacity it is given (`doenet-w0280`),
                // one written on it or in a `<styleDefinition>`; a style's
                // own is no one's request.
                let own = match literal(d, c, "lineOpacity") {
                    Some(Ok(t)) if !t.trim().is_empty() => t.trim().parse::<f64>().ok(),
                    Some(Err(())) => None,
                    _ => {
                        let style = inner.scope.style(n.unwrap_or(1.0));
                        style
                            .at(Key::LineOpacity)
                            .and_then(|_| style.number(Key::LineOpacity))
                    }
                };
                if let Some(opacity) = own.filter(|&v| v < 1.0) {
                    let subject = match literal(d, c, "name") {
                        Some(Ok(name)) => format!("<{tag}> ({})", name.trim()),
                        _ => format!("<{tag}>"),
                    };
                    let message = format!(
                        "{subject}: PreFigure draws a field's marks opaque; `lineOpacity` {opacity} is ignored."
                    );
                    let said = out.warning("doenet-w0280", Some(c), message).args(vec![
                        ("subject", subject),
                        ("lineOpacity", opacity.to_string()),
                    ]);
                    if d.attr_peek(c, "lineOpacity").is_some() {
                        said.attribute("lineOpacity");
                    }
                }
            }
            walk(d, c, tables, &inner, out);
        }
    }
    // The fallback table is made only for a document with no root scope.
    let fallback;
    let root = match tables.scope(Dast::ROOT) {
        Some(scope) => scope,
        None => {
            fallback = StyleTables::fallback();
            &fallback
        }
    };
    let at = At {
        scope: root,
        number: Some(None),
        hidden: false,
        drawn: false,
        graph: false,
    };
    walk(d, Dast::ROOT, tables, &at, out);
}

/// Whether `attr` is a style's setting of one value (`markerSize`,
/// `lineColor`), a flag aside: written with no value, a flag is on.
pub(crate) fn is_setting(attr: &str) -> bool {
    Key::of(attr).is_some_and(|k| k.kind() != table::Kind::Boolean)
}
