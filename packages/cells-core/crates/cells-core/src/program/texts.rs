//! Text in the tick (ADR 0053): what an instruction reads of the document's
//! strings, and the one place one adds a string while the program runs.
//!
//! An operator may read any string a text cell names: a sort compares
//! texts, a join writes them out. Only a text-valued operator (the join of
//! a sequence's entries, a value's text, [`SymKind::Join`](super::SymKind::Join))
//! adds a string, and it interns it: equal text gets the id it already
//! has, so a text cell's id changes exactly when its text does, which the
//! recompute's change test and `Eq` on string ids both rely on. A string
//! added is appended to the session's runtime strings and never removed, so
//! the table grows by the distinct strings the document has made, never by
//! the ticks.
//!
//! What a student types into a text input is the one text that is not
//! interned ([`Typed`]): each keystroke is a text of its own, and interning
//! them would keep every one of them for the session. The input holds its
//! current text beside an id of its own, which a keystroke replaces.

use crate::fx::HashMap;
use crate::order::InOrder as _;

use crate::build::{ScopeId, TemplateSlot};
use crate::dast::{StrId, StringTable};
use crate::program::ValueType;
use crate::sym::{Engine, Handle};

/// The document's strings as a running program reads and adds to them:
/// the table, its index from text to canonical id, and the session's list
/// of strings added since load, which every later build appends to its own
/// table so each keeps its id.
pub struct Texts<'a> {
    /// Every string, by id.
    pub strings: &'a mut StringTable,
    /// Each string's canonical id, built on first `intern`.
    pub interned: &'a mut Option<HashMap<String, StrId>>,
    /// The strings added since load, in the order they were added.
    pub added: &'a mut Vec<String>,
    /// What students have typed ([`Typed`]), which [`Texts::get`] reads.
    pub typed: &'a Typed,
}

impl Texts<'_> {
    /// The same view, reborrowed for a call.
    pub fn reborrow(&mut self) -> Texts<'_> {
        Texts {
            strings: self.strings,
            interned: self.interned,
            added: self.added,
            typed: self.typed,
        }
    }

    /// The string text cell value `v` names; None for no string (NaN,
    /// missing, or no id of the table or of what was typed).
    pub fn get(&self, v: f64) -> Option<&str> {
        text_of(self.strings, self.typed, v)
    }

    /// The id `text` has, as a text cell's value; None when the table has
    /// no such string: a lookup that makes none (a sequence of letters'
    /// entry, ADR 0104).
    pub fn find(&mut self, text: &str) -> Option<f64> {
        self.index().get(text).map(|id| id.to_value())
    }

    /// Each string's canonical id, built on first use.
    fn index(&mut self) -> &mut HashMap<String, StrId> {
        let strings = &*self.strings;
        self.interned.get_or_insert_with(|| {
            let mut ids = HashMap::default();
            for i in StrId::below(strings.len()).rev() {
                ids.insert(strings.get(i).to_string(), i);
            }
            ids
        })
    }

    /// The id of `text`, as a text cell's value: the one it has, else a
    /// new one, appended to the table and to the strings added.
    ///
    /// Text a running program makes is bounded (#3037): one string is cut
    /// to [`MAX_TEXT_LEN`](crate::limits::MAX_TEXT_LEN) bytes, so a text
    /// that doubles each tick stops growing, and once the table holds
    /// [`MAX_TEXT_TABLE`](crate::limits::MAX_TEXT_TABLE) bytes a new
    /// string is the missing value, so its offsets never pass a `u32`.
    pub fn intern(&mut self, text: &str) -> f64 {
        use crate::limits::{MAX_TEXT_LEN, MAX_TEXT_TABLE};
        let text = match text.len() > MAX_TEXT_LEN {
            true => &text[..text.floor_char_boundary(MAX_TEXT_LEN)],
            false => text,
        };
        let strings = &mut *self.strings;
        let ids = self.interned.get_or_insert_with(|| {
            let mut ids = HashMap::default();
            for i in StrId::below(strings.len()).rev() {
                ids.insert(strings.get(i).to_string(), i);
            }
            ids
        });
        let id = match ids.get(text) {
            Some(&id) => id,
            None if strings.bytes.len() + text.len() > MAX_TEXT_TABLE => {
                return crate::program::MISSING;
            }
            None => {
                let id = strings.push(text);
                ids.insert(text.to_string(), id);
                self.added.push(text.to_string());
                id
            }
        };
        id.to_value()
    }
}

/// What a cell an operator reads holds, as two bits of a kinds mask
/// ([`kinds_of`]).
pub(crate) const KIND_NUMBER: u128 = 0;
/// A string id.
pub(crate) const KIND_TEXT: u128 = 1;
/// An expression handle.
pub(crate) const KIND_MATH: u128 = 2;

/// The kinds mask of cells of `types`, two bits each, in order: what a
/// text-reading operator ([`SymKind::Join`](super::SymKind::Join),
/// [`SymKind::Order`](super::SymKind::Order)) is told of its inputs when
/// it is bound, since a cell's value does not say what it is.
///
/// A mask holds [`KINDS_IN_MASK`] of them: an operator of more is told of
/// them by [`Engine::keep_kinds`](crate::sym::Engine::keep_kinds), and
/// reads them back as [`Kinds`].
pub(crate) fn kinds_of(types: impl Iterator<Item = ValueType>) -> u128 {
    types.enumerate().fold(0, |mask, (i, ty)| {
        debug_assert!(i < KINDS_IN_MASK, "more kinds than a mask holds");
        mask | (kind_of(ty) << (2 * i))
    })
}

fn kind_of(ty: ValueType) -> u128 {
    match ty {
        ValueType::Number => KIND_NUMBER,
        ValueType::Text => KIND_TEXT,
        ValueType::Math => KIND_MATH,
    }
}

/// The kind of input `i` in mask `kinds`.
pub(crate) fn kind_at(kinds: u128, i: usize) -> u128 {
    (kinds >> (2 * i)) & 3
}

/// How many inputs' kinds one mask holds.
pub(crate) const KINDS_IN_MASK: usize = 64;

/// What each input of an operator holds, of however many it reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Kinds {
    /// Those a mask holds.
    Mask(u128),
    /// Those of more, by masks.
    Masks(std::sync::Arc<[u128]>),
}

impl Kinds {
    /// Those of cells of `types`, in order.
    pub(crate) fn of(types: impl Iterator<Item = ValueType>) -> Self {
        let mut masks = Vec::new();
        for (i, ty) in types.enumerate() {
            if i % KINDS_IN_MASK == 0 {
                masks.push(0);
            }
            masks[i / KINDS_IN_MASK] |= kind_of(ty) << (2 * (i % KINDS_IN_MASK));
        }
        Kinds::Masks(masks.into())
    }

    /// The kind of input `i`.
    pub(crate) fn at(&self, i: usize) -> u128 {
        match self {
            Kinds::Mask(kinds) => kind_at(*kinds, i),
            Kinds::Masks(masks) => kind_at(masks[i / KINDS_IN_MASK], i % KINDS_IN_MASK),
        }
    }
}

/// A number as JavaScript's `String` writes it (`3`, `0.5`, `Infinity`):
/// what the current core compares a number by among texts.
pub(crate) fn js_number_text(v: f64) -> String {
    if v.is_nan() {
        "NaN".into()
    } else if v.is_infinite() {
        if v > 0.0 { "Infinity" } else { "-Infinity" }.into()
    } else if v == 0.0 {
        "0".into()
    } else {
        format!("{v}")
    }
}

/// The text of input value `v` of kind `kind`, as a sort compares it: a
/// number as JavaScript writes it, a string as it is, an expression as the
/// engine prints it (empty for blank).
pub(crate) fn compare_text(engine: &Engine, texts: Option<&Texts>, kind: u128, v: f64) -> String {
    match kind {
        KIND_TEXT => texts.and_then(|t| t.get(v)).unwrap_or("").to_string(),
        KIND_MATH if v.is_nan() => String::new(),
        KIND_MATH => engine.text(Handle::from_value(v)),
        _ => js_number_text(v),
    }
}

/// What a `<tally>` compares a value or a category by
/// ([`SymKind::Tally`](super::SymKind::Tally), ADR 0078): a number, or
/// its text.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum TallyKey {
    /// A number: one by kind, or an expression that evaluates to one.
    Number(f64),
    /// Text: a string, or an expression as the engine prints it.
    Text(String),
}

impl TallyKey {
    /// Whether two keys are equal: two numbers by value, two texts as
    /// written, a number and a text by the number as JavaScript writes
    /// it, as the current core's `compareExtractedValues` compares them.
    pub(crate) fn equals(&self, other: &TallyKey) -> bool {
        match (self, other) {
            (TallyKey::Number(a), TallyKey::Number(b)) => a == b,
            (TallyKey::Text(a), TallyKey::Text(b)) => a == b,
            (TallyKey::Number(a), TallyKey::Text(b)) | (TallyKey::Text(b), TallyKey::Number(a)) => {
                js_number_text(*a) == *b
            }
        }
    }
}

/// A `<tally>`'s distinct values among `keys` and their counts
/// ([`SymKind::TallyDistinct`](super::SymKind::TallyDistinct), ADR 0086),
/// into `out`: how many there are, then the 1-based position of the first
/// key equal to each in order, then how many keys equal it, the missing
/// value past how many there are. A key that is none is no value. They are
/// ordered as a sort orders them: those that are numbers first, by value,
/// then the rest by their texts.
pub(crate) fn tally_distinct(keys: &[Option<TallyKey>], out: &mut [f64]) {
    let n = keys.len();
    // The first position of each distinct key, and how many equal it.
    let mut distinct: Vec<(usize, usize)> = Vec::new();
    for (i, key) in keys.iter().enumerate() {
        let Some(key) = key else { continue };
        match distinct
            .iter_mut()
            .find(|(j, _)| keys[*j].as_ref().is_some_and(|d| d.equals(key)))
        {
            Some((_, count)) => *count += 1,
            None => distinct.push((i, 1)),
        }
    }
    let key = |i: usize| keys[i].as_ref().expect("a distinct value has a key");
    let numeric = distinct
        .iter()
        .all(|&(i, _)| matches!(key(i), TallyKey::Number(_)));
    let text = |k: &TallyKey| match k {
        TallyKey::Number(x) => js_number_text(*x),
        TallyKey::Text(s) => s.clone(),
    };
    if numeric {
        distinct.order_by(|&(a, _), &(b, _)| match (key(a), key(b)) {
            (TallyKey::Number(a), TallyKey::Number(b)) => {
                a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)
            }
            _ => std::cmp::Ordering::Equal,
        });
    } else {
        // As a sort puts them (LISTS-2.5, #4180): those with a numerical
        // value first, by value; those without after them, by their text.
        distinct.order_by(|&(a, _), &(b, _)| match (key(a), key(b)) {
            (TallyKey::Number(a), TallyKey::Number(b)) => {
                a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)
            }
            (TallyKey::Number(_), TallyKey::Text(_)) => std::cmp::Ordering::Less,
            (TallyKey::Text(_), TallyKey::Number(_)) => std::cmp::Ordering::Greater,
            (a, b) => text(a).cmp(&text(b)),
        });
    }
    out.fill(crate::program::MISSING);
    out[0] = distinct.len() as f64;
    for (k, &(i, count)) in distinct.iter().enumerate() {
        out[1 + k] = (i + 1) as f64;
        out[1 + n + k] = count as f64;
    }
}

/// What a tally compares the input `v` of `kind` by; none for a blank
/// or no expression, which equals nothing. A number with no value is NaN,
/// which equals nothing, another NaN included, and is no category (#4342);
/// among texts (`as_text`), it is the text `NaN`.
pub(crate) fn tally_key(
    engine: &mut Engine,
    texts: Option<&Texts>,
    kind: u128,
    v: f64,
    as_text: bool,
) -> Option<TallyKey> {
    match kind {
        KIND_TEXT => texts
            .and_then(|t| t.get(v))
            .map(|s| TallyKey::Text(s.trim().to_string())),
        _ if crate::program::is_missing(v) => None,
        KIND_NUMBER if as_text && v.is_nan() => Some(TallyKey::Text(js_number_text(v))),
        _ if v.is_nan() => None,
        // A blank equals nothing and is no category (LISTS-2.5, #4180).
        KIND_MATH if engine.is_blank(Handle::from_value(v)) => None,
        KIND_MATH => {
            let h = Handle::from_value(v);
            let x = engine.evaluate(h, None);
            Some(if x.is_nan() {
                TallyKey::Text(engine.text(h))
            } else {
                TallyKey::Number(x)
            })
        }
        _ => Some(TallyKey::Number(v)),
    }
}

/// What makes two texts match
/// ([`SymKind::TextEquals`](super::SymKind::TextEquals)).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextMatch {
    /// Equal as the current core compares an answer's texts
    /// ([`answer_text`]); a missing input reads as the empty text.
    Answer,
    /// Equal as a condition compares texts: trimmed, each run of spaces one
    /// space (VALUES-2.10, `boolean.compare-text`).
    Whole,
    /// The first occurs in the second, both read as for `Whole`: a
    /// condition's membership in a text (`boolean.compare-text`).
    Within,
}

/// Whether a condition's texts `a` and `b` match, as `matching` says.
pub(crate) fn condition_match(
    a: &str,
    b: &str,
    case_insensitive: bool,
    matching: TextMatch,
) -> bool {
    if a == b {
        return true;
    }
    let read = |s: &str| {
        let words: Vec<&str> = s.split_whitespace().collect();
        let text = words.join(" ");
        match case_insensitive {
            true => text.to_lowercase(),
            false => text,
        }
    };
    let (a, b) = (read(a), read(b));
    match matching {
        TextMatch::Within => b.contains(&a),
        _ => a == b,
    }
}

/// `text` as an answer compares it
/// ([`SymKind::TextEquals`](super::SymKind::TextEquals)), as the current
/// core's `trim().replace(/\s+/, " ")`: trimmed, and its first run of
/// white space (only the first) made one space; lower-cased when
/// `case_insensitive`.
pub(crate) fn answer_text(text: &str, case_insensitive: bool) -> String {
    let text = text.trim();
    let mut out = match text.find(char::is_whitespace) {
        Some(start) => {
            let rest = &text[start..];
            let end = rest
                .find(|c: char| !c.is_whitespace())
                .map_or(text.len(), |k| start + k);
            format!("{} {}", &text[..start], &text[end..])
        }
        None => text.to_string(),
    };
    if case_insensitive {
        out = out.to_lowercase();
    }
    out
}

/// What a [`SymKind::JoinWith`](super::SymKind::JoinWith) puts between its
/// inputs' texts (ADR 0058).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sep {
    /// `.`: a section's full number, "2.1".
    Dot,
    /// A space: a section's automatic title, "Section 2.1".
    Space,
    /// Nothing: the texts written one after the other, as a text answer's
    /// content of text and references is (ADR 0067).
    Empty,
    /// A space between the texts that are not empty, those that are (or
    /// hold no text) left out: an answer's `feedbacks`, its awards' and
    /// choices' feedbacks, of which those not given are empty (#2993).
    Words,
    /// `, ` between the texts that are not empty, as [`Sep::Words`]: the
    /// texts of the choices a choice input that selects several has chosen,
    /// as its answer's response shows them (#3762).
    Commas,
    /// The record separator (U+001E) between the texts that are not empty, as
    /// [`Sep::Words`]: the feedbacks an entry is taken from
    /// (`$ans.feedbacks[2]`, PROPERTIES-1.5), each kept whole
    /// ([`SplitBy::Entry`](super::text_ops::SplitBy::Entry)).
    Entries,
    /// `, ` between the first texts, as many as the last input counts: a
    /// list whose count only the run knows, of booleans where `booleans`.
    Live {
        /// Whether its entries are booleans.
        booleans: bool,
    },
    /// `\\\\` between the texts that are not empty, as [`Sep::Words`]: the
    /// LaTeX of a display's rows, those hidden or past a count left out.
    Rows,
    /// As the items of a repeat are written ([`join_items`]), with commas.
    Items,
    /// As [`Sep::Items`], with nothing between them (`asList="false"`).
    Run,
    /// As the children of a `<group asList>` are written ([`join_listed`]).
    Listed,
    /// The unit separator (U+001F): a spreadsheet's row of places' texts,
    /// as its formulas read them (`spreadsheet.evaluated-cells`).
    Unit,
    /// The record separator (U+001E): a spreadsheet's rows, each joined by
    /// [`Sep::Unit`].
    Record,
    /// Nothing, as [`Sep::Empty`], each run of whitespace in the joined
    /// text one space: a `<text>`'s content, where spaces that meet are
    /// one (VALUES-2.10).
    Spaced,
}

impl Sep {
    /// The text it puts between two inputs.
    pub fn as_str(self) -> &'static str {
        match self {
            Sep::Dot => ".",
            Sep::Space => " ",
            Sep::Empty | Sep::Run | Sep::Spaced => "",
            Sep::Words => " ",
            Sep::Commas | Sep::Items | Sep::Listed | Sep::Live { .. } => ", ",
            Sep::Rows => "\\\\",
            Sep::Unit => "\u{1f}",
            Sep::Entries | Sep::Record => "\u{1e}",
        }
    }
}

/// `items`, a repeat's or a collect's, with `separator` between them: the
/// whitespace around each dropped, and one that is blank with it (LISTS-1.1).
pub(crate) fn join_items<'t>(
    items: impl IntoIterator<Item = &'t str>,
    separator: &str,
    out: &mut String,
) {
    let mut first = true;
    for item in items.into_iter().map(str::trim).filter(|i| !i.is_empty()) {
        if !first {
            out.push_str(separator);
        }
        out.push_str(item);
        first = false;
    }
}

/// `parts`, the texts of the children of a container that lists them
/// (`<group asList>`), as the current core joins a composite's replacements:
/// with more than one that is not blank, a comma between each two of those,
/// in place of the blanks between them, one a comma follows losing its
/// trailing whitespace. The whitespace before the first and after the last
/// stays.
pub(crate) fn join_listed<T: AsRef<str>>(parts: &[T], out: &mut String) {
    let blank = |p: &T| p.as_ref().trim().is_empty();
    let (first, last) = match (
        parts.iter().position(|p| !blank(p)),
        parts.iter().rposition(|p| !blank(p)),
    ) {
        (Some(first), Some(last)) if first < last => (first, last),
        _ => {
            for part in parts {
                out.push_str(part.as_ref());
            }
            return;
        }
    };
    for part in &parts[..first] {
        out.push_str(part.as_ref());
    }
    for (i, part) in parts[first..last].iter().enumerate() {
        if !blank(part) {
            if i > 0 {
                out.push_str(", ");
            }
            out.push_str(part.as_ref().trim_end());
        }
    }
    out.push_str(", ");
    for part in &parts[last..] {
        out.push_str(part.as_ref());
    }
}

/// The texts of `n` inputs (at most 64) joined by spaces, those that are
/// empty left out ([`Sep::Words`]): an answer's or a choice input's
/// feedbacks (#2993). One that is itself a text of entries
/// ([`entries_joined`]) gives each of them.
pub(crate) fn words_joined(n: usize) -> super::OpSpec {
    super::OpSpec::Sym(super::SymKind::JoinWith {
        n: u8::try_from(n).expect("a join reads at most 64 inputs"),
        kinds: 0,
        sep: Sep::Words,
    })
}

/// The entries of `n` inputs (at most 64), each a text of entries as
/// [`Sep::Entries`] joins them, as one such text.
pub(crate) fn entries_joined(n: usize) -> super::OpSpec {
    super::OpSpec::Sym(super::SymKind::JoinWith {
        n: u8::try_from(n).expect("a join reads at most 64 inputs"),
        kinds: 0,
        sep: Sep::Entries,
    })
}

/// The letters of `n` from 1 (`a` 1, `z` 26, `aa` 27), as the current
/// core's `numberToLetters`: a sequence of letters' value (ADR 0074).
pub(crate) fn letters(n: u64, lowercase: bool) -> String {
    let offset = if lowercase { b'a' } else { b'A' };
    let mut n = n - 1;
    let mut out = Vec::new();
    loop {
        out.push(offset + (n % 26) as u8);
        if n < 26 {
            break;
        }
        n = n / 26 - 1;
    }
    out.reverse();
    String::from_utf8(out).expect("ascii letters")
}

/// The number of the letters `s` is (`a` 1, `z` 26, `aa` 27, in either
/// case), as the current core's `lettersToNumber`; None for anything else.
pub(crate) fn letters_number(s: &str) -> Option<f64> {
    let s = s.trim();
    if s.is_empty() || !s.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    Some(
        s.to_ascii_uppercase()
            .bytes()
            .fold(0.0, |n, b| n * 26.0 + f64::from(b - b'A' + 1)),
    )
}

/// What a [`SymKind::TextFind`](super::SymKind::TextFind) looks for among
/// texts, as an index operator does among numbers
/// ([`Reduction`](super::Reduction)'s `ArgMin`, `ArgMax`, `IndexOf` and
/// `SearchSorted`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextFind {
    /// The least: an `<argMin>`'s.
    Least,
    /// The greatest: an `<argMax>`'s.
    Greatest,
    /// The first equal to the target: an `<indexOf>`'s.
    Equal,
    /// Where the target would go: a `<searchSorted>`'s.
    Place {
        /// After equal ones rather than before.
        right: bool,
        /// Whatever order the values are in.
        unsorted: bool,
    },
}

/// What a [`TextFind`] compares an input by, as a sort orders them
/// (LISTS-2.5): a numerical value, before every text; else a text.
#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub(crate) enum FindKey {
    /// A number, or a math that evaluates to one.
    Value(f64),
    /// A string, or a math with no numerical value as the engine prints it.
    Word(String),
}

impl TextFind {
    /// The 1-based position among `words` (no key: no value, passed
    /// over) it finds, input 0 the target when it takes one; 0 for none,
    /// and the blank for the least or the greatest of words none of which
    /// has a value (argMin.blank-items, #2768).
    pub(crate) fn position(self, words: &[Option<FindKey>]) -> f64 {
        match self {
            TextFind::Least | TextFind::Greatest => {
                let mut best: Option<(usize, &FindKey)> = None;
                for (k, w) in words.iter().enumerate() {
                    let Some(w) = w else { continue };
                    let better = match best {
                        None => true,
                        Some((_, b)) if self == TextFind::Least => w < b,
                        Some((_, b)) => w > b,
                    };
                    if better {
                        best = Some((k, w));
                    }
                }
                match best {
                    Some((k, _)) => (k + 1) as f64,
                    None if words.is_empty() => 0.0,
                    None => super::MISSING,
                }
            }
            TextFind::Equal => match words.split_first() {
                Some((Some(target), xs)) => xs
                    .iter()
                    .position(|x| x.as_ref() == Some(target))
                    .map_or(0.0, |k| (k + 1) as f64),
                _ => 0.0,
            },
            TextFind::Place { right, unsorted } => {
                let Some((Some(target), xs)) = words.split_first() else {
                    return 0.0;
                };
                // A symbol among numbers takes no part in their ordering, so
                // it has no place (LISTS-2.12).
                let mut present = xs.iter().flatten().peekable();
                let symbol_among_numbers = matches!(target, FindKey::Word(_))
                    && present.peek().is_some()
                    && present.all(|x| matches!(x, FindKey::Value(_)));
                if xs.is_empty() || symbol_among_numbers {
                    return 0.0;
                }
                let before = |x: &FindKey| x < target || (right && x == target);
                if unsorted {
                    return (xs.iter().flatten().filter(|x| before(x)).count() + 1) as f64;
                }
                let ordered = xs
                    .iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .windows(2)
                    .all(|w| w[0] <= w[1]);
                if !ordered {
                    return 0.0;
                }
                let mut index = 1;
                for (k, x) in xs.iter().enumerate() {
                    if x.as_ref().is_some_and(before) {
                        index = k + 2;
                    }
                }
                index as f64
            }
        }
    }
}

/// The text a text cell value `v` names in `strings` or `typed`; None for
/// no string (NaN, missing, or an id of neither).
pub fn text_of<'a>(strings: &'a StringTable, typed: &'a Typed, v: f64) -> Option<&'a str> {
    if Typed::is_typed(v) {
        typed.get(v)
    } else {
        (v >= 0.0 && v.fract() == 0.0 && (v as usize) < strings.len())
            .then(|| strings.get(StrId::from_value(v)))
    }
}

/// The first id of a typed text ([`Typed`]): 2^40, past any id of the
/// string table, whose bytes stay under a `u32`'s offsets
/// ([`MAX_TEXT_TABLE`](crate::limits::MAX_TEXT_TABLE)).
pub const TYPED_BASE: f64 = 1_099_511_627_776.0;

/// Where a typed text is held: the essential cell of a scope's template
/// slot (a text input's value), as `Session::touched` names one.
pub type TypedOwner = (ScopeId, TemplateSlot);

/// What students have typed into text inputs (ADR 0053's one exception to
/// interning). A keystroke's text is not interned, which would keep it in
/// the string table for the session: it is held here under a fresh id,
/// which the input's essential cell holds, and the next keystroke on that
/// input replaces it. Each owner keeps two texts, its current one and the
/// one before (which a failed rebuild puts back), so a session holds two
/// texts per text input, however much is typed.
///
/// An id is never used twice, so a text cell's value still changes exactly
/// when its text does, as the recompute's change test and the symbolic
/// memos need. A typed text is not in the interned index, so two equal
/// texts may have different ids: text is compared by its content
/// ([`SymKind::TextEquals`](super::SymKind::TextEquals)), never by id. A copy of a typed text into another essential
/// cell is interned (`Document::settle_typed`): only its owner holds its
/// id.
#[derive(Debug, Clone, Default)]
pub struct Typed {
    /// The next id, past [`TYPED_BASE`].
    next: u64,
    /// Each held text by id, and its owner; None while it is pending.
    texts: HashMap<u64, (String, Option<TypedOwner>)>,
    /// Each owner's current text and the one before.
    owners: HashMap<TypedOwner, (u64, Option<u64>)>,
}

impl Typed {
    /// Whether `v` is the id of a typed text (held or not).
    pub fn is_typed(v: f64) -> bool {
        v >= TYPED_BASE && v.fract() == 0.0 && v < 2.0 * TYPED_BASE
    }

    fn key(v: f64) -> Option<u64> {
        Self::is_typed(v).then_some((v - TYPED_BASE) as u64)
    }

    fn value(k: u64) -> f64 {
        TYPED_BASE + k as f64
    }

    /// The typed text `v` names, if it is held.
    pub fn get(&self, v: f64) -> Option<&str> {
        let k = Self::key(v)?;
        self.texts.get(&k).map(|(t, _)| t.as_str())
    }

    /// A new id for `text`, owned by no input yet: the value a request on
    /// a text input's cell carries. The tick that writes it to an
    /// essential cell gives it that cell as owner ([`Typed::adopt`]); one
    /// that does not drops it ([`Typed::drop_pending`]). Cut to
    /// [`MAX_TEXT_LEN`](crate::limits::MAX_TEXT_LEN) bytes, as any text a
    /// running program makes is.
    pub fn pending(&mut self, text: &str) -> f64 {
        use crate::limits::MAX_TEXT_LEN;
        let text = match text.len() > MAX_TEXT_LEN {
            true => &text[..text.floor_char_boundary(MAX_TEXT_LEN)],
            false => text,
        };
        let k = self.next;
        self.next += 1;
        self.texts.insert(k, (text.to_string(), None));
        Self::value(k)
    }

    /// Who owns typed text `v`: None for a pending one or one not held.
    pub fn owner(&self, v: f64) -> Option<TypedOwner> {
        self.texts.get(&Self::key(v)?).and_then(|&(_, o)| o)
    }

    /// Whether `v` is a pending typed text.
    pub fn is_pending(&self, v: f64) -> bool {
        Self::key(v)
            .and_then(|k| self.texts.get(&k))
            .is_some_and(|(_, o)| o.is_none())
    }

    /// Pending text `v` is now `owner`'s current text: its current one
    /// becomes the one before, and the one before that is dropped.
    pub fn adopt(&mut self, v: f64, owner: TypedOwner) {
        let Some(k) = Self::key(v) else { return };
        let Some(entry) = self.texts.get_mut(&k) else {
            return;
        };
        entry.1 = Some(owner);
        let (current, before) = self.owners.get(&owner).copied().unzip();
        if let Some(Some(old)) = before
            && old != k
        {
            self.texts.remove(&old);
        }
        self.owners.insert(owner, (k, current.filter(|&c| c != k)));
    }

    /// A failed rebuild put `owner`'s text before back: it is current
    /// again, and the text that failed is the one before.
    pub fn reinstate(&mut self, v: f64, owner: TypedOwner) {
        let Some(k) = Self::key(v) else { return };
        if let Some(&(current, Some(before))) = self.owners.get(&owner)
            && before == k
        {
            self.owners.insert(owner, (k, Some(current)));
        }
    }

    /// Whether a pending text is held.
    pub fn has_pending(&self) -> bool {
        self.texts.values().any(|(_, o)| o.is_none())
    }

    /// Drop every pending text no tick wrote.
    pub fn drop_pending(&mut self) {
        self.texts.retain(|_, (_, o)| o.is_some());
    }

    /// Each owner known by what `to` says instead: the same cell in another
    /// compile of the document.
    pub(crate) fn rekey(
        &mut self,
        to: impl Fn(TypedOwner) -> crate::Result<TypedOwner>,
    ) -> crate::Result<()> {
        #[allow(clippy::iter_over_hash_type, reason = "each is known anew by itself")]
        for (_, owner) in self.texts.values_mut() {
            *owner = owner.map(&to).transpose()?;
        }
        self.owners = (self.owners.iter())
            .map(|(&owner, &held)| Ok((to(owner)?, held)))
            .collect::<crate::Result<_>>()?;
        Ok(())
    }

    /// How many texts are held, and their bytes.
    pub fn held(&self) -> (usize, usize) {
        (
            self.texts.len(),
            self.texts.values().map(|(t, _)| t.len()).sum(),
        )
    }
}

/// How much list `typed` matches list `wanted`, each entry equal or not:
/// 1 when they are the same entries in order (in any order when
/// `unordered`); else, with `partial`, the most entries matched (the best
/// common subsequence, or the best matching in any order) over the longer
/// count, or, `exact`, those matching where they stand; else 0. As a list
/// of maths compares (`sym::compare`), for texts (answer.text-list,
/// #3668).
pub(crate) fn list_match(
    typed: &[String],
    wanted: &[String],
    partial: bool,
    unordered: bool,
    exact: bool,
) -> f64 {
    let (n1, n2) = (typed.len(), wanted.len());
    let longest = n1.max(n2) as f64;
    if longest == 0.0 {
        return 1.0;
    }
    // Only where they stand (`matchByExactPositions`).
    if exact {
        let matched = typed.iter().zip(wanted).filter(|(x, y)| x == y).count() as f64;
        if n1 == n2 && matched == n1 as f64 {
            return 1.0;
        }
        return if partial { matched / longest } else { 0.0 };
    }
    let matched = if unordered {
        let mut used = vec![false; n2];
        typed
            .iter()
            .filter(|x| {
                let hit = wanted
                    .iter()
                    .enumerate()
                    .find(|&(j, y)| !used[j] && *x == y);
                if let Some((j, _)) = hit {
                    used[j] = true;
                }
                hit.is_some()
            })
            .count() as f64
    } else {
        if n1 == n2 && typed.iter().zip(wanted).all(|(x, y)| x == y) {
            return 1.0;
        }
        let mut c = vec![vec![0usize; n2 + 1]; n1 + 1];
        for i in 0..n1 {
            for j in 0..n2 {
                c[i + 1][j + 1] = (c[i][j] + usize::from(typed[i] == wanted[j]))
                    .max(c[i + 1][j])
                    .max(c[i][j + 1]);
            }
        }
        c[n1][n2] as f64
    };
    if n1 == n2 && matched == n1 as f64 {
        return 1.0;
    }
    if partial { matched / longest } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::limits::{MAX_TEXT_LEN, MAX_TEXT_TABLE};

    // A string a running program makes is cut to the longest a string can
    // be, at a character boundary, and once the table is full a new one is
    // the missing value: text that grows each tick cannot exhaust memory
    // or wrap the table's offsets (#3037).
    #[test]
    fn text_a_program_makes_is_bounded() {
        let mut strings = StringTable::new();
        let mut interned = None;
        let mut added = Vec::new();
        let typed = Typed::default();
        let mut texts = Texts {
            strings: &mut strings,
            interned: &mut interned,
            added: &mut added,
            typed: &typed,
        };
        // `é` is two bytes, so the cut falls inside one.
        let long = "é".repeat(MAX_TEXT_LEN);
        let id = texts.intern(&long);
        let kept = texts.get(id).unwrap().to_string();
        assert!(kept.len() <= MAX_TEXT_LEN && kept.len() >= MAX_TEXT_LEN - 1);
        assert!(long.starts_with(&kept));
        // Text that doubles each tick stops growing: the same cut string.
        assert_eq!(texts.intern(&format!("{long}{long}")), id);
        // Distinct strings until the table is full.
        let mut k = 0usize;
        let missing = loop {
            let v = texts.intern(&format!("{k:08}{}", "x".repeat(MAX_TEXT_LEN - 8)));
            if v.is_nan() {
                break v;
            }
            k += 1;
            assert!(k <= MAX_TEXT_TABLE / MAX_TEXT_LEN, "the table never fills");
        };
        assert!(missing.is_nan());
        assert!(texts.strings.bytes.len() <= MAX_TEXT_TABLE);
        // A string it holds already is still found.
        assert_eq!(texts.intern(&kept), id);
    }
}
