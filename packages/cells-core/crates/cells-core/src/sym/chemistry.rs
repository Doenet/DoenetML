//! Chemistry: the periodic table `<atom>` and `<ion>` read, and the texts,
//! expressions and orbital diagrams the chemistry components compute from
//! it, as the current core's `components/chemistry/` and
//! `utils/chemistry.ts` compute them.
//!
//! The table is the current core's own data, `@doenet/static-assets`'
//! `src/data/atom-database.csv`, embedded when the crate compiles
//! (`include_str!`) and parsed once, on first use. Every lookup runs in the
//! tick as one symbolic instruction ([`SymKind::Chem`](crate::program::SymKind::Chem)),
//! so an atom whose number follows an input follows it.
//!
//! An orbital diagram is one text (a string id): its rows as the current
//! core's `value` is, JSON, `[{"orbitalText":"1s","boxes":["UD"]}]`, so two
//! equal diagrams are one id and a renderer parses it as the current core's
//! state.

use std::sync::OnceLock;

use math_expressions as me;
use me::Expr;
use serde_json::{Value, json};

use super::{Engine, Handle};
use crate::program::{MISSING, Texts, is_missing};

/// The current core's periodic table, as it ships it.
const ATOM_DATABASE: &str = include_str!("../../../../../static-assets/src/data/atom-database.csv");

/// How many elements the table holds.
pub(crate) const ELEMENTS: usize = 118;

/// What the current core writes where an atom or an ion names no element
/// (`chemistry-invalid-symbol`, in English).
const INVALID_SYMBOL: &str = "Invalid Chemical Symbol";
/// What it writes for charges that make no compound
/// (`chemistry-invalid-ionic-compound`).
const INVALID_COMPOUND: &str = "Invalid Ionic Compound";

/// The most rows an `<orbitalDiagramInput>` holds, as the current core's
/// `addRow` caps them.
pub(crate) const MAX_ROWS: usize = 20;
/// The most boxes a row holds (`addBox`).
pub(crate) const MAX_BOXES: usize = 17;
/// The most arrows a box holds (`addUpArrow`).
pub(crate) const MAX_ARROWS: usize = 3;
/// How many boxes' arrows one number holds ([`pack`]): a box's code is
/// below 27, and 27 to the 9th is a whole number a cell holds exactly.
pub(crate) const BOXES_PER_PACK: usize = 9;
/// The cells of one row of an `<orbitalDiagramInput>`'s state: its label,
/// how many boxes it holds, then its boxes' arrows, packed ([`pack`]).
pub(crate) const ROW_CELLS: usize = 2 + MAX_BOXES.div_ceil(BOXES_PER_PACK);

/// One element: a row of the table, typed as `getDataForAtom` types it
/// (a number column that is blank or `#N/A` is NaN).
#[derive(Debug, Clone)]
pub(crate) struct Element {
    pub(crate) name: String,
    pub(crate) symbol: String,
    pub(crate) group: f64,
    pub(crate) atomic_mass: f64,
    pub(crate) phase_at_stp: String,
    pub(crate) charge_of_common_ion: f64,
    pub(crate) metal_category: String,
    pub(crate) group_name: String,
    pub(crate) period: f64,
    pub(crate) ionization_energy: f64,
    pub(crate) melting_point: f64,
    pub(crate) boiling_point: f64,
    pub(crate) atomic_radius: f64,
    pub(crate) density: f64,
    pub(crate) electronegativity: f64,
    pub(crate) electron_configuration: String,
}

/// The fields of one line of the table, each unquoted.
fn fields(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    for c in line.chars() {
        match c {
            '"' => quoted = !quoted,
            ',' if !quoted => out.push(std::mem::take(&mut cur)),
            c => cur.push(c),
        }
    }
    out.push(cur);
    out
}

/// A number column as JavaScript's `Number` reads it: blank and `#N/A`
/// are NaN.
fn number(field: &str) -> f64 {
    let t = field.trim();
    if t.is_empty() {
        return f64::NAN;
    }
    t.parse().unwrap_or(f64::NAN)
}

/// Every element, by atomic number less one.
pub(crate) fn elements() -> &'static [Element] {
    static TABLE: OnceLock<Vec<Element>> = OnceLock::new();
    TABLE.get_or_init(|| {
        ATOM_DATABASE
            .lines()
            .skip(1)
            .filter(|l| !l.trim().is_empty())
            .map(|line| {
                let f = fields(line.trim_end_matches('\r'));
                let s = |k: usize| f.get(k).cloned().unwrap_or_default();
                let n = |k: usize| number(f.get(k).map_or("", String::as_str));
                Element {
                    name: s(1),
                    symbol: s(2),
                    group: n(3),
                    atomic_mass: n(4),
                    phase_at_stp: s(5),
                    charge_of_common_ion: n(6),
                    metal_category: s(7),
                    group_name: s(8),
                    period: n(9),
                    ionization_energy: n(10),
                    melting_point: n(11),
                    boiling_point: n(12),
                    atomic_radius: n(13),
                    density: n(14),
                    electronegativity: n(15),
                    electron_configuration: s(16),
                }
            })
            .collect()
    })
}

/// The element of atomic number `n`: none for anything but a whole number
/// from 1 to [`ELEMENTS`].
pub(crate) fn element(n: f64) -> Option<&'static Element> {
    if n.fract() != 0.0 || !(1.0..=ELEMENTS as f64).contains(&n) {
        return None;
    }
    elements().get(n as usize - 1)
}

/// The atomic number of the element whose symbol is `symbol`, in any case;
/// NaN for none.
pub(crate) fn number_of_symbol(symbol: &str) -> f64 {
    let s = symbol.trim();
    elements()
        .iter()
        .position(|e| e.symbol.eq_ignore_ascii_case(s))
        .map_or(f64::NAN, |k| (k + 1) as f64)
}

/// A column of the table, or a value computed from one row alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Column {
    /// The element's atomic number; the blank where it names none
    /// (VALUES-2.3, #5524).
    AtomicNumber,
    /// The element's name.
    Name,
    /// The element's symbol.
    Symbol,
    /// The element's group in the table.
    Group,
    /// The element's atomic mass.
    AtomicMass,
    /// The element's phase at standard temperature and pressure.
    PhaseAtStp,
    /// The charge of the element's common ion.
    ChargeOfCommonIon,
    /// Metal, non metal or metalloid.
    MetalCategory,
    /// The name of the element's group.
    GroupName,
    /// The element's period.
    Period,
    /// The element's first ionization energy.
    IonizationEnergy,
    /// The element's melting point.
    MeltingPoint,
    /// The element's boiling point.
    BoilingPoint,
    /// The element's atomic radius.
    AtomicRadius,
    /// The element's density.
    Density,
    /// The element's electronegativity.
    Electronegativity,
    /// The configuration, read as math (a math cell).
    ElectronConfiguration,
    /// The orbital diagram of the configuration (a text).
    OrbitalDiagram,
    /// The atom as math: its symbol, one symbol (a math cell).
    Math,
    /// The atom as LaTeX: `\text{H}`.
    Latex,
    /// The atom as text: its symbol.
    Text,
}

/// What one chemistry instruction computes ([`SymKind::Chem`](crate::program::SymKind::Chem)).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Chem {
    /// The atomic number of the element whose symbol is input 0's text.
    NumberOfSymbol,
    /// A column of the element whose atomic number is input 0.
    Datum(Column),
    /// What an ion of the element input 0 with charge input 1 is.
    Ion(IonPart),
    /// What the ionic compound of two ions is: inputs (number, charge) of
    /// the first, then of the second.
    Compound(CompoundPart),
    /// An electron configuration's LaTeX, from its math (input 0).
    ConfigLatex,
    /// An electron configuration's text, from its math (input 0).
    ConfigText,
    /// One row of an orbital diagram input as the diagram's JSON object:
    /// inputs its label (a text), how many boxes, then its boxes' arrows
    /// packed ([`pack`]), [`ROW_CELLS`] in all.
    DiagramRow,
    /// An orbital diagram input's diagram: input 0 how many rows, then
    /// [`MAX_ROWS`] rows' texts ([`Chem::DiagramRow`]), as the JSON array of
    /// the first so many, the last first when `reversed` (its `rows`).
    Diagram {
        /// The rows from the top, as drawn.
        reversed: bool,
    },
    /// How many rows an orbital diagram input shows of a diagram (input 0,
    /// its JSON): one where it is no diagram.
    RowCount,
    /// Cell `cell` of row `row` of the diagram input 0 is, as an orbital
    /// diagram input's grid holds it ([`ROW_CELLS`]); its label the word of
    /// input 1 in that place, where there is one.
    GridCell {
        /// The row, from 0.
        row: u8,
        /// The cell in it; 0 is its label.
        cell: u8,
    },
}

/// What of an ion [`Chem::Ion`] computes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IonPart {
    /// The ion as text: `Fe^(2+)`.
    Text,
    /// The ion as LaTeX: `\text{Fe}^{2+}`.
    Latex,
    /// The ion's name: `Iron (II)`.
    Name,
    /// A math cell.
    Math,
}

/// What of a compound [`Chem::Compound`] computes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CompoundPart {
    /// The compound as text: `Li_2 O`.
    Text,
    /// The compound as LaTeX: `\text{Li}_{2} \text{O}`.
    Latex,
    /// A math cell.
    Math,
}

impl Chem {
    /// How many inputs it reads.
    pub const fn arity(self) -> usize {
        match self {
            Chem::NumberOfSymbol | Chem::Datum(_) | Chem::ConfigLatex | Chem::ConfigText => 1,
            Chem::RowCount => 1,
            Chem::Ion(_) | Chem::GridCell { .. } => 2,
            Chem::Compound(_) => 4,
            Chem::DiagramRow => ROW_CELLS,
            Chem::Diagram { .. } => 1 + MAX_ROWS,
        }
    }

    /// Whether its output is a string id.
    pub const fn makes_text(self) -> bool {
        match self {
            Chem::Datum(c) => matches!(
                c,
                Column::Name
                    | Column::Symbol
                    | Column::PhaseAtStp
                    | Column::MetalCategory
                    | Column::GroupName
                    | Column::OrbitalDiagram
                    | Column::Latex
                    | Column::Text
            ),
            Chem::Ion(p) => !matches!(p, IonPart::Math),
            Chem::Compound(p) => !matches!(p, CompoundPart::Math),
            Chem::ConfigLatex | Chem::ConfigText | Chem::DiagramRow | Chem::Diagram { .. } => true,
            Chem::GridCell { cell, .. } => cell == 0,
            Chem::NumberOfSymbol | Chem::RowCount => false,
        }
    }

    /// Whether its output is an expression handle.
    pub const fn makes_math(self) -> bool {
        matches!(
            self,
            Chem::Datum(Column::ElectronConfiguration | Column::Math)
                | Chem::Ion(IonPart::Math)
                | Chem::Compound(CompoundPart::Math)
        )
    }
}

/// Runs `f` over its inputs `v`: a number, a string id it interns, or an
/// expression handle, as [`Chem::makes_text`] and [`Chem::makes_math`]
/// say. Without the document's strings, a text is missing.
pub(crate) fn run(
    (f, language): (Chem, u16),
    engine: &mut Engine,
    texts: Option<&mut Texts>,
    v: &[f64],
) -> f64 {
    let text_of = |texts: &Option<&mut Texts>, x: f64| -> Option<String> {
        if is_missing(x) {
            return None;
        }
        texts.as_deref().and_then(|t| t.get(x)).map(str::to_string)
    };
    let words = engine.words();
    let local = Local(words.as_deref().map(|w| w.at(language)));
    let made: Made = match f {
        Chem::NumberOfSymbol => {
            return text_of(&texts, v[0]).map_or(f64::NAN, |s| number_of_symbol(&s));
        }
        Chem::Datum(c) => datum(c, element(v[0]), &local),
        Chem::Ion(p) => ion(p, element(v[0]), v[1], &local),
        Chem::Compound(p) => compound(p, (element(v[0]), v[1]), (element(v[2]), v[3]), &local),
        Chem::ConfigLatex | Chem::ConfigText => {
            let h = (!v[0].is_nan()).then(|| Handle::from_value(v[0]));
            let text = match h {
                None => crate::document::table::BLANK.to_string(),
                Some(h) if f == Chem::ConfigLatex => {
                    engine.latex(h).replace("\\,", "").replace("\\cdot", "~")
                }
                Some(h) => super::display::super_subscripts_to_unicode(&engine.text(h))
                    .replace(' ', "")
                    .replace('*', " "),
            };
            Made::Text(Some(text))
        }
        Chem::DiagramRow => {
            let label = text_of(&texts, v[0]).unwrap_or_default();
            let n = count(v[1], MAX_BOXES);
            let boxes: Vec<String> = unpack(&v[2..ROW_CELLS])
                .into_iter()
                .take(n)
                .map(arrows)
                .collect();
            Made::Text(Some(row_json(&label, &boxes)))
        }
        Chem::Diagram { reversed } => {
            let n = count(v[0], MAX_ROWS);
            let mut rows: Vec<String> = v[1..1 + n]
                .iter()
                .map(|&r| text_of(&texts, r).unwrap_or_else(|| row_json("", &[])))
                .collect();
            if reversed {
                rows.reverse();
            }
            Made::Text(Some(format!("[{}]", rows.join(","))))
        }
        Chem::RowCount => Made::Number(grid_rows(text_of(&texts, v[0]).as_deref()).len() as f64),
        Chem::GridCell { row, cell } => {
            let rows = grid_rows(text_of(&texts, v[0]).as_deref());
            let (row, cell) = (usize::from(row), usize::from(cell));
            let found = rows.get(row);
            if cell == 0 {
                let named = text_of(&texts, v[1]).unwrap_or_default();
                let label = found.map(|(own, _)| named.split_whitespace().nth(row).unwrap_or(own));
                Made::Text(Some(label.unwrap_or_default().to_string()))
            } else {
                let codes: Vec<f64> = found
                    .map(|(_, boxes)| boxes.iter().map(|b| box_code(b)).collect())
                    .unwrap_or_default();
                Made::Number(match cell {
                    1 => codes.len() as f64,
                    k => pack(&codes)[k - 2],
                })
            }
        }
    };
    match made {
        Made::Number(x) => x,
        Made::Text(None) | Made::Math(None) => MISSING,
        Made::Text(Some(s)) => texts.map_or(MISSING, |t| t.intern(&s)),
        Made::Math(Some(e)) => engine.store(e).to_value(),
    }
}

/// What a lookup made, before a text is interned or an expression stored.
enum Made {
    Number(f64),
    Text(Option<String>),
    Math(Option<Expr>),
}

/// A count read from a cell: a whole number from 0 to `max`.
fn count(x: f64, max: usize) -> usize {
    if x.is_finite() && x > 0.0 {
        (x.floor() as usize).min(max)
    } else {
        0
    }
}

/// The expression the current core's tree `ast` is; the blank for one
/// it cannot read.
fn from_ast(ast: &Value) -> Expr {
    me::expr::serde::try_from_js(ast).unwrap_or(Expr::Blank)
}

/// The words the chemistry tags show in the document's language, from the
/// host's (`element-name.*`, `element-anion-name.*`,
/// `ion-name-oxidation-state`, `chemistry-invalid-*`, #5573); English
/// without them.
struct Local<'a>(Option<&'a crate::Words>);

impl Local<'_> {
    fn word(&self, id: &str) -> Option<&str> {
        self.0.and_then(|w| w.get(id))
    }

    /// Whether the host gave the chemistry words.
    fn given(&self) -> bool {
        self.word("element-name.h").is_some()
    }

    /// The element's name.
    fn name(&self, e: &Element) -> String {
        let id = format!("element-name.{}", e.symbol.to_ascii_lowercase());
        self.word(&id)
            .map_or_else(|| e.name.clone(), str::to_string)
    }

    /// The name of an anion of the element: one of its own, where the
    /// language has one, else the element's.
    fn anion(&self, e: &Element) -> String {
        if self.given() {
            let id = format!("element-anion-name.{}", e.symbol.to_ascii_lowercase());
            return self.word(&id).map_or_else(|| self.name(e), str::to_string);
        }
        anion_name(&e.symbol).map_or_else(|| e.name.clone(), str::to_string)
    }

    /// A metal's ion named with its oxidation state, `numeral`.
    fn oxidation(&self, name: &str, numeral: &str) -> String {
        use crate::words::Piece;
        match self.word("ion-name-oxidation-state[name-numeral]") {
            Some(t) => crate::words::pieces(t)
                .into_iter()
                .map(|p| match p {
                    Piece::Text(t) => t,
                    Piece::Name => name,
                    Piece::Number => numeral,
                })
                .collect(),
            None => format!("{name} ({numeral})"),
        }
    }

    fn invalid_symbol(&self) -> &str {
        self.word("chemistry-invalid-symbol")
            .unwrap_or(INVALID_SYMBOL)
    }

    fn invalid_compound(&self) -> &str {
        self.word("chemistry-invalid-ionic-compound")
            .unwrap_or(INVALID_COMPOUND)
    }
}

/// `[\text{what}]`, `[what]`: what an invalid atom, ion or compound shows.
fn invalid(what: &str, latex: bool) -> String {
    if latex {
        format!("[\\text{{{what}}}]")
    } else {
        format!("[{what}]")
    }
}

fn datum(c: Column, e: Option<&Element>, local: &Local<'_>) -> Made {
    // What the table has nothing for is a blank, a number and a text
    // alike (VALUES-2.3, #5523).
    let text = |f: fn(&Element) -> &str| {
        Made::Text(e.map(f).filter(|t| !t.is_empty()).map(str::to_string))
    };
    let num =
        |f: fn(&Element) -> f64| Made::Number(e.map(f).filter(|x| !x.is_nan()).unwrap_or(MISSING));
    match c {
        Column::AtomicNumber => Made::Number(e.map_or(MISSING, |e| {
            let at = elements().iter().position(|x| std::ptr::eq(x, e));
            at.map_or(MISSING, |k| (k + 1) as f64)
        })),
        Column::Name => Made::Text(e.map(|e| local.name(e)).filter(|t| !t.is_empty())),
        Column::Symbol => text(|e| &e.symbol),
        Column::PhaseAtStp => text(|e| &e.phase_at_stp),
        Column::MetalCategory => text(|e| &e.metal_category),
        Column::GroupName => text(|e| &e.group_name),
        Column::Group => num(|e| e.group),
        Column::AtomicMass => num(|e| e.atomic_mass),
        Column::ChargeOfCommonIon => num(|e| e.charge_of_common_ion),
        Column::Period => num(|e| e.period),
        Column::IonizationEnergy => num(|e| e.ionization_energy),
        Column::MeltingPoint => num(|e| e.melting_point),
        Column::BoilingPoint => num(|e| e.boiling_point),
        Column::AtomicRadius => num(|e| e.atomic_radius),
        Column::Density => num(|e| e.density),
        Column::Electronegativity => num(|e| e.electronegativity),
        Column::ElectronConfiguration => {
            Made::Math(e.map(|e| config_expr(&e.electron_configuration)))
        }
        Column::OrbitalDiagram => {
            Made::Text(e.and_then(|e| orbital_diagram(&e.electron_configuration)))
        }
        Column::Math => Made::Math(Some(match e {
            Some(e) => Expr::Sym(me::Sym::new(&e.symbol)),
            None => Expr::Blank,
        })),
        Column::Latex => Made::Text(Some(match e {
            Some(e) => format!("\\text{{{}}}", e.symbol),
            None => invalid(local.invalid_symbol(), true),
        })),
        Column::Text => Made::Text(Some(match e {
            Some(e) => e.symbol.clone(),
            None => invalid(local.invalid_symbol(), false),
        })),
    }
}

/// A configuration as the current core reads it (`me.fromText`).
fn config_expr(config: &str) -> Expr {
    let mut engine = Engine::new();
    let h = engine.math_of_text(config);
    engine.expr(h).clone()
}

/// The orbital diagram of a configuration (`1s^2 2s^2 2p^4`), as the
/// current core's `electronConfigurationToOrbitalDiagram` makes it: a row
/// per sublevel, its boxes filled one arrow each before any takes two.
/// None for a configuration it cannot read.
pub(crate) fn orbital_diagram(config: &str) -> Option<String> {
    let mut rows = Vec::new();
    for piece in config.split_whitespace() {
        let (level_shell, n) = piece.split_once('^')?;
        let shell = level_shell.chars().last()?;
        let level: u32 = level_shell[..level_shell.len() - shell.len_utf8()]
            .parse()
            .ok()?;
        let n: usize = n.parse().ok()?;
        let n_boxes = match shell {
            's' => 1,
            'p' => 3,
            'd' => 5,
            'f' => 7,
            _ => return None,
        };
        if level == 0 || n == 0 {
            return None;
        }
        let boxes: Vec<String> = (0..n_boxes)
            .map(|i| {
                if i >= n {
                    ""
                } else if n <= i + n_boxes {
                    "U"
                } else {
                    "UD"
                }
                .to_string()
            })
            .collect();
        rows.push(row_json(&format!("{level}{shell}"), &boxes));
    }
    Some(format!("[{}]", rows.join(",")))
}

/// One row of a diagram as the current core's JSON writes it.
pub(crate) fn row_json(label: &str, boxes: &[String]) -> String {
    format!(
        "{{\"orbitalText\":{},\"boxes\":{}}}",
        json!(label),
        json!(boxes)
    )
}

/// A diagram as rows of a label and boxes, from its JSON; none for text
/// that is no diagram.
pub(crate) fn diagram_rows(text: &str) -> Option<Vec<(String, Vec<String>)>> {
    let v: Value = serde_json::from_str(text).ok()?;
    v.as_array()?
        .iter()
        .map(|row| {
            let label = row.get("orbitalText")?.as_str()?.to_string();
            let boxes = row
                .get("boxes")?
                .as_array()?
                .iter()
                .map(|b| b.as_str().map(str::to_string))
                .collect::<Option<Vec<_>>>()?;
            Some((label, boxes))
        })
        .collect()
}

/// The rows an orbital diagram input's grid holds of a diagram: rows,
/// boxes and arrows past the grid's dropped, and one empty row for what is
/// no diagram.
pub(crate) fn grid_rows(diagram: Option<&str>) -> Vec<(String, Vec<String>)> {
    let mut rows = diagram.and_then(diagram_rows).unwrap_or_default();
    if rows.is_empty() {
        rows.push((String::new(), Vec::new()));
    }
    rows.truncate(MAX_ROWS);
    for (_, boxes) in &mut rows {
        boxes.truncate(MAX_BOXES);
        for b in boxes.iter_mut() {
            b.truncate(MAX_ARROWS);
        }
    }
    rows
}

/// The diagram of rows written as the current core's sugar for an
/// `<orbitalDiagram>`'s children reads them, each piece of text one row
/// (`(u,d, e, d) (e)`): a tuple of boxes or one box, each box `u`, `d`,
/// `e` (empty) or a product of `u`s and `d`s (`ud`, `u d`, `u*d`), in any
/// case; anything else an empty box. `labels`, split at spaces, name
/// the rows in order.
pub(crate) fn diagram_of_sugar(pieces: &[String], labels: Option<&str>) -> String {
    let labels: Vec<&str> = labels.unwrap_or("").split_whitespace().collect();
    let box_of = |entry: &str| sugar_box(entry).unwrap_or_default();
    let rows: Vec<String> = pieces
        .iter()
        .enumerate()
        .map(|(k, piece)| {
            let piece = piece.trim();
            let inner = piece
                .strip_prefix('(')
                .and_then(|p| p.strip_suffix(')'))
                .unwrap_or(piece);
            let boxes: Vec<String> = inner.split(',').map(box_of).collect();
            row_json(labels.get(k).copied().unwrap_or(""), &boxes)
        })
        .collect();
    if rows.is_empty() {
        return empty_diagram();
    }
    format!("[{}]", rows.join(","))
}

/// The arrows of one entry of a row written as sugar: `u`, `d`, `ud` or
/// `du` (a product of them, `u d`, `u*d`, in any case), or none for `e`
/// or nothing; None for an entry that is no box (`x`, `uu`, `ue`), which
/// is drawn empty (orbitalDiagram.not-a-box, #5531).
pub(crate) fn sugar_box(entry: &str) -> Option<String> {
    let factors: String = entry
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '*')
        .collect::<String>()
        .to_uppercase();
    match factors.as_str() {
        "" | "E" => Some(String::new()),
        "U" | "D" | "UD" | "DU" => Some(factors),
        _ => None,
    }
}

/// The first entry of rows written as sugar ([`diagram_of_sugar`]) that
/// is no box ([`sugar_box`]), as written.
pub(crate) fn sugar_entry_no_box(pieces: &[String]) -> Option<String> {
    pieces.iter().find_map(|piece| {
        let piece = piece.trim();
        let inner = piece
            .strip_prefix('(')
            .and_then(|p| p.strip_suffix(')'))
            .unwrap_or(piece);
        inner
            .split(',')
            .find(|entry| sugar_box(entry).is_none())
            .map(|entry| entry.trim().to_string())
    })
}

/// Whether a row written as sugar holds an entry that is no box
/// ([`sugar_box`]).
pub(crate) fn sugar_has_no_box(pieces: &[String]) -> bool {
    pieces.iter().any(|piece| {
        let piece = piece.trim();
        let inner = piece
            .strip_prefix('(')
            .and_then(|p| p.strip_suffix(')'))
            .unwrap_or(piece);
        inner.split(',').any(|entry| sugar_box(entry).is_none())
    })
}

/// Text written as rows of a diagram, split into one piece per row: at
/// the spaces outside any bracket pair (`(u,d, e) (u)` is two rows), as a
/// list's children are split.
pub(crate) fn sugar_pieces(text: &str) -> Vec<String> {
    let mut pieces = Vec::new();
    let mut piece = String::new();
    let mut depth = 0usize;
    for c in text.chars() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            _ => {}
        }
        if c.is_whitespace() && depth == 0 {
            if !piece.is_empty() {
                pieces.push(std::mem::take(&mut piece));
            }
        } else {
            piece.push(c);
        }
    }
    if !piece.is_empty() {
        pieces.push(piece);
    }
    pieces
}

/// The diagram of one empty row, unlabeled: what a diagram with nothing
/// written is.
pub(crate) fn empty_diagram() -> String {
    format!("[{}]", row_json("", &[]))
}

/// The arrows a box holds, as the number a cell holds them: each arrow a
/// base-3 digit, the first the lowest, `U` 1 and `D` 2; 0 is no arrow.
pub(crate) fn box_code(arrows: &str) -> f64 {
    let mut code = 0.0;
    let mut place = 1.0;
    for c in arrows.chars().take(MAX_ARROWS) {
        let d = match c {
            'U' => 1.0,
            'D' => 2.0,
            _ => continue,
        };
        code += d * place;
        place *= 3.0;
    }
    code
}

/// The box codes `codes` ([`box_code`]) as the numbers a row's cells hold
/// them: [`BOXES_PER_PACK`] to a number, each a base-27 digit, the first
/// the lowest.
pub(crate) fn pack(codes: &[f64]) -> Vec<f64> {
    let mut packs = vec![0.0; MAX_BOXES.div_ceil(BOXES_PER_PACK)];
    for (b, &code) in codes.iter().take(MAX_BOXES).enumerate() {
        let code = if code.is_finite() && code > 0.0 {
            code.floor().min(26.0)
        } else {
            0.0
        };
        packs[b / BOXES_PER_PACK] += code * 27f64.powi((b % BOXES_PER_PACK) as i32);
    }
    packs
}

/// The box codes, [`MAX_BOXES`] of them, that the numbers `packs` hold
/// ([`pack`]).
pub(crate) fn unpack(packs: &[f64]) -> Vec<f64> {
    let mut codes = Vec::with_capacity(MAX_BOXES);
    for b in 0..MAX_BOXES {
        let x = packs.get(b / BOXES_PER_PACK).copied().unwrap_or(0.0);
        let x = if x.is_finite() && x > 0.0 {
            x as u64
        } else {
            0
        };
        codes.push(((x / 27u64.pow((b % BOXES_PER_PACK) as u32)) % 27) as f64);
    }
    codes
}

/// The arrows the box code `x` holds ([`box_code`]).
pub(crate) fn arrows(x: f64) -> String {
    let mut out = String::new();
    if !x.is_finite() || x < 0.0 {
        return out;
    }
    let mut code = x as u64;
    while code > 0 && out.len() < MAX_ARROWS {
        out.push(match code % 3 {
            1 => 'U',
            2 => 'D',
            _ => break,
        });
        code /= 3;
    }
    out
}

/// The charge as the current core writes it after a symbol: `+`, `-`,
/// `2+` (`k` its magnitude in a superscript); none for 0.
fn charge_suffix(charge: f64) -> Option<(String, bool)> {
    if charge == 1.0 {
        Some(("+".into(), false))
    } else if charge == -1.0 {
        Some(("-".into(), false))
    } else if charge < 0.0 {
        Some((format!("{}-", fmt(charge.abs())), true))
    } else if charge > 0.0 {
        Some((format!("{}+", fmt(charge.abs())), true))
    } else {
        None
    }
}

/// A number as JavaScript writes it.
fn fmt(x: f64) -> String {
    crate::sym::engine::number_text(x)
}

/// The Roman numeral of an oxidation state an ion's name carries.
fn numeral(charge: f64) -> Option<&'static str> {
    const NUMERALS: [&str; 8] = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII"];
    (charge.fract() == 0.0 && (1.0..=8.0).contains(&charge)).then(|| NUMERALS[charge as usize - 1])
}

/// The name of an anion of the element, where it has one of its own
/// (`chemistryWords.js`' `ELEMENT_ANION_NAME_WORDS`).
fn anion_name(symbol: &str) -> Option<&'static str> {
    Some(match symbol {
        "H" => "Hydride",
        "C" => "Carbide",
        "N" => "Nitride",
        "O" => "Oxide",
        "F" => "Fluoride",
        "P" => "Phosphide",
        "S" => "Sulfide",
        "Cl" => "Chloride",
        "Br" => "Bromide",
        "I" => "Iodide",
        "At" => "Astatide",
        "Ts" => "Tennesside",
        _ => return None,
    })
}

fn ion(p: IonPart, e: Option<&Element>, charge: f64, local: &Local<'_>) -> Made {
    let Some(e) = e else {
        return match p {
            IonPart::Text => Made::Text(Some(invalid(local.invalid_symbol(), false))),
            IonPart::Latex => Made::Text(Some(invalid(local.invalid_symbol(), true))),
            IonPart::Name => Made::Text(None),
            IonPart::Math => Made::Math(Some(Expr::Blank)),
        };
    };
    let suffix = charge_suffix(charge);
    match p {
        IonPart::Text => Made::Text(Some(match suffix {
            None => e.symbol.clone(),
            Some((s, false)) => format!("{}^{s}", e.symbol),
            Some((s, true)) => format!("{}^({s})", e.symbol),
        })),
        IonPart::Latex => Made::Text(Some(match suffix {
            None => format!("\\text{{{}}}", e.symbol),
            Some((s, false)) => format!("\\text{{{}}}^{s}", e.symbol),
            Some((s, true)) => format!("\\text{{{}}}^{{{s}}}", e.symbol),
        })),
        IonPart::Math => Made::Math(Some(match suffix {
            None => from_ast(&json!(e.symbol)),
            Some((s, _)) => from_ast(&json!(["^", e.symbol, s])),
        })),
        IonPart::Name => {
            let name = if charge < 0.0 {
                local.anion(e)
            } else {
                let number = number_of_symbol(&e.symbol);
                let metal = (3.0..=12.0).contains(&e.group)
                    || e.group == 101.0
                    || e.group == 102.0
                    || [13.0, 31.0, 49.0, 50.0, 81.0, 82.0, 83.0, 84.0].contains(&number);
                match numeral(charge) {
                    Some(n) if charge > 0.0 && metal => local.oxidation(&local.name(e), n),
                    _ => local.name(e),
                }
            };
            Made::Text(Some(name))
        }
    }
}

fn compound(
    p: CompoundPart,
    a: (Option<&Element>, f64),
    b: (Option<&Element>, f64),
    local: &Local<'_>,
) -> Made {
    let pieces = match (a, b) {
        ((Some(ea), ca), (Some(eb), cb)) if ca * cb < 0.0 => {
            let (n1, n2) = (cb.abs(), ca.abs());
            let g = gcd(n1, n2);
            Some([(ea, n1 / g), (eb, n2 / g)])
        }
        _ => None,
    };
    let Some(pieces) = pieces else {
        return match p {
            CompoundPart::Text => Made::Text(Some(invalid(local.invalid_compound(), false))),
            CompoundPart::Latex => Made::Text(Some(invalid(local.invalid_compound(), true))),
            CompoundPart::Math => Made::Math(Some(Expr::Blank)),
        };
    };
    match p {
        CompoundPart::Text => Made::Text(Some(
            pieces
                .iter()
                .map(|(e, n)| {
                    if *n > 1.0 {
                        format!("{}_{}", e.symbol, fmt(*n))
                    } else {
                        e.symbol.clone()
                    }
                })
                .collect::<Vec<_>>()
                .join(" "),
        )),
        CompoundPart::Latex => Made::Text(Some(
            pieces
                .iter()
                .map(|(e, n)| {
                    if *n > 1.0 {
                        format!("\\text{{{}}}_{{{}}}", e.symbol, fmt(*n))
                    } else {
                        format!("\\text{{{}}}", e.symbol)
                    }
                })
                .collect::<Vec<_>>()
                .join(" "),
        )),
        CompoundPart::Math => {
            let factors: Vec<Value> = pieces
                .iter()
                .map(|(e, n)| {
                    if *n > 1.0 {
                        json!(["_", e.symbol, n])
                    } else {
                        json!(e.symbol)
                    }
                })
                .collect();
            let mut ast = vec![json!("*")];
            ast.extend(factors);
            Made::Math(Some(from_ast(&Value::Array(ast))))
        }
    }
}

/// The greatest common divisor of two whole numbers; 1 when either is 0.
fn gcd(a: f64, b: f64) -> f64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    if a == 0.0 || b == 0.0 || a.fract() != 0.0 || b.fract() != 0.0 {
        return 1.0;
    }
    while b > 0.0 {
        (a, b) = (b, a % b);
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_the_current_cores() {
        let all = elements();
        assert_eq!(all.len(), ELEMENTS);
        assert_eq!(all[0].symbol, "H");
        assert_eq!(all[0].group_name, "");
        assert!(all[1].electronegativity.is_nan(), "#N/A is NaN");
        assert_eq!(all[117].symbol, "Og");
        assert_eq!(number_of_symbol("as"), 33.0);
        assert!(number_of_symbol("Xx").is_nan());
    }

    #[test]
    fn an_orbital_diagram_fills_each_box_before_pairing() {
        assert_eq!(
            orbital_diagram("1s^2 2s^2 2p^4").unwrap(),
            r#"[{"orbitalText":"1s","boxes":["UD"]},{"orbitalText":"2s","boxes":["UD"]},{"orbitalText":"2p","boxes":["UD","U","U"]}]"#
        );
        assert_eq!(
            orbital_diagram("1s^1").unwrap(),
            r#"[{"orbitalText":"1s","boxes":["U"]}]"#
        );
    }

    #[test]
    fn box_codes_round_trip() {
        for a in ["", "U", "D", "UD", "DU", "UUU", "DDD", "UDU"] {
            assert_eq!(arrows(box_code(a)), a);
        }
    }

    #[test]
    fn packed_boxes_round_trip() {
        let codes: Vec<f64> = (0..MAX_BOXES).map(|b| ((b * 7) % 27) as f64).collect();
        assert_eq!(unpack(&pack(&codes)), codes);
        assert!(pack(&[26.0; MAX_BOXES]).iter().all(|&x| x < 2f64.powi(53)));
    }
}
