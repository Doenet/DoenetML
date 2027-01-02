//! Diagnostics: what the build reports about a document beyond the cells it
//! makes. An error names an element that could not be built and stands in
//! the document as an `_error` component, or a mistake the DoenetML proves
//! in an element that was built all the same (a reference that names
//! nothing, DIAGNOSTICS-2.7; an attribute nothing reads, DIAGNOSTICS-2.8); a warning, an
//! info or an accessibility finding names an element that was.
//!
//! A diagnostic is a function of the document text alone and names its
//! DAST node, not a source position.

use crate::order::Gather;
use crate::order::InOrder as _;
use std::collections::BTreeMap;
use std::sync::Arc;

use serde::Serialize;

use crate::Error;
use crate::dast::NodeId;

/// A diagnostic's kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// An element that could not be built, which stands as an `_error`
    /// component, or a mistake the DoenetML proves in one that was (DIAGNOSTICS-2.7,
    /// DIAGNOSTICS-2.8): either way shown as an error box (DIAGNOSTICS-1.2).
    Error,
    /// An element that was built but likely does not do what its author meant.
    Warning,
    /// A note on behavior an author may not expect, which is not a mistake.
    Info,
    /// An accessibility issue in an element that was built; see
    /// [`Diagnostic::level`].
    Accessibility,
}

/// The value that fills one of a coded message's blanks: a text, or a
/// list the caller joins in its own language and counts, filling
/// `<name>Count` (`@doenet/i18n`'s `lowerArgs`, CORE-REQUESTS row 94).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(untagged)]
pub enum Arg {
    /// A text, filled in as it is.
    Text(String),
    /// A count a message picks a plural by (`1 item`, `2 items`): a number,
    /// as a text is never one (`@doenet/i18n`'s `lowerArgs`).
    Count(usize),
    /// A list, joined per locale (`slope` and `length`, `slope y length`).
    List(Vec<String>),
}

impl From<String> for Arg {
    fn from(s: String) -> Arg {
        Arg::Text(s)
    }
}

impl From<&str> for Arg {
    fn from(s: &str) -> Arg {
        Arg::Text(s.to_string())
    }
}

impl From<Vec<String>> for Arg {
    fn from(list: Vec<String>) -> Arg {
        Arg::List(list)
    }
}

impl PartialEq<str> for Arg {
    fn eq(&self, other: &str) -> bool {
        match self {
            Arg::Text(s) => s == other,
            Arg::Count(n) => n.to_string() == other,
            Arg::List(_) => false,
        }
    }
}

impl PartialEq<&str> for Arg {
    fn eq(&self, other: &&str) -> bool {
        self == *other
    }
}

impl std::fmt::Display for Arg {
    /// A text as it is; a list joined in English, as its English message
    /// joins it.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Arg::Text(s) => f.write_str(s),
            Arg::Count(n) => write!(f, "{n}"),
            Arg::List(list) => match &list[..] {
                [] => Ok(()),
                [one] => f.write_str(one),
                [rest @ .., last] => write!(f, "{} and {last}", rest.join(", ")),
            },
        }
    }
}

/// The values that fill a coded message's blanks, by name.
pub(crate) type Args = BTreeMap<&'static str, Arg>;

/// The values an entry of the catalog reads, each a text, before [`texts`]
/// says which are counts. A list, not a map: the code that builds a map of
/// N pairs is made again for each N, which is large in the wasm.
pub(crate) type Values = Vec<(&'static str, String)>;

/// The values the catalog's entries pick a plural by
/// (`locales/en/diagnostics.ftl`, a `[one]` form), sent as numbers.
const COUNTS: [&str; 17] = [
    "childCount",
    "count",
    "expected",
    "firstCount",
    "found",
    "given",
    "got",
    "inputs",
    "itemCount",
    "maxNumber",
    "numDimensions",
    "numInputs",
    "numRows",
    "numValues",
    "numVariants",
    "outputs",
    "secondCount",
];

/// The one value that is a list where [`texts`] takes it as a text: the
/// numbers of the cases or options a message is about, a comma between.
const ORDINALS: &str = "ordinals";

/// `args`, each a text, but a count a number ([`COUNTS`]) and
/// [`ORDINALS`] a list.
pub(crate) fn texts(args: Values) -> Args {
    args.into_iter()
        .map(|(k, v)| match v.parse() {
            Ok(n) if COUNTS.contains(&k) => (k, Arg::Count(n)),
            _ if k == ORDINALS => (
                k,
                Arg::List(v.split_terminator(',').map(str::to_string).collect()),
            ),
            _ => (k, Arg::Text(v)),
        })
        .gathered()
}

/// Component `label`, as an error names it, for an author: a reference to
/// it by its name, or its tag where it has none (`<collect>#14`).
fn shown_label(label: &str) -> String {
    match label.split_once('#') {
        Some((tag, _)) if label.starts_with('<') => tag.to_string(),
        _ if label.starts_with(['$', '<']) => label.to_string(),
        _ => format!("${label}"),
    }
}

/// An attribute that does nothing as written, a warning at it
/// (DIAGNOSTICS-2.8): the one code of every such attribute, whose entry
/// [`ignored`], [`ignored_beside`] and [`past_the`] fill.
pub(crate) const IGNORED: &str = "cells-attribute-ignored";

/// What is written and isn't used for a reason of the one tag it is on, a
/// warning (DIAGNOSTICS-2.1): its entry's `reason` says which.
pub(crate) const UNUSED: &str = "cells-not-used";

/// The values of [`IGNORED`]'s entry for attribute `attr`, ignored for
/// `reason`, one of the entry's.
pub(crate) fn ignored(attr: &str, reason: &str) -> Vec<(&'static str, String)> {
    vec![
        ("attribute", attr.to_string()),
        ("reason", reason.to_string()),
    ]
}

/// [`ignored`], in deference to attribute `because`.
pub(crate) fn ignored_beside(attr: &str, because: &str) -> Vec<(&'static str, String)> {
    let mut args = ignored(attr, "beside");
    args.push(("because", because.to_string()));
    args
}

/// The values of the entry of an attribute not supported
/// (`cells-unsupported-attribute`), for `attr` of a `<{tag}>`, which
/// follows no reference.
pub(crate) fn given_by_reference(attr: &str, tag: &str) -> [(&'static str, String); 3] {
    [
        ("attribute", attr.to_string()),
        ("componentType", tag.to_string()),
        ("reason", "reference".to_string()),
    ]
}

/// The values of the entry of a setting read from what a reader enters
/// (`cells-setting-default`): `attr`, and the default used while it can't
/// be, none where that is the style's own.
/// What an attribute a reader decides is read as while what they enter is
/// no value it takes (`cells-setting-default`, #5180).
#[derive(Debug, Clone, Copy)]
pub(crate) enum Meanwhile<'a> {
    /// This value, as written.
    Default(&'a str),
    /// The result is a blank.
    Blank,
    /// It is read as not written.
    Unwritten,
    /// What of it is no value leaves nothing out (an `exclude`, #5973).
    NothingLeftOut,
    /// What a `<substitute>` makes while it is blank: `"kept"`, nothing
    /// replaced; `"blankEach"`, each match a blank; `"deleted"`, each
    /// match deleted; `"betweenLetters"`, the replacement between letters.
    Substitute(&'static str),
}

/// The values of `cells-setting-default` for attribute `attr`, read as
/// `meanwhile` while it is no value.
pub(crate) fn meanwhile_args(attr: &str, meanwhile: Meanwhile<'_>) -> Vec<(&'static str, String)> {
    let (has, default) = match meanwhile {
        Meanwhile::Default(v) => ("true", v),
        Meanwhile::Blank => ("blank", ""),
        Meanwhile::Unwritten => ("unwritten", ""),
        Meanwhile::NothingLeftOut => ("nothingLeftOut", ""),
        Meanwhile::Substitute(what) => (what, ""),
    };
    vec![
        ("attribute", attr.to_string()),
        ("hasDefault", has.to_string()),
        ("default", default.to_string()),
    ]
}

pub(crate) fn setting_default(attr: &str, default: Option<String>) -> Vec<(&'static str, String)> {
    vec![
        ("attribute", attr.to_string()),
        (
            "hasDefault",
            if default.is_some() { "true" } else { "other" }.to_string(),
        ),
        ("default", default.unwrap_or_default()),
    ]
}

/// The values of the entry of a bad value (`cells-bad-attribute-value`)
/// for attribute `attr`, whose brackets don't all match.
pub(crate) fn unbalanced(attr: &str) -> [(&'static str, String); 2] {
    [
        ("attribute", attr.to_string()),
        ("wanted", "brackets".to_string()),
    ]
}

/// [`ignored`], of the points in `attr` past the first `used`.
pub(crate) fn past_the(attr: &str, used: usize) -> Vec<(&'static str, String)> {
    let mut args = ignored(attr, "extra");
    args.push(("used", used.to_string()));
    args
}

/// Something past what this core computes or draws, or not supported yet:
/// the one code of every such limit, whose entry [`limit_args`] fill.
pub(crate) const LIMIT: &str = "cells-limit-reached";

/// A `credit` that is no number, which gives none (#3734).
pub(crate) const CREDIT_NOT_A_NUMBER: &str = "doenet-w0271";

/// The diagnostic at the `credit` of `at`, a `<tag>`, whose `value` is no
/// number: written so, an error at it, which still gives no credit
/// (DIAGNOSTICS-2.8, #5234); a reference's, a warning (DIAGNOSTICS-2.2).
pub(in crate::compile) fn credit_not_a_number_written(
    at: NodeId,
    tag: String,
    value: String,
) -> Diagnostic {
    let mut error = credit_not_a_number(at, tag, value);
    error.kind = Kind::Error;
    error
}

/// An error with code `code` at attribute `attr` of the element at `node`,
/// which is read as not written: its box follows the element
/// (DIAGNOSTICS-2.1, DIAGNOSTICS-2.8, #5234).
pub(in crate::compile) fn error_at_attr(
    ar: &mut crate::compile::read::Arenas,
    node: NodeId,
    attr: &str,
    code: &'static str,
    message: &str,
) {
    error_at_attr_with(ar, node, attr, code, message, Vec::new());
}

/// [`error_at_attr`], with the args its catalog entry reads.
pub(in crate::compile) fn error_at_attr_with(
    ar: &mut crate::compile::read::Arenas,
    node: NodeId,
    attr: &str,
    code: &'static str,
    message: &str,
    args: Vec<(&'static str, String)>,
) {
    if node == NodeId::NONE {
        return;
    }
    let mut d = Diagnostic::warning(code, Some(node), message.into());
    d.kind = Kind::Error;
    d.attribute = Some(attr.to_string());
    d.args = crate::diagnostics::texts(args);
    ar.report(d);
}

/// A credit out of range: written as a number below 0 or above 1.
pub(crate) const CREDIT_OUT_OF_RANGE: &str = "doenet-e0111";

/// The error at the `credit` of `node`, a `<tag>`, when it is written as a
/// number below 0 or above 1: it counts as the nearer of 0 and 1
/// (DIAGNOSTICS-2.8, #5289). Reported once per node.
pub(in crate::compile) fn credit_out_of_range(
    ar: &mut crate::compile::read::Arenas,
    d: &crate::dast::Dast,
    node: NodeId,
) {
    let Some(a) = d.attr_peek(node, "credit") else {
        return;
    };
    let text: Option<String> = d
        .attr_children(a)
        .iter()
        .map(|&n| (d.kind(n) == crate::dast::NodeKind::Text).then(|| d.str(n)))
        .collect();
    let Some(text) = text else { return };
    let value = text.trim().to_string();
    let Ok(x) = value.parse::<f64>() else { return };
    if (0.0..=1.0).contains(&x) || x.is_nan() {
        return;
    }
    let mut error = credit_not_in_range(node, d.str(node).to_string(), value, x);
    error.kind = Kind::Error;
    ar.report(error);
}

/// The warning at the `credit` of `at`, a `<tag>`, whose `value` is `x`,
/// below 0 or above 1.
pub(in crate::compile) fn credit_not_in_range(
    at: NodeId,
    tag: String,
    value: String,
    x: f64,
) -> Diagnostic {
    let counts = if x > 1.0 { "1" } else { "0" };
    let mut warning = Diagnostic::warning(
        CREDIT_OUT_OF_RANGE,
        Some(at),
        format!(
            "The `credit` `{value}` is not from 0 to 1, so this `<{tag}>` gives credit {counts}. Write a number from 0 to 1."
        ),
    );
    warning.attribute = Some("credit".to_string());
    warning.args = texts(vec![
        ("value", value),
        ("componentType", tag),
        ("credit", counts.to_string()),
    ]);
    warning
}

/// The warning at the `credit` of `at`, a `<tag>`, whose `value` is no number.
pub(in crate::compile) fn credit_not_a_number(
    at: NodeId,
    tag: String,
    value: String,
) -> Diagnostic {
    let mut warning = Diagnostic::warning(
        CREDIT_NOT_A_NUMBER,
        Some(at),
        format!(
            "The `credit` `{value}` is not a number, so this `<{tag}>` gives no credit. Write a number from 0 to 1."
        ),
    );
    warning.attribute = Some("credit".to_string());
    warning.args = texts(vec![("value", value), ("componentType", tag)]);
    warning
}

/// The values of [`LIMIT`]'s entry: the element's tag and, where the limit is a
/// number, that number.
pub(crate) fn limit_args(tag: &str, limit: Option<usize>) -> Vec<(&'static str, String)> {
    let has = if limit.is_some() { "true" } else { "other" };
    let mut args = vec![
        ("componentType", tag.to_string()),
        ("hasLimit", has.to_string()),
    ];
    args.extend(limit.map(|n| ("limit", n.to_string())));
    args
}

/// A finding about the source, of a [`Kind`] (an error, a warning, a note or
/// an accessibility issue), at the node it is about.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Diagnostic {
    /// Whether the element failed to build, or what sort of finding this is.
    pub kind: Kind,
    /// Accessibility only: 1 is a WCAG AA violation, 2 advisory.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<u8>,
    /// The stable name of the situation: a `doenet-` code of the i18n
    /// registry where it has one, else a `cells-` code of this core's own.
    pub code: &'static str,
    /// The finding as an English sentence.
    pub message: String,
    /// The DAST node the diagnostic is about; none for a finding about the
    /// document as a whole (a cycle).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node: Option<NodeId>,
    /// The values that fill the coded message's blanks, for a caller that
    /// renders the code in another language.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub args: Args,
    /// The attribute of `node`, an element, the diagnostic is about, as
    /// written: a viewer marks the attribute, not the element
    /// (`variantsToInclude=""`). None for one about the node itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attribute: Option<String>,
    /// Only the compile makes a diagnostic (ADR 0013, step D): this field,
    /// visible only there, keeps a struct literal out of the rest of the
    /// core, whatever its other fields are.
    #[serde(skip)]
    pub(in crate::compile) sealed: Sealed,
}

/// What only the compile can write: the seal of [`Diagnostic`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Sealed;

impl Diagnostic {
    /// The element at `node` could not be built because of `error`.
    pub(in crate::compile) fn error(node: Option<NodeId>, error: &Error) -> Diagnostic {
        Diagnostic {
            kind: Kind::Error,
            level: None,
            code: error.code(),
            message: error.to_string(),
            node,
            args: texts(error.args()),
            attribute: error.attribute().map(str::to_string),
            sealed: Sealed,
        }
    }

    /// A warning with code `code` about the element at `node`.
    pub(in crate::compile) fn warning(
        code: &'static str,
        node: Option<NodeId>,
        message: String,
    ) -> Diagnostic {
        Diagnostic {
            kind: Kind::Warning,
            level: None,
            code,
            message,
            node,
            args: BTreeMap::new(),
            attribute: None,
            sealed: Sealed,
        }
    }

    /// An info with code `code` about the element at `node`.
    pub(in crate::compile) fn info(
        code: &'static str,
        node: Option<NodeId>,
        message: String,
    ) -> Diagnostic {
        Diagnostic {
            kind: Kind::Info,
            level: None,
            code,
            message,
            node,
            args: BTreeMap::new(),
            attribute: None,
            sealed: Sealed,
        }
    }

    /// An accessibility finding of `level` (1 AA, 2 advisory) about the element
    /// at `node`, with the `args` its coded message fills in.
    pub(in crate::compile) fn accessibility(
        level: u8,
        code: &'static str,
        node: NodeId,
        message: String,
        args: Values,
    ) -> Diagnostic {
        Diagnostic {
            kind: Kind::Accessibility,
            level: Some(level),
            code,
            message,
            node: Some(node),
            args: texts(args),
            attribute: None,
            sealed: Sealed,
        }
    }
}

impl Diagnostic {
    /// What one of the parser's error nodes says, at that node (ADR 0096):
    /// of its severity, with its code where the parser named one of the
    /// registry's (else `cells-parse-error`), its English sentence and the
    /// values of its blanks.
    pub(in crate::compile) fn parse(e: &crate::dast::ParseError) -> Diagnostic {
        use crate::dast::Severity;
        let kind = match e.severity {
            Severity::Error => Kind::Error,
            Severity::Warning => Kind::Warning,
            Severity::Info => Kind::Info,
        };
        let code = e.code.as_deref().and_then(interned::registry_code);
        // The blanks fill a registry code's message; with no code, none.
        let args = match code {
            Some(_) => e
                .args
                .iter()
                .map(|(k, v)| interned::arg_name(k).map(|k| (k, v.clone())))
                .collect::<Option<Values>>()
                .unwrap_or_default(),
            None => Vec::new(),
        };
        Diagnostic {
            kind,
            level: None,
            code: code.unwrap_or("cells-parse-error"),
            message: e.message.clone(),
            node: Some(e.node),
            args: texts(args),
            attribute: None,
            sealed: Sealed,
        }
    }
}

/// A list of diagnostics the compile made, as the rest of the core holds
/// it: read, never added to (ADR 0013, step D). Cheap to clone.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Diagnostics(Arc<Vec<Diagnostic>>);

impl Diagnostics {
    /// The list `list`, made in the compile.
    pub(in crate::compile) fn new(list: Vec<Diagnostic>) -> Diagnostics {
        Diagnostics(Arc::new(list))
    }
}

impl std::ops::Deref for Diagnostics {
    type Target = [Diagnostic];
    fn deref(&self) -> &[Diagnostic] {
        &self.0
    }
}

/// Where code outside the compile that runs for it (the style tables, a
/// side-by-side's sizes) says what it finds. Only the compile makes a sink
/// that keeps what it is told, and only the compile reads it back: outside
/// the compile no [`Diagnostic`] is made or held (ADR 0013, step D). What
/// runs again at run time (the style tables made anew from a reader's
/// values) tells a [`Sink::discarding`] one, which keeps nothing.
#[derive(Debug)]
pub(crate) struct Sink {
    found: Option<Vec<Diagnostic>>,
}

impl Sink {
    /// A sink that keeps what it is told, for the compile to read.
    pub(in crate::compile) fn new() -> Sink {
        Sink {
            found: Some(Vec::new()),
        }
    }

    /// A sink that keeps nothing: what the compile said is all that is
    /// said, and a run makes no diagnostic.
    pub(crate) fn discarding() -> Sink {
        Sink { found: None }
    }

    /// What it was told, in order.
    pub(in crate::compile) fn into_found(self) -> Vec<Diagnostic> {
        self.found.unwrap_or_default()
    }

    fn said(&mut self, d: impl FnOnce() -> Diagnostic) -> Said<'_> {
        Said(self.found.as_mut().and_then(|found| {
            found.push(d());
            found.last_mut()
        }))
    }

    /// A warning with code `code` about the element at `node`.
    pub(crate) fn warning(
        &mut self,
        code: &'static str,
        node: Option<NodeId>,
        message: String,
    ) -> Said<'_> {
        self.said(|| Diagnostic::warning(code, node, message))
    }

    /// The element at `node` is made as if `error`'s attribute were not
    /// written.
    pub(crate) fn error(&mut self, node: Option<NodeId>, error: &Error) -> Said<'_> {
        self.said(|| Diagnostic::error(node, error))
    }

    /// An accessibility finding of `level` (1 AA, 2 advisory) about the
    /// element at `node`.
    pub(crate) fn accessibility(
        &mut self,
        level: u8,
        code: &'static str,
        node: NodeId,
        message: String,
        args: Values,
    ) -> Said<'_> {
        self.said(|| Diagnostic::accessibility(level, code, node, message, args))
    }
}

/// What was just said to a [`Sink`], to add to; nothing for a discarding
/// one. It gives nothing back.
pub(crate) struct Said<'s>(Option<&'s mut Diagnostic>);

impl Said<'_> {
    /// The values that fill its coded message's blanks.
    pub(crate) fn args(mut self, args: Values) -> Self {
        if let Some(d) = self.0.as_mut() {
            d.args = texts(args);
        }
        self
    }

    /// The attribute of its node it is about.
    pub(crate) fn attribute(mut self, attribute: impl Into<String>) -> Self {
        if let Some(d) = self.0.as_mut() {
            d.attribute = Some(attribute.into());
        }
        self
    }

    /// At `node` instead.
    pub(crate) fn at(mut self, node: NodeId) -> Self {
        if let Some(d) = self.0.as_mut() {
            d.node = Some(node);
        }
        self
    }

    /// An error, not a warning.
    pub(crate) fn raised_to_error(mut self) -> Self {
        if let Some(d) = self.0.as_mut() {
            d.kind = Kind::Error;
        }
        self
    }
}

/// The parser's codes and the names of their blanks, as the `&'static str`
/// a diagnostic holds: each distinct one is kept once, for the life of the
/// process. Only what has the registry's form is taken, so the set stays
/// small whatever a document carries.
mod interned {
    use crate::fx::HashSet;
    use std::sync::{Mutex, OnceLock};

    /// At most this many distinct strings are kept.
    const CAP: usize = 1024;

    fn intern(s: &str) -> Option<&'static str> {
        static SET: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
        let mut set = SET.get_or_init(Default::default).lock().ok()?;
        if let Some(&k) = set.get(s) {
            return Some(k);
        }
        if set.len() >= CAP {
            return None;
        }
        let k: &'static str = Box::leak(s.to_string().into_boxed_str());
        set.insert(k);
        Some(k)
    }

    /// A code of the i18n registry's form, `doenet-` then a letter (e, w,
    /// i or a) and four digits.
    pub(super) fn registry_code(code: &str) -> Option<&'static str> {
        let rest = code.strip_prefix("doenet-")?.as_bytes();
        let ok = rest.len() == 5
            && matches!(rest[0], b'e' | b'w' | b'i' | b'a')
            && rest[1..].iter().all(u8::is_ascii_digit);
        ok.then(|| intern(code)).flatten()
    }

    /// The name of a blank: a word of at most 32 ASCII letters and digits.
    pub(super) fn arg_name(name: &str) -> Option<&'static str> {
        let ok = !name.is_empty()
            && name.len() <= 32
            && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
        ok.then(|| intern(name)).flatten()
    }
}

/// The order a list is reported in: by node, so the list follows the
/// document, with findings about the whole document last.
pub(crate) fn sort(list: &mut [Diagnostic]) {
    list.order_by(|a, b| {
        let key = |d: &Diagnostic| {
            (
                d.node.unwrap_or(NodeId::NONE),
                d.kind,
                d.code,
                d.message.clone(),
            )
        };
        key(a).cmp(&key(b))
    });
}

impl Error {
    /// The attribute of the element the error is about, when it is about
    /// one: a viewer marks the attribute (DIAGNOSTICS-2.3).
    pub fn attribute(&self) -> Option<&str> {
        match self {
            Error::AttributeWrittenAsReference { attr }
            | Error::BadKeyword { attr, .. }
            | Error::BadSize { attr, .. }
            | Error::BadPercentage { attr, .. }
            | Error::BadNumber { attr, .. }
            | Error::BadParameter { attr, .. }
            | Error::BadStyleValue { attr, .. }
            | Error::BadVariable { attr, .. }
            | Error::BadDomain { attr, .. }
            | Error::AtAttr { attr, .. }
            | Error::BadReference { attr, .. }
            | Error::EmptyAttribute { attr }
            | Error::BadValue { attr, .. } => Some(attr),
            Error::Several(list) => list[0].attribute(),
            Error::RepeatForTypes { .. } => Some("for"),
            Error::UnusableParameters { attr, .. } => attr.as_deref(),
            Error::ChoiceNotConstant(c) => Some(&c.attr),
            Error::ChoiceNotAnalysable { attr, .. } => Some(attr),
            Error::UnsupportedAttribute { attr, .. }
            | Error::UndeclaredModuleAttribute { attr }
            | Error::InvalidAttribute { attr, .. } => Some(attr),
            _ => None,
        }
    }

    /// The values that fill the coded message's blanks.
    pub(crate) fn args(&self) -> Values {
        match self {
            // The parser's own English stays out of the entry.
            Error::BadMath { text, reason } => {
                use crate::error::{MIXED_SHAPES, NO_PAIR, NO_POINT, NO_TUPLE, NOT_ONE_CELL};
                let (kind, text) = match reason.as_str() {
                    NOT_ONE_CELL | MIXED_SHAPES => ("reference", shown_label(text.trim())),
                    NO_POINT | NO_PAIR | NO_TUPLE => ("point", text.trim().to_string()),
                    _ => ("other", text.trim().to_string()),
                };
                Vec::from([("reason", kind.to_string()), ("text", text)])
            }
            Error::TooLarge(_) => Vec::from([("reason", "load".to_string())]),
            Error::ChoiceNotANumber { tag, attr, when } => Vec::from([
                ("componentType", tag.clone()),
                ("kind", "number".to_string()),
                ("when", when.clone()),
                ("attribute", attr.clone()),
            ]),
            Error::BooleanAsCount { shown } => Vec::from([
                ("reason", "booleanAsNumber".to_string()),
                ("form", "reference".to_string()),
                ("place", "attribute".to_string()),
                ("source", shown.clone()),
            ]),
            Error::GraphBoundsEqual(axes) => {
                Vec::from([("axes", axes.to_string()), ("bounds", "equal".to_string())])
            }
            // Its reason stays out of the entry, which says what is missing.
            Error::NoElement { tag, attr, text } => Vec::from([
                ("componentType", tag.clone()),
                ("attribute", attr.clone()),
                ("text", text.clone()),
            ]),
            Error::MissingAttribute { tag, attr, .. } => {
                Vec::from([("componentType", tag.clone()), ("attribute", attr.clone())])
            }
            Error::UnsupportedFor { reason, .. } | Error::BannedFor { reason, .. } => {
                Vec::from([("reason", reason.to_string())])
            }
            Error::TooFewOptions { wanted, options } => Vec::from([
                ("numToSelect", wanted.to_string()),
                ("numOptions", options.to_string()),
            ]),
            Error::IteratesCannot { args, .. } => args.to_vec(),
            Error::IteratesSizes { inputs, outputs } => Vec::from([
                ("inputs", inputs.to_string()),
                ("outputs", outputs.to_string()),
            ]),
            Error::ActionNeverActs { tag, target } => Vec::from([
                ("componentType", tag.clone()),
                ("reason", "fixed".to_string()),
                ("target", target.clone().unwrap_or_else(|| "none".into())),
            ]),
            Error::ActionCannotAct {
                tag, reason, args, ..
            } => (args.iter().cloned())
                .chain([
                    ("componentType", tag.to_string()),
                    ("reason", reason.to_string()),
                ])
                .collect(),
            Error::AttributeWrittenAsReference { attr } => Vec::from([("attribute", attr.clone())]),
            Error::AtAttr { error, .. } | Error::AtNode { error, .. } => error.args(),
            Error::Several(list) => list[0].args(),
            Error::UnusableParameters { args, .. } | Error::PropertyAfterSeveral { args, .. } => {
                args.to_vec()
            }
            Error::NameMissingInBranch { args, .. }
            | Error::NameTypeChangesWithBranch { args, .. }
            | Error::IndexIntoBranches { args, .. }
            | Error::NotInInterface { args, .. }
            | Error::ListKindsMix { args, .. } => args.to_vec(),
            // An error whatever the count: a list can hold any number
            // (LISTS-1.3). A property of several values is a list.
            Error::ExtendsSeveral {
                referent,
                kind,
                component_type,
            } => Vec::from([
                ("source", format!("${referent}")),
                ("componentType", component_type.clone()),
                (
                    "sourceType",
                    match kind.as_str() {
                        "property" => "list".to_string(),
                        tag => tag.trim_matches(['`', '<', '>']).to_string(),
                    },
                ),
                ("reason", "anyNumber".to_string()),
                ("itemsFit", "true".to_string()),
                ("indexSelectsOne", "true".to_string()),
            ]),
            Error::SelectVariantOptionCount {
                variant,
                options,
                num_to_select,
            } => Vec::from([
                ("variantName", variant.clone()),
                ("numOptions", options.to_string()),
                ("numToSelect", num_to_select.to_string()),
            ]),
            Error::SelectVariantWithoutOptions(variant)
            | Error::SelectVariantNotPossible(variant) => {
                Vec::from([("variantName", variant.clone())])
            }
            Error::PartOfAChoice { tag, parent } => Vec::from([
                ("componentType", tag.clone()),
                ("parentType", parent.to_string()),
            ]),
            // The cells core suggests no other spelling of a name.
            Error::UnknownName(name) => Vec::from([
                ("reference", format!("${name}")),
                ("kind", "name".to_string()),
                ("name", name.clone()),
                ("hasSuggestion", "false".to_string()),
            ]),
            Error::IndexBelowOne(written) => Vec::from([
                ("reference", format!("${written}")),
                ("kind", "index".to_string()),
                ("name", String::new()),
                ("hasSuggestion", "false".to_string()),
            ]),
            Error::UnknownProp { name, prop, tag } => Vec::from([
                ("reference", format!("{}.{prop}", shown_label(name))),
                ("componentType", tag.clone()),
                ("property", prop.clone()),
                ("hasSuggestion", "false".to_string()),
            ]),
            Error::CollectionHasNoProp {
                name,
                prop,
                tag,
                suggestion,
            } => Vec::from([
                ("reference", format!("{}.{prop}", shown_label(name))),
                ("name", prop.split('.').next().unwrap_or(prop).to_string()),
                ("component", tag.clone()),
                ("kind", "property".to_string()),
                ("suggestion", suggestion.clone()),
            ]),
            Error::PathTooDeep(shown)
            | Error::DynamicIndex(shown)
            | Error::BadIndex(shown)
            | Error::NotIndexable(shown)
            | Error::BoxedReferent(shown)
            | Error::NoDefaultProp(shown) => Vec::from([("reference", shown_label(shown))]),
            Error::IndexIntoSeveral {
                written,
                tag,
                iteration,
                count,
                child,
            } => Vec::from([
                ("reference", format!("${written}")),
                (
                    "container",
                    if *iteration { "iteration" } else { "group" }.into(),
                ),
                ("component", tag.clone()),
                ("count", count.to_string()),
                (
                    "child",
                    if child.is_some() { "named" } else { "unnamed" }.into(),
                ),
                (
                    "suggestion",
                    format!(
                        "${}.{}",
                        crate::error::before_index(written),
                        child.as_deref().unwrap_or("x")
                    ),
                ),
            ]),
            Error::IndexPastEnd(written) => Vec::from([
                ("reference", format!("${written}")),
                ("holds", "unknown".to_string()),
            ]),
            Error::NoCoordinate { written, dims } => Vec::from([
                ("reference", format!("${written}")),
                ("holds", "some".to_string()),
                ("count", dims.to_string()),
            ]),
            Error::NoEntry {
                display,
                entry,
                has,
                ..
            } => Vec::from([
                ("reference", format!("${display}[{entry}]")),
                (
                    "holds",
                    if has.count() == 0 { "none" } else { "some" }.to_string(),
                ),
                ("count", has.count().to_string()),
            ]),
            Error::AmbiguousIteration(shown, count) => Vec::from([
                ("reference", shown_label(shown)),
                ("count", count.to_string()),
            ]),
            Error::ValueDoesNotFit {
                referent,
                list,
                wants_text,
                prop,
                tag,
                ..
            } => Vec::from([
                ("reference", format!("${referent}")),
                ("property", prop.to_string()),
                ("componentType", tag.to_string()),
                (
                    "reason",
                    match (list, wants_text) {
                        (true, _) => "list",
                        (false, true) => "notText",
                        (false, false) => "text",
                    }
                    .into(),
                ),
            ]),
            // A copy the core can't make of more than one component says so
            // with no tag.
            Error::UncopyableType(what) => {
                let tag = what.chars().all(char::is_alphanumeric);
                Vec::from([(
                    "componentType",
                    if tag { what.as_str() } else { "none" }.to_string(),
                )])
            }
            Error::ArityMismatch {
                component_type,
                prop,
                expected,
                got,
            } => Vec::from([
                (
                    "componentType",
                    match component_type.as_str() {
                        "" => "none",
                        tag => tag,
                    }
                    .to_string(),
                ),
                ("property", prop.clone()),
                ("expected", expected.to_string()),
                ("got", got.to_string()),
            ]),
            Error::BadCollectType(tag) => {
                let meant = crate::error::collect_type_meant(tag);
                let mut args = Vec::from([
                    ("component", tag.clone()),
                    ("hasSuggestion", meant.is_some().to_string()),
                ]);
                args.extend(meant.map(|meant| ("suggestion", meant.to_string())));
                args
            }
            Error::TypeChainSeveral { types, .. } => Vec::from([("types", types.clone())]),
            Error::ListOfLists => Vec::from([("reason", "group".to_string())]),
            Error::CaseOfSeveral => Vec::from([("reason", "case".to_string())]),
            Error::IterationOfSeveral => Vec::from([("reason", "iteration".to_string())]),
            Error::RepeatOfLists(shown) | Error::SelectOfLists(shown) => Vec::from([
                (
                    "reason",
                    match self {
                        Error::RepeatOfLists(_) => "repeat",
                        _ => "select",
                    }
                    .to_string(),
                ),
                ("reference", shown.trim_matches('`').to_string()),
            ]),
            Error::CollectOfLists(shown, name) => Vec::from([
                ("reason", "collect".to_string()),
                ("reference", shown.trim_matches('`').to_string()),
                ("suggestion", format!("{name}[1]")),
            ]),
            Error::NoConstraintObject(tag) => Vec::from([("componentType", tag.clone())]),
            Error::AmbiguousName(name) => Vec::from([("reference", format!("${name}"))]),
            // Written with its `$$` (`$$s`).
            Error::EvaluatesNothing(written) => Vec::from([("reference", written.clone())]),
            Error::IndexSelectsNothing { reference, tag } => {
                Vec::from([("reference", reference.clone()), ("component", tag.clone())])
            }
            Error::SortOfGroup {
                component,
                count,
                first,
            } => Vec::from([
                ("component", component.clone()),
                ("itemKind", "group".to_string()),
                ("item", "group".to_string()),
                ("itemCount", count.to_string()),
                ("firstType", first.clone()),
            ]),
            // An input written, not copied.
            Error::InputNotShown { input, tag } => Vec::from([
                ("input", input.clone()),
                ("tag", tag.clone()),
                ("copied", "no".to_string()),
                ("reason", crate::error::input_unusable(tag).0.to_string()),
            ]),
            Error::PastedInputNotShown {
                input,
                tag,
                copy_tag,
                attribute,
            } => Vec::from([
                ("input", input.clone()),
                ("tag", tag.clone()),
                ("copied", "yes".to_string()),
                ("copyTag", copy_tag.clone()),
                ("copyAttribute", (*attribute).to_string()),
                ("reason", crate::error::input_unusable(tag).0.to_string()),
            ]),
            Error::UnsupportedTag(tag) => Vec::from([
                ("componentType", tag.clone()),
                ("hasSuggestion", "false".to_string()),
            ]),
            Error::InvalidAttribute {
                tag,
                attr,
                suggestion,
            } => {
                let mut args = Vec::from([
                    ("attribute", attr.clone()),
                    ("componentType", tag.clone()),
                    ("hasSuggestion", suggestion.is_some().to_string()),
                ]);
                args.extend(suggestion.clone().map(|s| ("suggestion", s)));
                args
            }
            Error::UndeclaredModuleAttribute { attr } => Vec::from([
                ("attribute", attr.clone()),
                ("componentType", "module".to_string()),
                ("hasSuggestion", "false".to_string()),
            ]),
            Error::UpdateValueTypeDisagrees {
                written,
                target_tag,
                ty,
            } => Vec::from([
                ("typeWritten", written.clone()),
                ("targetTag", target_tag.clone()),
                ("type", ty.clone()),
            ]),
            Error::ChoiceNotAnalysable {
                tag,
                attr,
                part,
                within,
            } => {
                let through = within.as_ref().map_or("other", |_| "component");
                let mut args = Vec::from([
                    ("through", through.to_string()),
                    ("attribute", attr.clone()),
                    ("componentType", tag.clone()),
                    ("part", part.clone()),
                ]);
                if let Some((reference, tag)) = within.as_deref() {
                    args.push(("reference", reference.clone()));
                    args.push(("throughType", tag.clone()));
                }
                args
            }
            // The referent as a reference names it (#4730).
            Error::ExtendModuleAttribute { referent, attr } => Vec::from([
                ("source", shown_label(referent)),
                ("attribute", attr.clone()),
            ]),
            Error::ExtendChildrenChangeContent {
                referent,
                tag,
                written: Some(written),
            } => Vec::from([
                ("componentType", tag.clone()),
                ("kind", "value".to_string()),
                ("source", referent.clone()),
                ("written", written.clone()),
            ]),
            Error::ExtendPresentationNotTaken {
                referent,
                tag,
                children,
            } => Vec::from([
                ("componentType", tag.clone()),
                ("kind", "presentation".to_string()),
                ("source", referent.clone()),
                (
                    "children",
                    (children.split(", "))
                        .map(|c| format!("`{c}`"))
                        .collect::<Vec<_>>()
                        .join(", "),
                ),
                ("childCount", children.split(", ").count().to_string()),
            ]),
            Error::ExtendAttributeChangesContent {
                attribute,
                referent,
                tag,
                source_is_list,
            } => {
                let mut args = Vec::from([
                    ("attribute", attribute.clone()),
                    ("componentType", tag.clone()),
                    ("source", referent.clone()),
                ]);
                if let Some(yes) = source_is_list {
                    args.push(("sourceIsList", if *yes { "yes" } else { "no" }.to_string()));
                }
                args
            }
            Error::SelectTooFewValues { need, length } => Vec::from([
                ("numToSelect", need.to_string()),
                ("length", length.to_string()),
            ]),
            Error::BadNumber { attr, text }
            | Error::BadSize { attr, text }
            | Error::BadPercentage { attr, text } => {
                Vec::from([("attribute", attr.clone()), ("value", text.clone())])
            }
            Error::BadValue { attr, text } => Vec::from([
                ("attribute", attr.clone()),
                ("value", text.clone()),
                (
                    "wanted",
                    if text.is_empty() { "some" } else { "other" }.to_string(),
                ),
            ]),
            Error::EmptyAttribute { attr } => Vec::from([("attribute", attr.clone())]),
            Error::BadReference { attr, text } => Vec::from([
                ("attribute", attr.clone()),
                ("value", text.clone()),
                ("wanted", "reference".to_string()),
            ]),
            Error::BadParameter { attr, text, wanted } => {
                let mut args = Vec::from([
                    ("attribute", attr.clone()),
                    ("value", text.clone()),
                    ("wanted", wanted.key().to_string()),
                ]);
                if let crate::error::Wanted::Whole(least, most) = wanted {
                    args.push(("least", least.to_string()));
                    args.push(("most", most.to_string()));
                }
                if let crate::error::Wanted::Outputs(n) = wanted {
                    args.push(("least", n.to_string()));
                }
                args
            }
            Error::BadKeyword {
                attr,
                text,
                allowed,
            } => Vec::from([
                ("attribute", attr.clone()),
                ("value", text.clone()),
                ("allowed", allowed.clone()),
            ]),
            Error::BadStyleValue { attr, text, takes } => {
                let (key, allowed) = match takes.strip_prefix("one of ") {
                    Some(words) => ("keyword", words),
                    None => (
                        match takes.as_str() {
                            "a number" => "number",
                            "a number from 0 to 1" => "opacity",
                            "a number 0 or more" => "notNegative",
                            "true or false" => "boolean",
                            _ => "color",
                        },
                        "",
                    ),
                };
                Vec::from([
                    ("attribute", attr.clone()),
                    ("value", text.clone()),
                    ("takes", key.to_string()),
                    ("allowed", allowed.to_string()),
                ])
            }
            Error::BadVariable { text, .. } => Vec::from([("value", text.clone())]),
            Error::SliderEmptyRange { from, to } => {
                Vec::from([("from", from.clone()), ("to", to.clone())])
            }
            Error::ClampEmptyRange { tag, lower, upper }
            | Error::WrapEmptyRange { tag, lower, upper } => Vec::from([
                ("componentType", tag.to_string()),
                ("lower", lower.clone()),
                ("upper", upper.clone()),
            ]),
            Error::UnsupportedAttribute { tag, attr } => {
                // What describes it, which the tag takes as a child.
                let ty = crate::components::ComponentType::from_tag(tag);
                let child = ["shortDescription", "title"].into_iter().find(|c| {
                    crate::dast::same_attr(c, attr) && ty.is_some_and(|t| t.takes_child(c))
                });
                let mut args = Vec::from([
                    ("attribute", attr.clone()),
                    ("componentType", tag.clone()),
                    ("reason", child.map_or("other", |_| "child").to_string()),
                ]);
                args.extend(child.map(|c| ("child", c.to_string())));
                args
            }
            Error::ChoiceDomain {
                tag, when, left, ..
            } => {
                let mut args = Vec::from([
                    ("componentType", tag.clone()),
                    ("kind", "unproven".to_string()),
                    ("when", when.clone()),
                ]);
                if let Some((left, need)) = left {
                    let primes = tag == "selectPrimeNumbers";
                    let kind = if primes { "primes" } else { "values" };
                    args.push(("kind", kind.to_string()));
                    args.push(("numValues", left.to_string()));
                    args.push(("numToSelect", need.to_string()));
                }
                args
            }
            // The loop is named by a label, not a tag: the message without
            // one (`composite-circular-dependency`, CORE-REQUESTS row 80).
            Error::Cycle(_) | Error::CycleAt { .. } => {
                Vec::from([("componentType", "none".to_string())])
            }
            Error::NoSuchAction {
                action, reference, ..
            } => Vec::from([("action", action.clone()), ("reference", reference.clone())]),
            Error::ChoiceNotConstant(c) => match &c.changeable {
                Some(changeable) => Vec::from([
                    ("attribute", c.attr.clone()),
                    ("componentType", c.tag.clone()),
                    ("reference", c.reference.clone()),
                    ("changeableType", changeable.clone()),
                    ("kind", if c.sampler { "sampler" } else { "other" }.into()),
                ]),
                None => Vec::from([
                    ("attribute", c.attr.clone()),
                    ("componentType", c.tag.clone()),
                    ("reference", c.reference.clone()),
                ]),
            },
            _ => Vec::new(),
        }
    }

    /// `self`, about attribute `attr` ([`Error::AtAttr`]).
    pub fn at_attr(self, attr: &str) -> Error {
        Error::AtAttr {
            attr: attr.to_string(),
            error: Box::new(self),
        }
    }

    /// The code of the diagnostic an error becomes: a `doenet-` code where
    /// the registry names the same situation, a `cells-` code otherwise.
    pub fn code(&self) -> &'static str {
        use Error::*;
        match self {
            AtAttr { error, .. } | AtNode { error, .. } => error.code(),
            Several(list) => list[0].code(),
            Json(_) => "cells-invalid-json",
            WireFormat(_) => "cells-invalid-wire-format",
            // component-type-invalid
            UnsupportedTag(_) | RetiredTag { .. } => "doenet-e0002",
            UnsupportedAttribute { .. } => "cells-unsupported-attribute",
            // attribute-invalid-for-component
            UndeclaredModuleAttribute { .. } | InvalidAttribute { .. } => "doenet-e0004",
            // extend-module-attribute
            ExtendModuleAttribute { .. } => "doenet-e0060",
            // extend-choice-input-choices
            ExtendChoiceInputChoices { .. } => "doenet-e0058",
            // extend-choice-input-shuffle-order
            ExtendChoiceInputShuffleOrder { .. } => "doenet-e0059",
            // extend-award-or-choice
            ExtendAwardOrChoice { .. } => "doenet-e0078",
            // extend-attribute-changes-content
            ExtendAttributeChangesContent { .. } => "doenet-e0056",
            // extend-children-change-content
            ExtendChildrenChangeContent { .. } | ExtendPresentationNotTaken { .. } => {
                "doenet-e0057"
            }
            // module-attribute-refers-to-itself
            ModuleAttributeReadsItself { .. } => "doenet-e0055",
            // reference-names-several
            AmbiguousName(_) => "doenet-e0105",
            // reference-no-referent: a name inside what another names.
            UnknownName(name) if name.contains(['.', '[']) => "doenet-w0104",
            // reference-names-nothing
            UnknownName(_) | IndexBelowOne(_) => "doenet-e0104",
            EvaluatesNothing(_) => "cells-evaluates-nothing",
            IndexSelectsNothing { .. } => "doenet-w0180",
            SortOfGroup { .. } => "doenet-e0077",
            // reference-property-not-on-component
            UnknownProp { .. } => "doenet-e0106",
            // reference-name-after-collection
            CollectionHasNoProp { .. } => "doenet-w0200",
            PathTooDeep(_) => "cells-path-too-deep",
            NoDefaultProp(_) => "cells-no-default-prop",
            NoValueToRead { .. } | BooleanAsCount { .. } => "doenet-w0203",
            ValueDoesNotFit { .. } => "cells-value-does-not-fit",
            UncopyableType(_) => "cells-uncopyable-type",
            // component-action-unavailable
            NoSuchAction { .. } => "doenet-w0102",
            // A container made into another tag (`type-change-from-container`),
            // else two types no chain relates (`type-change-unrelated`): ADR
            // 0064 §3 and §5.
            ExtendTypeMismatch { referent_type, .. } | ExtendNotA { referent_type, .. }
                if crate::components::ComponentType::from_tag(referent_type)
                    .and_then(|t| t.typing())
                    .is_some_and(|t| t.kind == crate::components::types::TypeKind::Content) =>
            {
                "doenet-e0063"
            }
            ExtendTypeMismatch { .. } | ExtendNotA { .. } => "doenet-e0065",
            ExtendsSeveral { .. } => "doenet-e0064",
            // The principles' code (`type-change-input-from-value`).
            InputFromValue { .. } => "doenet-e0062",
            PartOfAChoice { .. } => "doenet-e0061",
            BoxedReferent(_) => "cells-boxed-referent",
            ArityMismatch { .. } => "cells-arity-mismatch",
            ResponsesByIndex { .. } => "cells-banned",
            BadValue { .. } | BadReference { .. } | BadParameter { .. } => {
                "cells-bad-attribute-value"
            }
            BadKeyword { .. } => "cells-bad-keyword",
            NoElement { .. } => "cells-no-element",
            EmptyAttribute { .. } => "doenet-e0072",
            BadSize { .. } | BadPercentage { .. } => "cells-bad-size",
            // As the current core words it, but an error (DIAGNOSTICS-2.8).
            BadNumber { .. } => "doenet-i0051",
            SliderEmptyRange { .. } => "cells-slider-empty-range",
            ClampEmptyRange { .. } => "cells-clamp-empty-range",
            WrapEmptyRange { .. } => "cells-wrap-empty-range",
            BadStyleValue { .. } => "cells-bad-style-value",
            BadVariable { .. } => "doenet-w0017",
            BadDomain { .. } => "doenet-w0039",
            // composite-circular-dependency
            Cycle(_) | CycleAt { .. } => "doenet-e0005",
            DynamicIndex(_) => "cells-dynamic-index",
            // reference-index-not-a-number
            BadIndex(_) => "doenet-w0163",
            NotIndexable(_) => "cells-not-indexable",
            // reference-index-selects-child
            IndexIntoSeveral { .. } => "doenet-w0188",
            // reference-index-use-property
            IndexThroughProp(..) => "doenet-w0182",
            NoEntry { .. } | IndexPastEnd(_) | NoCoordinate { .. } => "cells-no-entry",
            AmbiguousIteration(..) => "cells-ambiguous-iteration",
            // collect-invalid-component-type
            BadCollectType(_) => "doenet-w0073",
            BadCollect => "cells-bad-collect",
            BadMath { .. } => "cells-bad-math",
            NeedLiveLists { otherwise, .. } => otherwise.code(),
            Unsupported(_)
            | UnsupportedFor { .. }
            | NoGridYet(_)
            | BranchListsDiffer { .. }
            | MoreItems(_)
            | NeverGiven(_) => "cells-unsupported",
            NoConstraintObject(_) => "cells-no-constraint-object",
            ListKindsMix { .. } => "doenet-e0076",
            // extend-answer-grading-attribute, extend-answer-children
            ExtendAnswerGrading { .. } => "doenet-e0083",
            ExtendAnswerChildren => "doenet-e0084",
            // repeat-for-items-of-several-types
            RepeatForTypes { .. } => "doenet-e0081",
            IteratesCannot { .. } => "cells-iterates-cannot",
            // function-iterates-input-output-mismatch
            IteratesSizes { .. } => "doenet-w0056",
            // answer-responses-of-several-types
            ResponseTypesInCases { .. } => "doenet-e0082",
            TypeCycle(_) => "cells-type-cycle",
            NoResponse(_) => "doenet-e0101",
            SeveralResponses(_) => "doenet-e0102",
            TypeChainSeveral { .. } => "cells-type-several",
            MathCommas(_) => "doenet-e0098",
            ListOfLists | CaseOfSeveral | IterationOfSeveral | RepeatOfLists(_)
            | CollectOfLists(..) | SelectOfLists(_) => "cells-list-of-lists",
            InputNotShown { .. } | PastedInputNotShown { .. } => "doenet-e0100",
            ListTypeUnknown(_) => "doenet-e0099",
            UpdateValueTypeDisagrees { .. } => "doenet-e0096",
            ActionNeverActs { .. } | ActionCannotAct { .. } => "cells-action-never-acts",
            MissingAttribute { .. } => "cells-missing-attribute",
            SelectVariantOptionCount { .. } => "doenet-e0032",
            SelectVariantWithoutOptions(_) => "doenet-e0033",
            SelectVariantNotPossible(_) => "doenet-e0034",
            OtherRelease { .. } => "cells-other-release",
            Banned(_) | BannedFor { .. } => "cells-banned",
            AttributeWrittenAsReference { .. } => "doenet-e0090",
            // CHOICES-1.5: the name changes its type with the branch shown,
            // or a branch lacks it.
            NotInInterface {
                types_differ: true, ..
            } => "doenet-e0094",
            NotInInterface { .. } => "doenet-e0093",
            // reference-name-missing-in-some-branch
            NameMissingInBranch { .. } => "doenet-e0093",
            // reference-name-type-changes-with-branch
            NameTypeChangesWithBranch { .. } => "doenet-e0094",
            IndexIntoBranches { code, .. } => code,
            PropertyAfterSeveral { .. } => "doenet-w0193",
            // property-type-undecided
            ResponseTypesUndecided { .. } => "doenet-e0091",
            OnlyFromItsTag { .. } => "doenet-e0071",
            ChoiceNotConstant(c) if c.changeable.is_some() => "doenet-e0070",
            ChoiceNotConstant(_) => "cells-choice-not-constant",
            ChoiceDomain { .. } | ChoiceNotANumber { .. } => "doenet-e0073",
            ChoiceNotAnalysable { .. } => "doenet-e0074",
            SelectTooFewValues { .. } => "doenet-e0036",
            UnusableParameters { code, .. } => code,
            CopyWithStateRedraws { .. } => "doenet-e0068",
            TooFewOptions { .. } => "doenet-e0035",
            CopyWithStateAddsOptions { .. } => "doenet-e0069",
            TooLarge(_) => "cells-too-large",
            GraphBoundsEqual(_) => "cells-graph-bounds-cross",
            Unchecked(_) => "cells-unchecked",
            Internal(_) | AwaitsClones { .. } => "cells-internal",
        }
    }
}

/// The values of `doenet-e0094`'s entry for reference `written` to name
/// `name`, whose type changes with the `branch` (`case`, `option` or
/// `item`) shown of `choice` (its name, or `<tag>` when it has none):
/// `kind` and its two types, as `(kind, first key, first, second key,
/// second)`.
pub(crate) fn type_change_args(
    written: &str,
    name: &str,
    branch: &str,
    choice: &str,
    (kind, k1, t1, k2, t2): (&str, &'static str, &str, &'static str, &str),
) -> Vec<(&'static str, String)> {
    let (has_name, container) = match choice.strip_prefix('<').and_then(|c| c.strip_suffix('>')) {
        Some(tag) => ("other", tag.to_string()),
        None => ("true", choice.to_string()),
    };
    vec![
        ("reference", written.to_string()),
        ("name", name.to_string()),
        ("kind", kind.to_string()),
        ("branch", branch.to_string()),
        ("hasName", has_name.to_string()),
        ("container", container),
        (k1, t1.to_string()),
        (k2, t2.to_string()),
    ]
}

/// The values of `doenet-e0093`'s entry, but the reference, for branch `k`
/// of choice `choice` (its name, or `<tag>` when it has none), a case of a
/// conditional (`reactive`) or an option of a select, or the `<else>`,
/// that has no `name`.
pub(crate) fn missing_name_args(
    name: &str,
    else_branch: bool,
    reactive: bool,
    k: usize,
    choice: &str,
) -> Vec<(&'static str, String)> {
    let (has_name, container) = match choice.strip_prefix('<').and_then(|c| c.strip_suffix('>')) {
        Some(tag) => ("other", tag.to_string()),
        None => ("true", choice.to_string()),
    };
    let branch = match (else_branch, reactive) {
        (true, _) => "else",
        (false, true) => "case",
        (false, false) => "option",
    };
    vec![
        ("name", name.to_string()),
        ("kind", "name".to_string()),
        ("branch", branch.to_string()),
        ("ordinal", (k + 1).to_string()),
        ("hasName", has_name.to_string()),
        ("container", container),
    ]
}

/// The values of `doenet-e0076`'s entry for a `<{component}>` of items of
/// type `first` (the `type` written on it when `first_written`, else a
/// component's) and `second`, a component's: none where either is a group,
/// a collection or a choice, which the entry words by what the core does
/// not keep.
pub(crate) fn list_mix_args(
    component: &str,
    first_written: bool,
    first: &str,
    second: &str,
) -> Vec<(&'static str, String)> {
    let one = |tag: &str| {
        let not_one = [
            "group",
            "sequence",
            "repeat",
            "conditionalContent",
            "select",
            "list",
        ];
        crate::components::ComponentType::from_tag(tag).is_some()
            && !not_one.contains(&tag)
            && !tag.ends_with("List")
    };
    if !one(second) || !(first_written || one(first)) {
        return Vec::new();
    }
    vec![
        ("component", component.to_string()),
        (
            "firstKind",
            if first_written { "type" } else { "one" }.to_string(),
        ),
        ("first", first.to_string()),
        ("secondKind", "one".to_string()),
        ("second", second.to_string()),
        ("suggestType", "other".to_string()),
        ("wrap", "other".to_string()),
    ]
}

#[cfg(test)]
mod made_only_in_the_compile {
    /// What makes a diagnostic, or a list that keeps one, is visible only
    /// in the compile (ADR 0013, step D): a tick or an action can't say
    /// one, so no message appears or goes as values change. The compiler
    /// holds the rest of the core to it; this holds the visibility.
    #[test]
    fn what_makes_a_diagnostic_is_the_compiles() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let text = std::fs::read_to_string(src.join("compile/diagnostics.rs")).unwrap();
        for declared in [
            "pub(in crate::compile) sealed: Sealed,",
            "pub(in crate::compile) fn error(node: Option<NodeId>, error: &Error) -> Diagnostic",
            "pub(in crate::compile) fn warning(code: &'static str",
            "pub(in crate::compile) fn info(code: &'static str",
            "pub(in crate::compile) fn accessibility(",
            "pub(in crate::compile) fn parse(",
            "pub(in crate::compile) fn new(list: Vec<Diagnostic>) -> Diagnostics",
            "pub(in crate::compile) fn new() -> Sink",
            "pub(in crate::compile) fn into_found(self) -> Vec<Diagnostic>",
        ] {
            assert!(text.contains(declared), "not as declared: {declared}");
        }
        for (at, _) in text.match_indices("\nimpl Diagnostic {") {
            let block = &text[at..];
            let block = &block[..block.find("\n}\n").unwrap()];
            assert!(
                !block.contains("pub fn"),
                "a Diagnostic made outside the compile"
            );
        }
        // Spelled in two parts, so this line is not what it looks for.
        let wider = concat!("pub(crate) fn ", "new(");
        assert!(
            !text.contains(wider),
            "a Sink or a list made outside the compile"
        );
        // No function of the compile wider than it gives one away made:
        // one that returns a Diagnostic by value (or a list or option of
        // them) is pub(in crate::compile) at most. A reader that lends one
        // (`&[Diagnostic]`) is no maker.
        let mut wide = Vec::new();
        let mut stack = vec![src.join("compile")];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    stack.push(path);
                    continue;
                }
                let file = std::fs::read_to_string(&path).unwrap();
                for (at, _) in file
                    .match_indices("pub(crate) fn ")
                    .chain(file.match_indices("pub fn "))
                {
                    let rest = &file[at..];
                    let signature = &rest[..rest.find(['{', ';']).unwrap_or(rest.len())];
                    let Some((_, ret)) = signature.split_once("->") else {
                        continue;
                    };
                    // The compile's own entry points, which run it on a DAST.
                    let entry = ["pub fn diagnose(", "pub fn lint("]
                        .iter()
                        .any(|e| signature.starts_with(e));
                    if !entry
                        && ret.contains("Diagnostic")
                        && !ret.contains("Diagnostics")
                        && !ret.contains('&')
                    {
                        wide.push(format!(
                            "{}: {}",
                            path.display(),
                            signature.lines().next().unwrap()
                        ));
                    }
                }
            }
        }
        assert!(wide.is_empty(), "made outside the compile: {wide:#?}");
        // What a tick returns holds no diagnostic.
        let tick = std::fs::read_to_string(src.join("tick/mod.rs")).unwrap();
        let outcome = &tick[tick.find("pub struct TickOutcome").unwrap()..];
        let outcome = &outcome[..outcome.find("\n}").unwrap()];
        assert!(
            !outcome.contains("Diagnostic"),
            "TickOutcome holds a diagnostic"
        );
    }
}
