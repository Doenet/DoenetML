//! An element's record: every attribute its type declares and its children
//! as the type reads them, parsed once by the compile into typed values,
//! each in the scope it was written in. A planner reads the record, never
//! the source; an extend's record is its own merged over the referent's.

use crate::compile::read::Rewriter;
use crate::compile::*;
use crate::components::{AttrDecl, AttrKind, ChildrenDecl, ChildrenKind};

/// The attributes that say how a math or an entry is read (TYPES-2.5): a
/// reference in one is an error at it, and the element is made without it.
pub(crate) const READING_SETTINGS: &[&str] = &[
    "format",
    "splitSymbols",
    "functionSymbols",
    "parseScientificNotation",
    "unionFromU",
];

/// What sort of literal an attribute's value failed to be.
#[derive(Clone, Copy)]
enum InvalidKind {
    Number,
    Size,
    Keyword(&'static [&'static str]),
}

/// The keywords an attribute among `choices` takes, as a diagnostic lists
/// them: a `k=v` choice is written `k`, and a `#` one is no keyword.
pub(crate) fn choices_allowed(choices: &[&str]) -> String {
    choices
        .iter()
        .filter(|c| !c.starts_with('#'))
        .map(|c| c.split_once('=').map_or(*c, |(k, _)| k))
        .filter(|k| !k.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

/// One declared attribute's value as the compile parsed it.
#[derive(Debug, Clone)]
pub(crate) enum AttrValue {
    /// Not written, by the element or by what it extends.
    Absent,
    /// `Scalar`, `Value` or `Flag`: a source.
    Scalar(Source),
    Point(PointAttr),
    Points(Vec<GivenPoint>),
    /// `Scalars`: a source per item.
    Scalars(Vec<Source>),
    /// `Entries`: the pieces of a list.
    Entries(Vec<ListPiece>),
    Bool(bool),
    Number(f64),
    /// `Literal`: the number, or the error reading it met, for the
    /// planner to meet when it reads it.
    Literal(Result<f64>),
    /// `LiteralFlag`: the flag, or none when it is no literal.
    LiteralFlag(Option<bool>),
    /// [`Content`].
    Content(ValueChildren),
    Text(String),
    /// `Choice`: the one it is among its choices.
    Choice(&'static str),
    /// `Length`.
    Length(crate::components::Length),
    Math(Box<[NodeId]>),
    Ref(RefId),
    /// `FlagOrWords`: the number another component holds its word as.
    Held(Source),
}

/// A point attribute as parsed: a point, or text that is no point (`A`),
/// which a planner may warn about rather than fail on (a circle's
/// center), with the error parsing it met.
#[derive(Debug, Clone)]
pub(crate) enum PointAttr {
    Point(GivenPoint),
    NotAPoint(Error),
    /// A point of one or three coordinates (#2989): its coordinates, and
    /// the error a type that takes a point of two meets reading it.
    OtherDims(Vec<Source>, Error),
}

impl PointAttr {
    /// The point, or the error parsing it met.
    pub(crate) fn point(self) -> Result<GivenPoint> {
        match self {
            PointAttr::Point(p) => Ok(p),
            PointAttr::NotAPoint(e) | PointAttr::OtherDims(_, e) => Err(e),
        }
    }
}

/// An element's declared attributes, parsed, by the attribute's position
/// among its type's declarations; and its children, as its type reads them.
#[derive(Debug, Clone, Default)]
pub(crate) struct Record {
    values: Vec<AttrValue>,
    children: Children,
    /// The tag the element is written with (`division` for a section).
    tag: String,
}

/// An element's children as its type reads them (`children:`), parsed:
/// its math text or its value, and the members of each group of element
/// children, by the group's position among its type's declarations.
#[derive(Debug, Clone, Default)]
pub(crate) struct Children {
    content: Content,
    groups: Vec<Vec<Member>>,
}

/// What the children say as math text or as a value: absent when they
/// say nothing (blank, or only presentation and group members).
#[derive(Debug, Clone, Default)]
enum Content {
    #[default]
    Absent,
    /// `Math`: the text and references, as written.
    Math(Box<[NodeId]>),
    /// `Value`.
    Value(ValueChildren),
    /// `List`.
    List(Vec<ListPiece>),
}

/// One piece of a list's children (`children: List`, ADR 0041): a piece
/// of text, math text with references inside its brackets, a reference,
/// or an element child. A reference or an element names a sequence whose
/// entries it contributes (decision 9: a reference's items are spliced),
/// one when it names a value.
#[derive(Debug, Clone)]
pub(crate) enum ListPiece {
    /// Text between spaces outside any bracket pair, trimmed: `2.5`,
    /// `(a, b)`.
    Text(String),
    /// A piece with references inside its brackets, `($a, 2)`: its text
    /// and references in order, read as math.
    Math(Vec<PieceFrag>),
    /// A reference, planned where it was written.
    Reference(RefId),
    /// An element child, a component of the list, read through a plan that
    /// names it (`<number>5</number>`).
    Element(RefId),
}

impl ListPiece {
    /// Whether it is math cut out of brackets that don't match, its own text
    /// with one of them alone: a blank (LISTS-1.6).
    pub(crate) fn cut_out_of_brackets(&self) -> bool {
        let text = |f: &PieceFrag| match f {
            PieceFrag::Text(text) => text.clone(),
            PieceFrag::Ref(_) => String::new(),
        };
        let text = match self {
            ListPiece::Text(text) => text.clone(),
            ListPiece::Math(frags) => frags.iter().map(text).collect(),
            ListPiece::Reference(_) | ListPiece::Element(_) => return false,
        };
        !crate::components::values::list::brackets_balance(text.chars())
    }
}

/// A `Link` attribute as parsed: literal text, or one reference to a
/// component.
#[derive(Debug, Clone)]
pub(crate) enum LinkAttr {
    Text(String),
    Component(RefId),
}

/// A part of a [`ListPiece::Math`]: text, or a reference.
#[derive(Debug, Clone)]
pub(crate) enum PieceFrag {
    Text(String),
    Ref(RefId),
}

/// Children read as a value (`children: Value`): a [`PropFrom::Children`]
/// prop's, or the value of a `<text>`, a `<boolean>` or an input.
#[derive(Debug, Clone)]
pub(crate) struct ValueChildren {
    /// The content: the children but layout and presentation.
    pub(crate) nodes: Box<[NodeId]>,
    pub(crate) value: ChildValue,
    /// The tag of the first element among them, which a value cannot hold.
    pub(crate) element: Option<String>,
    /// How many references they hold.
    pub(crate) references: usize,
}

/// What a value's children are, from their text and references (an
/// element among them aside).
#[derive(Debug, Clone)]
pub(crate) enum ChildValue {
    /// No content.
    Blank,
    /// One reference and no text, planned where it was written.
    Reference(RefId),
    /// Text and no reference: its text, joined, as written; and its
    /// string id when it is one text node.
    Text { text: String, id: Option<StrId> },
    /// Anything else: math text (text and references, or only elements).
    Math,
}

impl Record {
    /// This record without the attributes of `component_type` named in
    /// `names`: each absent, as though neither the element nor what it
    /// extends wrote it.
    pub(in crate::compile) fn without(
        mut self,
        component_type: ComponentType,
        names: &[&str],
    ) -> Self {
        for (i, decl) in component_type.def().attributes.iter().enumerate() {
            if names.contains(&decl.name) && i < self.values.len() {
                self.values[i] = AttrValue::Absent;
            }
        }
        self
    }
}

impl Children {
    /// Children that are the text `text` and nothing else, as though it
    /// were written: what a declared boolean module attribute written
    /// with no value is (`<module copy="$m" b/>`, PLACEMENT-1.3).
    pub(in crate::compile) fn literal_text(text: &str) -> Children {
        Children {
            content: Content::Value(ValueChildren {
                nodes: Box::new([]),
                value: ChildValue::Text {
                    text: text.to_string(),
                    id: None,
                },
                element: None,
                references: 0,
            }),
            groups: Vec::new(),
        }
    }
}

impl ValueChildren {
    /// No children.
    pub(crate) fn blank() -> Self {
        ValueChildren {
            nodes: Box::new([]),
            value: ChildValue::Blank,
            element: None,
            references: 0,
        }
    }
}

/// One element child of a group (`children: .. { constraints: [..] }`):
/// its type and its own record, parsed where it was written.
#[derive(Debug, Clone)]
pub(crate) struct Member {
    pub(crate) component_type: ComponentType,
    pub(crate) record: Record,
    /// Where it is written, for a diagnostic about it alone.
    pub(crate) node: NodeId,
    /// A `<conditionalContent>` of members (ADR 0135, a choice of
    /// constraints): each case's members, in the order of its cases, the
    /// ones of the case shown applied. Empty for any other member.
    pub(crate) cases: Vec<Vec<Member>>,
}

impl Record {
    fn get(&self, attr: Attr) -> &AttrValue {
        self.values.get(attr.index()).unwrap_or(&AttrValue::Absent)
    }

    pub(crate) fn scalar(&self, attr: Attr) -> Option<Source> {
        match self.get(attr) {
            AttrValue::Scalar(s) => Some(s.clone()),
            _ => None,
        }
    }

    pub(crate) fn point(&self, attr: Attr) -> Option<PointAttr> {
        match self.get(attr) {
            AttrValue::Point(p) => Some(p.clone()),
            _ => None,
        }
    }

    pub(crate) fn points(&self, attr: Attr) -> Vec<GivenPoint> {
        match self.get(attr) {
            AttrValue::Points(ps) => ps.clone(),
            _ => Vec::new(),
        }
    }

    /// A list of scalars: a source per item, none when absent.
    pub(crate) fn scalars(&self, attr: Attr) -> Vec<Source> {
        match self.get(attr) {
            AttrValue::Scalars(xs) => xs.clone(),
            _ => Vec::new(),
        }
    }

    /// The pieces of a list written in an attribute, none when absent.
    pub(crate) fn entries(&self, attr: Attr) -> Vec<ListPiece> {
        match self.get(attr) {
            AttrValue::Entries(pieces) => pieces.clone(),
            _ => Vec::new(),
        }
    }

    /// A 0/1 flag: its source, `default` when absent.
    pub(crate) fn flag(&self, attr: Attr, default: bool) -> Source {
        match self.get(attr) {
            AttrValue::Scalar(s) => s.clone(),
            _ => Source::given(if default { 1.0 } else { 0.0 }),
        }
    }

    pub(crate) fn bool(&self, attr: Attr, default: bool) -> bool {
        match self.get(attr) {
            AttrValue::Bool(b) => *b,
            _ => default,
        }
    }

    pub(crate) fn number(&self, attr: Attr, default: f64) -> f64 {
        match self.get(attr) {
            AttrValue::Number(v) => *v,
            _ => default,
        }
    }

    /// The number of the `Literal` at index `i` of the type's attributes,
    /// if it is one and was read.
    pub(in crate::compile) fn literal_at(&self, i: usize) -> Option<f64> {
        match self.values.get(i) {
            Some(AttrValue::Literal(Ok(v))) => Some(*v),
            _ => None,
        }
    }

    /// A `Literal`: its number, `default` when absent, or the error
    /// reading it met.
    pub(crate) fn literal(&self, attr: Attr, default: f64) -> Result<f64> {
        match self.get(attr) {
            AttrValue::Literal(v) => v.clone(),
            _ => Ok(default),
        }
    }

    /// A `Limit`: the number written, or the value followed, or the error
    /// reading it met.
    pub(crate) fn limit(&self, attr: Attr) -> Result<crate::components::Limit> {
        use crate::components::Limit;
        match self.get(attr) {
            AttrValue::Literal(v) => v.clone().map(Limit::Written),
            AttrValue::Scalar(v) => Ok(Limit::Live(v.clone())),
            _ => Ok(Limit::Written(f64::INFINITY)),
        }
    }

    /// Whether a `Limit` among the attributes of type `ty`, this record's,
    /// follows a value.
    pub(in crate::compile) fn limit_is_live(&self, ty: ComponentType) -> bool {
        ty.def()
            .attributes
            .iter()
            .zip(&self.values)
            .any(|(decl, v)| matches!((decl.kind, v), (AttrKind::Limit, AttrValue::Scalar(_))))
    }

    /// A `LiteralFlag`: none when absent, `Some(None)` when it is no
    /// literal.
    pub(crate) fn literal_flag(&self, attr: Attr) -> Option<Option<bool>> {
        match self.get(attr) {
            AttrValue::LiteralFlag(v) => Some(*v),
            _ => None,
        }
    }

    /// A [`Content`]: the value, none when absent.
    pub(crate) fn content(&self, attr: Attr) -> Option<ValueChildren> {
        match self.get(attr) {
            AttrValue::Content(v) => Some(v.clone()),
            _ => None,
        }
    }

    /// This record, of the tag `of` is written with: a clone's, which no
    /// tag writes, is its original's.
    pub(in crate::compile) fn tagged_as(mut self, of: &Record) -> Record {
        self.tag.clone_from(&of.tag);
        self
    }

    /// The tag the element is written with.
    pub(crate) fn tag(&self) -> &str {
        &self.tag
    }

    pub(crate) fn text(&self, attr: Attr) -> Option<String> {
        match self.get(attr) {
            AttrValue::Text(t) => Some(t.clone()),
            _ => None,
        }
    }

    /// A `TextOrRef`: the text written, or the reference.
    pub(crate) fn text_or_ref(&self, attr: Attr) -> Option<crate::components::OrRef<String>> {
        use crate::components::OrRef;
        match self.get(attr) {
            AttrValue::Text(t) => Some(OrRef::Literal(t.clone())),
            AttrValue::Ref(p) => Some(OrRef::Ref(*p)),
            _ => None,
        }
    }

    /// A `Choice`: the one written, none when absent.
    pub(crate) fn choice(&self, attr: Attr) -> Option<&'static str> {
        match self.get(attr) {
            AttrValue::Choice(c) => Some(c),
            _ => None,
        }
    }

    /// A `FlagOrWords`: the word written, the text referenced, or the flag.
    pub(crate) fn word_flag(&self, attr: Attr) -> Option<crate::components::WordFlag> {
        use crate::components::WordFlag;
        match self.get(attr) {
            AttrValue::Choice(c) => Some(WordFlag::Word(c)),
            AttrValue::Ref(p) => Some(WordFlag::Text(*p)),
            AttrValue::Scalar(s) => Some(WordFlag::Flag(s.clone())),
            AttrValue::Held(s) => Some(WordFlag::Held(s.clone())),
            _ => None,
        }
    }

    /// A `ChoiceOrRef`: the choice written, or the reference.
    pub(crate) fn choice_or_ref(
        &self,
        attr: Attr,
    ) -> Option<crate::components::OrRef<&'static str>> {
        use crate::components::OrRef;
        match self.get(attr) {
            AttrValue::Choice(c) => Some(OrRef::Literal(c)),
            AttrValue::Ref(p) => Some(OrRef::Ref(*p)),
            _ => None,
        }
    }

    /// A `LengthOrRef`: the length written, or the reference.
    pub(crate) fn length_or_ref(
        &self,
        attr: Attr,
    ) -> Option<crate::components::OrRef<crate::components::Length>> {
        use crate::components::OrRef;
        match self.get(attr) {
            AttrValue::Length(l) => Some(OrRef::Literal(*l)),
            AttrValue::Ref(p) => Some(OrRef::Ref(*p)),
            _ => None,
        }
    }

    pub(crate) fn math(&self, attr: Attr) -> Option<Box<[NodeId]>> {
        match self.get(attr) {
            AttrValue::Math(nodes) => Some(nodes.clone()),
            _ => None,
        }
    }

    /// Every `Ref` or `Component` attribute's reference, in declaration
    /// order.
    pub(crate) fn attr_references(&self) -> impl Iterator<Item = RefId> + '_ {
        self.values.iter().filter_map(|v| match v {
            AttrValue::Ref(p) => Some(*p),
            _ => None,
        })
    }

    /// Every attribute's references, in declaration order: a `Ref`'s, a
    /// scalar's that is one, and a list's pieces' (#4944).
    pub(in crate::compile) fn value_references(&self) -> Vec<RefId> {
        use crate::compile::ir::Sel;
        use crate::compile::ir::source::{Arg, Flow};
        let scalar = |s: &Source| match s {
            Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole))) => Some(*p),
            _ => None,
        };
        let mut refs = Vec::new();
        for v in &self.values {
            match v {
                AttrValue::Ref(p) => refs.push(*p),
                AttrValue::Scalar(s) => refs.extend(scalar(s)),
                AttrValue::Scalars(xs) => refs.extend(xs.iter().filter_map(scalar)),
                AttrValue::Entries(pieces) => {
                    refs.extend(pieces.iter().filter_map(|piece| match piece {
                        ListPiece::Reference(p) | ListPiece::Element(p) => Some(*p),
                        _ => None,
                    }))
                }
                _ => {}
            }
        }
        refs
    }

    /// A `Ref` or a `Component`: the reference, none when absent.
    #[allow(dead_code)]
    pub(crate) fn reference(&self, attr: Attr) -> Option<RefId> {
        match self.get(attr) {
            AttrValue::Ref(p) => Some(*p),
            _ => None,
        }
    }

    /// A `Link`: its text, or the component it names; none when absent.
    pub(crate) fn link(&self, attr: Attr) -> Option<LinkAttr> {
        match self.get(attr) {
            AttrValue::Text(t) => Some(LinkAttr::Text(t.clone())),
            AttrValue::Ref(p) => Some(LinkAttr::Component(*p)),
            _ => None,
        }
    }

    /// `children: Math`: the math text, none when there is none.
    pub(crate) fn child_math(&self) -> Option<Box<[NodeId]>> {
        match &self.children.content {
            Content::Math(nodes) => Some(nodes.clone()),
            _ => None,
        }
    }

    /// `children: Value`: the value, blank when there is none.
    pub(crate) fn child_value(&self) -> ValueChildren {
        match &self.children.content {
            Content::Value(v) => v.clone(),
            _ => ValueChildren::blank(),
        }
    }

    /// `children: List`: the entries, none when there are no children.
    pub(crate) fn child_list(&self) -> Vec<ListPiece> {
        self.list_pieces().to_vec()
    }

    /// `children: List`: the entries, borrowed.
    pub(crate) fn list_pieces(&self) -> &[ListPiece] {
        match &self.children.content {
            Content::List(pieces) => pieces,
            _ => &[],
        }
    }

    /// The members of group `i` ([`ChildrenDecl::groups`]).
    pub(crate) fn group(&self, i: usize) -> Vec<Member> {
        self.children.groups.get(i).cloned().unwrap_or_default()
    }

    /// [`Self::merged_over`], where a list's entries this record writes
    /// replace the referent's instead of following them: what a module's
    /// attribute gives (ADR 0117, #4206).
    pub(crate) fn replacing_over(self, referent: &Record) -> Record {
        let mut theirs = referent.clone();
        if matches!(self.children.content, Content::List(_)) {
            theirs.children.content = Content::Absent;
        }
        self.merged_over(&theirs)
    }

    /// [`Self::merged_over`] for a copy that holds its referent's children
    /// and then its own (a choice input's choices, #4426): the referent's
    /// members come before those written in it.
    pub(crate) fn adding_to(mut self, referent: &Record) -> Record {
        for (own, theirs) in (self.children.groups.iter_mut()).zip(&referent.children.groups) {
            if !own.is_empty() {
                own.splice(0..0, theirs.iter().cloned());
            }
        }
        self.merged_over(referent)
    }

    /// The record with every absent value taken from `referent`'s: the
    /// element's own values over the referent's. Children merge the same
    /// way, each part on its own: the referent's math text or value when
    /// the element has none, and the referent's members of a group of which
    /// the element has none.
    pub(crate) fn merged_over(mut self, referent: &Record) -> Record {
        let n = self.values.len().max(referent.values.len());
        self.values.resize(n, AttrValue::Absent);
        for (i, v) in referent.values.iter().enumerate() {
            if matches!(self.values[i], AttrValue::Absent) {
                self.values[i] = v.clone();
            }
        }
        match (&mut self.children.content, &referent.children.content) {
            (Content::Absent, theirs) => self.children.content = theirs.clone(),
            // A list's entries written inside its extend come after the
            // referent's (REFERENCES-1.6).
            (Content::List(own), Content::List(theirs)) => {
                own.splice(0..0, theirs.iter().cloned());
            }
            _ => {}
        }
        let n = self
            .children
            .groups
            .len()
            .max(referent.children.groups.len());
        self.children.groups.resize(n, Vec::new());
        for (i, g) in referent.children.groups.iter().enumerate() {
            if self.children.groups[i].is_empty() {
                self.children.groups[i] = g.clone();
            }
        }
        self
    }

    /// Whether it gives attribute `i`, its position among the type's.
    pub(in crate::compile) fn gives(&self, i: usize) -> bool {
        (self.values.get(i)).is_some_and(|v| !matches!(v, AttrValue::Absent))
    }

    /// Whether it has content that is its value.
    pub(in crate::compile) fn has_content(&self) -> bool {
        match &self.children.content {
            Content::Absent => false,
            Content::Math(nodes) => !nodes.is_empty(),
            _ => true,
        }
    }

    /// The record with attribute `i` (its position among the type's
    /// declarations) given `value` where the element wrote none: an extend
    /// of a prop read as that attribute (ADR 0073).
    pub(crate) fn given_attr(mut self, i: usize, value: AttrValue) -> Record {
        if self.values.len() <= i {
            self.values.resize(i + 1, AttrValue::Absent);
        }
        if matches!(self.values[i], AttrValue::Absent) {
            self.values[i] = value;
        }
        self
    }

    /// The record with attribute `i` (its position among the type's
    /// declarations) `value`, which the element didn't write, whatever it is
    /// where none is written.
    pub(in crate::compile) fn reading_attr(mut self, i: usize, value: AttrValue) -> Record {
        if self.values.len() <= i {
            self.values.resize(i + 1, AttrValue::Absent);
        }
        self.values[i] = value;
        self
    }

    /// This record without content that is its value, as though neither the
    /// element nor what it extends wrote any.
    pub(in crate::compile) fn without_content(mut self) -> Record {
        self.children.content = Content::Absent;
        self
    }

    /// The record with reference `p` as its one child where the element
    /// wrote no content, read as a type that reads its children as a list
    /// (`List`) or as a value (`Value`) reads one: an extend of a prop
    /// read as the children (ADR 0073). None for a type that reads them
    /// otherwise.
    pub(crate) fn given_child_reference(
        mut self,
        p: RefId,
        node: NodeId,
        kind: ChildrenKind,
    ) -> Option<Record> {
        // Content of no nodes is none written: `<text extend="$t.v"></text>`,
        // or the structure a `$t.words` child stands as (#2988).
        let written = match &self.children.content {
            Content::Absent => false,
            Content::Value(v) => !(v.nodes.is_empty() && matches!(v.value, ChildValue::Blank)),
            _ => true,
        };
        if written {
            return Some(self);
        }
        self.children.content = match kind {
            // Math read from source nodes (an `<angle>`'s measure, REFERENCES-2.2):
            // the `$x` the extend wrote, as if written in it.
            ChildrenKind::Math if node != NodeId::NONE => Content::Math(Box::new([node])),
            ChildrenKind::List => Content::List(vec![ListPiece::Reference(p)]),
            ChildrenKind::Value => Content::Value(ValueChildren {
                nodes: Box::new([]),
                value: ChildValue::Reference(p),
                element: None,
                references: 1,
            }),
            _ => return None,
        };
        Some(self)
    }

    /// The record with text `id` (`text`) as its children, read as a
    /// value's, where the element wrote no content: what a group of one
    /// text holds, of a text extending it (LISTS-2.4).
    pub(crate) fn given_child_text(mut self, text: String, id: StrId) -> Record {
        if matches!(self.children.content, Content::Absent) {
            self.children.content = Content::Value(ValueChildren {
                nodes: Box::new([]),
                value: ChildValue::Text { text, id: Some(id) },
                element: None,
                references: 0,
            });
        }
        self
    }

    /// The record with `pieces` as its children, read as a list's, where
    /// the element wrote no content (ADR 0073).
    pub(crate) fn given_children(mut self, pieces: Vec<ListPiece>) -> Record {
        if matches!(self.children.content, Content::Absent) {
            self.children.content = Content::List(pieces);
        }
        self
    }

    /// The record with `pieces` before the entries it holds, read as a
    /// list's (REFERENCES-1.6).
    pub(crate) fn with_entries_first(mut self, mut pieces: Vec<ListPiece>) -> Record {
        pieces.extend_from_slice(self.list_pieces());
        self.children.content = Content::List(pieces);
        self
    }

    /// Whether it is a list's that writes an entry as text, no component
    /// of its own, or that writes none, its source's being its entries.
    pub(crate) fn writes_entries_as_text(&self) -> bool {
        match &self.children.content {
            Content::Absent => true,
            Content::List(pieces) => {
                (pieces.iter()).any(|p| matches!(p, ListPiece::Text(_) | ListPiece::Math(_)))
            }
            _ => false,
        }
    }

    /// Every reference and math text the record holds rewritten, for a
    /// record read from another template. Whether it lost content the path
    /// can't rewrite: elements among math or text, and members.
    pub(in crate::compile) fn rebase(&mut self, rw: &mut dyn Rewriter) -> Lost {
        for v in &mut self.values {
            match v {
                AttrValue::Scalar(s) => rebase_source(s, rw),
                AttrValue::Scalars(xs) => {
                    for s in xs {
                        rebase_source(s, rw);
                    }
                }
                AttrValue::Point(PointAttr::Point(p)) => rebase_point(p, rw),
                AttrValue::Points(ps) => {
                    for p in ps {
                        rebase_point(p, rw);
                    }
                }
                AttrValue::Ref(p) => rw.reference(p),
                AttrValue::Entries(pieces) => rebase_pieces(pieces, rw),
                AttrValue::Content(v) => match &mut v.value {
                    ChildValue::Reference(p) => rw.reference(p),
                    // Math text names nodes planned where the referent
                    // sits: through a path, the copy takes none.
                    ChildValue::Math if !rw.same_template() => *v = ValueChildren::blank(),
                    _ => {}
                },
                _ => {}
            }
        }
        if rw.same_template() {
            // Its text's nodes are read where they are written; a sole
            // reference and a list's items name the copy's own (#4438).
            match &mut self.children.content {
                Content::List(pieces) => rebase_pieces(pieces, rw),
                Content::Value(ValueChildren {
                    value: ChildValue::Reference(p),
                    ..
                }) => rw.reference(p),
                _ => {}
            }
            return Lost::default();
        }
        // Children name nodes planned where the referent sits. A list's
        // pieces and a sole reference are planned already, and rewritten;
        // text and references are read where they are written
        // (`Arenas::written_at`); an element among them, or a member, a
        // path cannot rewrite, so the copy takes none and its planning
        // says so.
        // A `<choice>`'s own record is rewritten as this one is (#5386);
        // another member may name a component, which no path reaches.
        let mut members = false;
        for m in self.children.groups.iter_mut().flatten() {
            members |= !m.component_type.plays(Role::Choice) || !m.cases.is_empty() || {
                let lost = m.record.rebase(rw);
                lost.content || lost.members
            };
        }
        if members {
            self.children.groups.clear();
        }
        let keeps = match &mut self.children.content {
            Content::Absent => true,
            Content::Math(nodes) => rw.no_elements(nodes),
            Content::List(pieces) => {
                rebase_pieces(pieces, rw);
                true
            }
            Content::Value(v) => match &mut v.value {
                ChildValue::Blank | ChildValue::Text { .. } => true,
                ChildValue::Reference(p) => {
                    rw.reference(p);
                    v.nodes = Box::new([]);
                    true
                }
                ChildValue::Math => rw.no_elements(&v.nodes),
            },
        };
        if !keeps {
            self.children.content = Content::Absent;
        }
        Lost {
            content: !keeps,
            members,
        }
    }
}

/// What a record read from another template lost ([`Record::rebase`]).
#[derive(Debug, Clone, Copy, Default)]
pub(in crate::compile) struct Lost {
    /// Its math text or value, an element in it.
    pub(in crate::compile) content: bool,
    /// Its members (a point's constraints).
    pub(in crate::compile) members: bool,
}

/// Every reference in a list's pieces rewritten.
fn rebase_pieces(pieces: &mut [ListPiece], rw: &mut dyn Rewriter) {
    for piece in pieces {
        match piece {
            ListPiece::Reference(p) | ListPiece::Element(p) => rw.reference(p),
            ListPiece::Math(frags) => {
                for frag in frags {
                    if let PieceFrag::Ref(p) = frag {
                        rw.reference(p);
                    }
                }
            }
            ListPiece::Text(_) => {}
        }
    }
}

pub(in crate::compile) fn rebase_source(s: &mut Source, rw: &mut dyn Rewriter) {
    match s {
        Source::Flow(Flow::Alias(Arg::Ref(p, _))) => rw.reference(p),
        Source::Flow(Flow::Op(_, args)) => {
            for a in args {
                if let Arg::Ref(p, _) = a {
                    rw.reference(p);
                }
            }
        }
        Source::Flow(
            Flow::Math(id)
            | Flow::Symbol(id)
            | Flow::MathHandle(id, _)
            | Flow::MathValue(id)
            | Flow::SymExpr(id, _)
            | Flow::MathWritten(id, _)
            | Flow::MathEntry(id)
            | Flow::WrittenEntry(id),
        ) => rw.expr(id),
        Source::Leaf(Leaf::Scope(ScopeConst::SeedEntry(p, q))) => {
            rw.reference(p);
            rw.reference(q);
        }
        Source::Leaf(Leaf::Scope(
            ScopeConst::SeedOf(Arg::Ref(p, _)) | ScopeConst::SeedOr(Arg::Ref(p, _), _),
        )) => rw.reference(p),
        _ => {}
    }
}

fn rebase_point(p: &mut GivenPoint, rw: &mut dyn Rewriter) {
    match p {
        GivenPoint::Ref(p) | GivenPoint::Iteration(p) | GivenPoint::Item(p, _) => rw.reference(p),
        GivenPoint::Tuple(xy) => {
            for s in xy {
                rebase_source(s, rw);
            }
        }
        GivenPoint::Tuple3(xyz) => {
            for s in xyz {
                rebase_source(s, rw);
            }
        }
    }
}

/// The flags read as the document loads, which a reference to what can
/// change can't give, each with the tags it is one on (none for every tag):
/// whether an input takes a list is its type (TYPES-2.5, #3625), and the
/// others decide how the component is wired.
const READ_AT_LOAD: &[(&str, &[&str])] = &[
    ("list", &[]),
    ("asList", &[]),
    ("disableAfterCorrect", &[]),
    ("allowUnsorted", &[]),
    ("revealAll", &["cascade"]),
    ("hideFutureSections", &["cascade"]),
    ("alwaysVisible", &["bezierControls"]),
    ("number", &["odeSystem"]),
    ("handGraded", &["matching", "cardSort", "pretzel"]),
    ("shuffle", &["parsons"]),
];

/// Whether flag `attr` of a `tag` is read as the document loads; one that
/// may follow a value (not `literal`) on the tags named alone.
fn is_read_at_load(tag: &str, attr: &str, literal: bool) -> bool {
    (READ_AT_LOAD.iter()).any(|(a, on)| {
        crate::dast::same_attr(a, attr)
            && (literal && on.is_empty() || on.contains(&tag))
            // A sort's or a shuffle's is reported with the lists' (link).
            && !(*a == "asList" && matches!(tag, "sort" | "shuffle"))
    })
}

/// Reading the source, an element's record: every attribute its type declares
/// and its children, parsed once into typed values. Run by parsing; a planner
/// reads the record, never the source.
impl Reader<'_> {
    /// Element `e`'s record: every attribute its planner's type declares,
    /// and its children as the type reads them, parsed from the element's
    /// own source where the element sits.
    pub(in crate::compile) fn parse_record(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
    ) -> Result<Record> {
        let Elem {
            node,
            planned_as,
            name_scope: scope,
            ..
        } = self.outlined(t).elems[e.index()];
        // The `<choiceInput>` an answer's `<choice>`s are sugar for reads
        // the answer's attributes and children as its own (ADR 0088). One
        // made for an option's (`<p extend="$s"/>`) is in no answer.
        if node == NodeId::NONE
            && scope != ElemId::NONE
            && planned_as.plays(Role::ImplicitChoiceInput)
        {
            let answer = self.outlined(t).elems[scope.index()].node;
            // So made with its answer, it has only what its link gives it.
            if answer != NodeId::NONE {
                return self.parse_node_record(ar, t, scope, answer, planned_as);
            }
        }
        // A module's attribute naming it is its content instead (ADR 0117),
        // read where the module's attributes are: from its parent.
        let given = self.module_attr(ar, t, e);
        if let Some((module, a)) = given {
            self.warn_module_case(ar, t, e, module, a);
        }
        // A boolean written bare is true, as any boolean attribute is
        // (PLACEMENT-1.3).
        let given = given.map(|(_, a)| a);
        if planned_as.tag() == "boolean" && given.is_some_and(|a| self.dast.attr_is_blank(a)) {
            return self.bare_boolean_record(ar, t, e, node, planned_as);
        }
        let given_scope = match given {
            Some(_) => self.module_attr_scope(ar, t, e),
            None => scope,
        };
        // An option of text alone, named whole, is a `<text>` of its own
        // (`text_options_named_whole`): a type reading its children as a
        // value, which reads the option's.
        let source = self.outlined(t).elems[e.index()].source();
        if node == NodeId::NONE
            && planned_as.def().children.kind == ChildrenKind::Value
            && source != NodeId::NONE
            && self.dast.kind(source) == NodeKind::Element
            && (self.dast.str(source) == "option"
                // A case of a conditional in a boolean, a boolean of its
                // own reading the case (#5217); one of words alone, a text
                // of its own (#5628).
                // The group is what the parser wraps a case's content in.
                || matches!(planned_as.tag(), "boolean" | "text")
                    && matches!(
                        self.dast.str(source),
                        "case" | "else" | "conditionalContent" | "group"
                    ))
        {
            // The parser puts what a case holds in a `<group>`: it stands for
            // its content (PLACEMENT-1.1), so a `$ref` or a literal alone
            // there is read as one, and a write reaches it.
            let mut kids = self.dast.children(source);
            while planned_as.tag() == "boolean"
                && let &[group] = kids
                && self.dast.kind(group) == NodeKind::Element
                && self.dast.str(group) == "group"
                && self.dast.attrs(group).next().is_none()
            {
                kids = self.dast.children(group);
            }
            let children = self.parse_children(
                ar,
                t,
                scope,
                kids,
                &planned_as.def().children,
                planned_as.tag(),
            )?;
            return Ok(Record {
                values: vec![AttrValue::Absent; planned_as.def().attributes.len()],
                children,
                tag: String::new(),
            });
        }
        // A repeat rebuilt in a copy of a container that counts its own:
        // its source's DoenetML, read where it sits (#4645). So is a list
        // over a value settled again in one.
        if self.rebuilt_counts_its_own(t, e) || self.outlined(t).elems[e.index()].list_whole_again()
        {
            let n_warnings = ar.warnings.len();
            let record = self.parse_node_record(ar, t, scope, source, planned_as);
            ar.warnings.truncate(n_warnings);
            return record;
        }
        if node == NodeId::NONE {
            let decls = planned_as.def().attributes;
            // The hidden `<number>` of an expression index (CORE-REQUESTS
            // row 134): the index is its content.
            let index = self.settled().index_expr_nodes.get(&(t, e));
            let children = match given {
                None if let Some(kids) = index => self.parse_children(
                    ar,
                    t,
                    scope,
                    kids,
                    &planned_as.def().children,
                    planned_as.tag(),
                )?,
                Some(a) => self.given_children(ar, t, given_scope, a, planned_as)?,
                None => Children::default(),
            };
            return Ok(Record {
                values: vec![AttrValue::Absent; decls.len()],
                children,
                tag: String::new(),
            });
        }
        self.one_value_commas(node, self.outlined(t).elems[e.index()].component_type)?;
        let mut record = self.parse_node_record(ar, t, scope, node, planned_as)?;
        // A copy of one of another `type`: its source's DoenetML read as
        // its own type, under what the copy writes (COPIES-1.8, #4754).
        if let Some(&r) = self.settled().retyped_copies.get(&(t, e)) {
            let Elem {
                node, name_scope, ..
            } = self.outlined(t).elems[r.index()];
            let said = ar.warnings.len();
            let of = self.parse_node_record(ar, t, name_scope, node, planned_as)?;
            ar.warnings.truncate(said);
            record.children = of.children;
            for (own, of) in record.values.iter_mut().zip(of.values) {
                if matches!(own, AttrValue::Absent) {
                    *own = of;
                }
            }
        }
        // A list of a repeat written as its `extend` or `copy` alone: the
        // reference is its content (names.md, #3015).
        if self.settled().extend_as_content.contains(&(t, e))
            && let Some(a) = ["extend", "copy", "copyWithState"]
                .iter()
                .find_map(|name| self.dast.attr(node, name))
        {
            // Then what is written in it (REFERENCES-1.9), a piece of its
            // own: `$s` and `3` are two, not `$s3`.
            let tag = self.dast.str(node);
            let decl = &planned_as.def().children;
            let extended =
                self.parse_children(ar, t, scope, self.dast.attr_children(a), decl, tag)?;
            let written = self.parse_children(ar, t, scope, self.dast.children(node), decl, tag)?;
            record.children = match (extended, written) {
                (
                    Children {
                        content: Content::List(mut pieces),
                        groups,
                    },
                    Children {
                        content: Content::List(more),
                        ..
                    },
                ) => {
                    pieces.extend(more);
                    Children {
                        content: Content::List(pieces),
                        groups,
                    }
                }
                (
                    extended,
                    Children {
                        content: Content::Absent,
                        ..
                    },
                ) => extended,
                _ => {
                    let kids = [self.dast.attr_children(a), self.dast.children(node)].concat();
                    self.parse_children(ar, t, scope, &kids, decl, tag)?
                }
            };
        }
        // A list holding the copy of a repeat, or of a list of another
        // type, its `copy` names: that copy, a piece of it (#5896).
        if let Some(&x) = self.settled().pasted_lists.get(&(t, e)) {
            let p = ar.push_ref(RefPlan::made(
                0,
                vec![Step::Elem(x)],
                None,
                RefDisplay::Spelled("<repeat>".into()),
            ));
            // Before what is written in it (COPIES-1.9, #4767).
            match &mut record.children.content {
                Content::List(pieces) if self.dast.extend_attr_count(node) > 0 => {
                    pieces.insert(0, ListPiece::Element(p));
                }
                _ => {
                    record.children = Children {
                        content: Content::List(vec![ListPiece::Element(p)]),
                        groups: vec![Vec::new(); planned_as.def().children.groups.len()],
                    };
                }
            }
        }
        if let Some(a) = given {
            record.children = self.given_children(ar, t, given_scope, a, planned_as)?;
        }
        // A value tag's `initialValue` is its content, which planning
        // holds once made (COPIES-1.7, #3244); with content, `copy` or
        // `extend`, which give the value too, an error.
        if let Some(a) = self.dast.attr(node, "initialValue")
            && planned_as
                .def()
                .attributes
                .iter()
                .any(|d| d.name == "initialValue")
        {
            if !matches!(record.children.content, Content::Absent)
                || self.dast.extend_attr_count(node) > 0
            {
                return Err(Error::Banned(format!(
                    "a <{}> with initialValue and also content, copy or extend: each gives its value; write one",
                    self.dast.str(node)
                )));
            }
            record.children = self.given_children(ar, t, scope, a, planned_as)?;
        }
        Ok(record)
    }

    /// The content a module's attribute `a`, read in `scope`, gives a
    /// component of type `ty` (module.types): written empty, a text's is
    /// the empty text and a list's no entries, instead of none of its own;
    /// a number may be in scientific notation, as in any attribute.
    fn given_children(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        a: AttrId,
        ty: ComponentType,
    ) -> Result<Children> {
        if matches!(ty.tag(), "number" | "integer")
            && let Some(v) =
                (self.attr_text(a)).and_then(|x| crate::compile::read::scientific_literal(&x))
        {
            return Ok(Children::literal_text(&v.to_string()));
        }
        let (kids, spec) = (self.dast.attr_children(a), &ty.def().children);
        let mut children = self.parse_children(ar, t, scope, kids, spec, ty.tag())?;
        if self.dast.attr_is_blank(a) {
            match spec.kind {
                ChildrenKind::Value => children = Children::literal_text(""),
                ChildrenKind::List => children.content = Content::List(Vec::new()),
                _ => {}
            }
        }
        Ok(children)
    }

    /// Whether element `e` of template `t` is a repeat a copy of its
    /// container rebuilt (COPIES-1.10), planned from its source's
    /// DoenetML where it sits, so its count is its own (#4645): one
    /// written plainly, not an extend or copy itself, whose count is read
    /// through a reference, which may name what the copy holds.
    pub(in crate::compile) fn rebuilt_counts_its_own(&self, t: TemplateId, e: ElemId) -> bool {
        let el = &self.outlined(t).elems[e.index()];
        let d = self.dast;
        el.node == NodeId::NONE
            && el.source() != NodeId::NONE
            && !el.cloned
            && el.copy == CopyKind::Copy
            && el.extend.is_some()
            && matches!(el.body, Body::Repeat { .. })
            && el.planned_as.def().machinery.is_none()
            && d.kind(el.source()) == NodeKind::Element
            && d.extend_attr_count(el.source()) == 0
            && d.attrs(el.source()).any(|a| self.attr_text(a).is_none())
    }

    /// The source node clone `e` is made from: its original's, followed
    /// through clones of clones.
    pub(in crate::compile) fn clone_source(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
    ) -> Option<NodeId> {
        // Its original may be in an outer template: a copy in an iteration
        // of what is outside it.
        let mut at = (t, e);
        for _ in 0..1000 {
            let el = &self.outlined(at.0).elems[at.1.index()];
            if el.node != NodeId::NONE {
                return Some(el.node);
            }
            if !el.cloned {
                return None;
            }
            let next = self.static_target(ar, at.0, el.extend?)?;
            if next == at {
                return None;
            }
            at = next;
        }
        None
    }

    /// The record of clone `e` of a `copy` whose literal attribute (a
    /// select's `numToSelect`) is read through a reference, which may
    /// reach what a module's attribute gives: the count the module
    /// instance passes ([`Self::count_text`]). A clone has its original's
    /// record, so this one is its own, parsed from its original's source
    /// where `e` sits, as an element written there would be; the original
    /// gives the diagnostics, once. A `copyWithState` keeps its
    /// original's record.
    pub(in crate::compile) fn clone_counted_record(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
    ) -> Option<Result<Record>> {
        let el = &self.outlined(t).elems[e.index()];
        if !el.cloned || el.copy != CopyKind::Copy {
            return None;
        }
        let node = self.clone_source(ar, t, e)?;
        // A count written is its original's; only one read through a
        // reference may differ.
        let referenced = el.planned_as.def().attributes.iter().any(|decl| {
            matches!(decl.kind, AttrKind::Literal { .. } | AttrKind::Limit)
                && self
                    .dast
                    .attr_peek(node, decl.name)
                    .is_some_and(|a| self.attr_text(a).is_none())
        });
        // Or one reference to a component a module's attribute may give
        // content (a select's letters to exclude), which the plan may read
        // as text (#4944).
        // A repeat's count follows its own way (a structural sequence).
        // Only a type that draws reads its parameters so: the plans of
        // others (a circle's radius) are shared, as they read nothing at
        // the load.
        let given = || {
            !matches!(el.body, Body::Repeat { .. })
                && el.planned_as.creates_variants().is_some()
                && self.dast.attrs(node).any(|a| {
                    self.attr_text(a).is_none()
                        && self
                            .single_macro(a)
                            .and_then(|m| self.literal_target(t, el.name_scope, m))
                            .is_some_and(|(tt, x)| self.declares_module_attr(ar, tt, x))
                })
        };
        let referenced = referenced || given();
        if !referenced {
            return None;
        }
        let n_warnings = ar.warnings.len();
        let record = self.parse_node_record(ar, t, el.name_scope, node, el.planned_as);
        ar.warnings.truncate(n_warnings);
        Some(record)
    }

    /// The record of element `e`, a boolean a module's attribute written
    /// with no value gives its content: its own attributes, and the
    /// content `true` (PLACEMENT-1.3).
    fn bare_boolean_record(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
        node: NodeId,
        planned_as: ComponentType,
    ) -> Result<Record> {
        let children = Children::literal_text("true");
        if node == NodeId::NONE {
            let decls = planned_as.def().attributes;
            return Ok(Record {
                values: vec![AttrValue::Absent; decls.len()],
                children,
                tag: String::new(),
            });
        }
        let scope = self.outlined(t).elems[e.index()].name_scope;
        let mut record = self.parse_node_record(ar, t, scope, node, planned_as)?;
        record.children = children;
        Ok(record)
    }

    /// A literal attribute (`numToSelect`): a number written, or one
    /// reference to a component whose content is a number written,
    /// resolved where the element sits (ADR 0028's scope constant, as
    /// amended). A count read through a reference makes the element's
    /// unique variants uncountable, an info the variants give
    /// (`doenet-i0023`, CHOICES-2.10). Anything
    /// else is refused: a count computed from a value would be read
    /// before any value is computed.
    fn literal_count(
        &self,
        ar: &Arenas,
        t: TemplateId,
        scope: ElemId,
        a: AttrId,
        name: &str,
    ) -> Result<f64> {
        if self.attr_text(a).is_some() {
            return self.literal_attr(a, name);
        }
        let refused = || {
            Error::Banned(format!(
                "'{name}' must be a number written, or a reference to a component whose content is one: a count computed from a value is read before any value is computed"
            ))
        };
        let m = self.single_macro(a).ok_or_else(refused)?;
        let refused = || {
            self.cycle_through_holder(t, scope, m)
                .unwrap_or_else(refused)
        };
        let (tt, target) = self.literal_target(t, scope, m).ok_or_else(refused)?;
        let text = self.count_text(ar, tt, target).ok_or_else(refused)?;
        text.trim().parse::<f64>().map_err(|_| refused())
    }

    /// Whether attribute `a`, a list's `maxNumber`, follows a value: it is
    /// no number written, nor a reference to one no reader changes, by an
    /// input bound to it or an action (ATTRIBUTES-1.2, #5412).
    pub(in crate::compile) fn limit_follows(
        &self,
        ar: &Arenas,
        t: TemplateId,
        scope: ElemId,
        a: AttrId,
    ) -> bool {
        self.attr_text(a).is_none()
            && (self.literal_count(ar, t, scope, a, "maxNumber").is_err()
                || self.reads_an_input(t, scope, self.dast.attr_children(a))
                || self
                    .single_macro(a)
                    .and_then(|m| self.literal_target(t, scope, m))
                    .is_some_and(|(tt, x)| self.action_writes(tt, x)))
    }

    /// The text of component `at`, which a literal attribute reads as a
    /// count: its content written, or, where a module's attribute gives
    /// its content (ADR 0117), what that module instance writes. A
    /// `copyWithState` keeps the choices it copies, so a count it passes
    /// changes none: the count stays its source's (COPIES-1.3).
    fn count_text(&self, ar: &Arenas, t: TemplateId, at: ElemId) -> Option<String> {
        let node = self.outlined(t).elems[at.index()].node;
        if let Some((module, a)) = self.module_attr(ar, t, at)
            && self.outlined(t).elems[module.index()].copy != CopyKind::CopyWithState
        {
            return self.attr_text(a);
        }
        (node != NodeId::NONE)
            .then(|| self.element_text(node))
            .flatten()
    }

    /// A module's attribute written in another case than the name it
    /// declares is applied, with a warning at it, for one release
    /// (NAMES-2.2, #4462).
    pub(in crate::compile) fn warn_module_case(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
        module: ElemId,
        a: AttrId,
    ) {
        let d = self.dast;
        let written = d.attr_name(a).to_string();
        let declared = d.strings.get(self.outlined(t).elems[e.index()].name).trim();
        let at = self.outlined(t).elems[module.index()].node;
        if written != declared
            && !ar
                .warnings
                .iter()
                .any(|w| w.node == Some(at) && w.attribute.as_deref() == Some(written.as_str()))
        {
            let mut warning = crate::diagnostics::Diagnostic::warning(
                "doenet-w0197",
                Some(at),
                format!(
                    "Attribute names are case-sensitive: write `{declared}`, not `{written}`, on a `<module>`. It is applied for now, but will be an error in a later release."
                ),
            );
            warning.attribute = Some(written.clone());
            warning.args = crate::diagnostics::texts(vec![
                ("attribute", written),
                ("suggestion", declared.to_string()),
                ("componentType", "module".to_string()),
            ]);
            ar.warnings.push(warning);
        }
    }

    /// What a `copyWithState` of a module passes that clone `e`'s
    /// attributes read, through the references written in them and those
    /// the values they name read in turn (`numToSelect="$n"`, `n` written
    /// `$k+1`): the module copy, by template, and its attribute, once each
    /// (COPIES-1.3). A choice `e` makes keeps its source's, so these are
    /// held at the source's values. A choice made again in a copied
    /// container (#3839) is read from its source's node, or `written`,
    /// the element it was made again from, when the caller knows it. One
    /// written in a template, as an iteration's, is held when the
    /// template is in a `copyWithState`.
    pub(in crate::compile) fn held_module_attrs(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
        written: Option<NodeId>,
    ) -> Vec<(TemplateId, ElemId, AttrId)> {
        let el = &self.outlined(t).elems[e.index()];
        let mut held = Vec::new();
        let made_again = !el.cloned && el.node == NodeId::NONE && el.source() != NodeId::NONE;
        let in_copy = |mut at: TemplateId| {
            for _ in 0..64 {
                let Some((pt, pe)) = self.outlined(at).parent else {
                    return false;
                };
                if self.outlined(pt).elems[pe.index()].copy == CopyKind::CopyWithState {
                    return true;
                }
                at = pt;
            }
            false
        };
        let held_here = match el.copy {
            // Or made in an iteration of a repeat in one (#4944).
            CopyKind::CopyWithState => {
                el.cloned || made_again || el.node != NodeId::NONE && in_copy(t)
            }
            _ => el.node != NodeId::NONE && in_copy(t),
        };
        if !held_here {
            return held;
        }
        let source = match written {
            Some(n) => Some(n),
            None if el.node != NodeId::NONE => Some(el.node),
            None if made_again => Some(el.source()),
            None => self.clone_source(ar, t, e),
        };
        let Some(node) = source else {
            return held;
        };
        let d = self.dast;
        let macros_in = |nodes: &[NodeId]| -> Vec<NodeId> {
            (nodes.iter())
                .filter(|&&n| d.kind(n) == NodeKind::Macro)
                .copied()
                .collect()
        };
        let mut work: Vec<(TemplateId, ElemId, NodeId)> = d
            .attrs(node)
            .flat_map(|a| macros_in(d.attr_children(a)))
            .map(|m| (t, el.name_scope, m))
            .collect();
        let mut seen: Vec<(TemplateId, ElemId)> = Vec::new();
        while let Some((st, scope, m)) = work.pop() {
            // The references in its indices (`$ns[$k]`) too.
            for part in d.macro_parts(m) {
                for index in d.part_indices(part) {
                    work.extend(macros_in(index).into_iter().map(|r| (st, scope, r)));
                }
            }
            let Some((at_t, at)) = self.literal_target(st, scope, m) else {
                continue;
            };
            if seen.contains(&(at_t, at)) || seen.len() > 64 {
                continue;
            }
            seen.push((at_t, at));
            if let Some((module, given)) = self.module_attr(ar, at_t, at) {
                if self.outlined(at_t).elems[module.index()].copy == CopyKind::CopyWithState
                    && !held.contains(&(at_t, module, given))
                {
                    held.push((at_t, module, given));
                }
                continue;
            }
            // A value that reads one: the references in what it writes.
            let x = &self.outlined(at_t).elems[at.index()];
            if x.planned_as.def().flags.container {
                continue;
            }
            let Some(written) = self.clone_source(ar, at_t, at) else {
                continue;
            };
            let refs = macros_in(d.children(written))
                .into_iter()
                .chain(d.attrs(written).flat_map(|a| macros_in(d.attr_children(a))));
            work.extend(refs.map(|r| (at_t, x.name_scope, r)));
        }
        held
    }

    /// The text element `node` holds when it holds text alone: a number
    /// written as its content.
    fn element_text(&self, node: NodeId) -> Option<String> {
        let d = self.dast;
        let mut text = String::new();
        for &c in d.children(node) {
            match d.kind(c) {
                NodeKind::Text => text.push_str(d.str(c)),
                NodeKind::Other => {}
                _ => return None,
            }
        }
        Some(text)
    }

    /// A comma outside brackets in what element `node`, of type
    /// `component_type`, reads its content as, one math value (LISTS-1.7):
    /// `doenet-e0098`, saying what to write instead
    /// ([`one_value`](crate::components::one_value)). A `<mathInput list>`
    /// keeps its commas. An attribute's is `Reader::attr_commas`.
    fn one_value_commas(&self, node: NodeId, component_type: ComponentType) -> Result<()> {
        let d = self.dast;
        if let Some(fix) = component_type.content_one_value()
            && d.says_list(node) != Some(true)
            && let Some(items) = self.several_written(d.children(node))
        {
            let message =
                crate::components::one_value::comma_message(d.str(node), None, fix, &items);
            return Err(Error::MathCommas(message));
        }
        Ok(())
    }

    /// The record of `node`, an element of type `component_type` (an
    /// element, or a member of a group of one's children), planned from
    /// `scope`.
    fn parse_node_record(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        node: NodeId,
        component_type: ComponentType,
    ) -> Result<Record> {
        let def = component_type.def();
        let decls: &'static [AttrDecl] = def.attributes;
        let mut record = Record {
            values: Vec::with_capacity(decls.len()),
            children: Children::default(),
            tag: self.dast.str(node).to_string(),
        };
        for decl in decls {
            // A `hide` written as a condition (`hide="not $b"`,
            // ATTRIBUTES-1.3), which the type's planner reads, or planning
            // after it (`Planning::hide_condition`).
            // So is a `prefill` its planner reads as one (#3649).
            let by_planner = match decl.name {
                "hide" => true,
                "prefill" => def.flags.prefill_condition,
                _ => false,
            };
            if by_planner && self.condition_attr(node, decl.name) {
                record.values.push(AttrValue::Absent);
                continue;
            }
            let value = self.parse_attr(ar, t, scope, node, decl)?;
            let value = self.or_unwritten(ar, t, component_type.unwritten(decl.name), value);
            record.values.push(value);
        }
        // An operator's operands split as a list's (LISTS-1.6, #5686,
        // #5718); its plan splits those not numbers or maths again
        // (`Planning::split_joined`).
        let joins = component_type.joins_references()
            || matches!(
                component_type.list_entry(),
                Some(crate::components::EntryKind::Number | crate::components::EntryKind::Math)
            );
        let was = std::mem::replace(&mut ar.refs_join, joins);
        let children = self.parse_children(
            ar,
            t,
            scope,
            self.dast.children(node),
            &def.children,
            self.dast.str(node),
        );
        ar.refs_join = was;
        record.children = children?;
        Ok(record)
    }

    /// The children of `node` as `decl` reads them, planned from `scope`.
    /// Layout and presentation are no content. An element child
    /// is a member of the group that names its type; one no group takes is an error when
    /// the type has groups, and math text's (as written) when it has none.
    fn parse_children(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        kids: &[NodeId],
        decl: &ChildrenDecl,
        tag: &str,
    ) -> Result<Children> {
        let mut children = Children {
            content: Content::Absent,
            groups: vec![Vec::new(); decl.groups.len()],
        };
        if matches!(decl.kind, ChildrenKind::None | ChildrenKind::Rendered)
            && decl.groups.is_empty()
        {
            return Ok(children);
        }
        let d = self.dast;
        let owner = tag;
        let mut content = Vec::new();
        for &n in kids {
            if self.is_not_content(n) {
                continue;
            }
            // A `<setup>` adds nothing to what it is written in: no
            // content, no member (PLACEMENT-1.4, #3278).
            if d.kind(n) == NodeKind::Element && d.str(n) == "setup" {
                continue;
            }
            if d.kind(n) != NodeKind::Element || decl.groups.is_empty() {
                if !self.adds_no_choice(ar, t, scope, n, decl, tag) {
                    content.push(n);
                }
                continue;
            }
            // A curve's function with a name or an `extend` is an element
            // of its own, read as a reference to it (#5263, #5539).
            if ComponentType::from_tag(tag)
                .is_some_and(ComponentType::draws_functions_written_in_it)
                && d.is_function_apart(n)
            {
                content.push(n);
                continue;
            }
            let tag = d.str(n);
            // A `<group>` of members puts them among its parent's
            // (PLACEMENT-1.2): `<point><group><constrainToGrid/></group>`.
            if let Some(members) = self.grouped_members(n, decl) {
                for m in members {
                    let member = self.parse_member(ar, t, scope, m, decl, None)?;
                    let g = decl
                        .groups
                        .iter()
                        .position(|g| g.types.contains(&member.component_type))
                        .expect("a member's group");
                    children.groups[g].push(member);
                }
                continue;
            }
            // A `<conditionalContent>` among choices holds choices of the
            // input, each there while its case is shown (#4447).
            if choice_of(decl).is_some()
                && let Some(cases) = d.choice_cases(n)
            {
                for m in cases.into_iter().flat_map(|c| c.choices) {
                    let member = self.parse_member(ar, t, scope, m, decl, None)?;
                    if made_by_reference(d, m) {
                        continue;
                    }
                    let g = decl
                        .groups
                        .iter()
                        .position(|g| g.types.contains(&member.component_type))
                        .expect("a member's group");
                    children.groups[g].push(member);
                }
                continue;
            }
            // A `<conditionalContent>` of members is one, its cases'
            // applied while that case is shown (ADR 0135):
            // `<point><conditionalContent><case condition="$b">
            // <constrainToGrid/></case></conditionalContent></point>`.
            if let Some((g, member)) = self.case_members(ar, t, scope, n, decl)? {
                children.groups[g].push(member);
                continue;
            }
            // In a list, an element no group takes is an entry (a point
            // list's `<point>`, beside its constraints, #4255).
            if decl.kind == ChildrenKind::List
                && !decl
                    .groups
                    .iter()
                    .any(|g| g.types.iter().any(|k| k.def().tags.contains(&tag)))
            {
                content.push(n);
                continue;
            }
            // An element in a value position is content, read as a
            // reference to the element built for it (ADR 0113).
            // An evaluation inlined there (`$$f(2)`, ADR 0088) is too.
            if matches!(decl.kind, ChildrenKind::Math | ChildrenKind::Value)
                && (self.value_elem(t, n).is_some() || tag == "evaluate")
                && !decl
                    .groups
                    .iter()
                    .any(|g| g.types.iter().any(|k| k.def().tags.contains(&tag)))
            {
                content.push(n);
                continue;
            }
            // Among math members, a `<list>` writing no attribute, of text
            // and references alone, is what it holds (a `<controlVectors>`'s
            // `<list>$v1 $v2</list>`, #2995). One with attributes is no
            // member, an error below.
            if decl.kind == ChildrenKind::Math
                && tag == "list"
                && d.attrs(n).next().is_none()
                && d.children(n)
                    .iter()
                    .all(|&c| d.kind(c) != NodeKind::Element)
                && !decl
                    .groups
                    .iter()
                    .any(|g| g.types.iter().any(|k| k.def().tags.contains(&tag)))
            {
                content.extend(
                    d.children(n)
                        .iter()
                        .copied()
                        .filter(|&c| !self.is_not_content(c)),
                );
                continue;
            }
            // Among a point's constraints, a tag none of them is does nothing,
            // a warning at it, or an input an error at it, and the point is
            // made of the rest (DIAGNOSTICS-2.1, REFERENCES-1.11, #5351).
            if decl.kind == ChildrenKind::Math
                && decl.groups.iter().any(|g| g.name == "constraints")
                && !(decl.groups.iter())
                    .any(|g| g.types.iter().any(|k| k.def().tags.contains(&tag)))
            {
                crate::compile::stages::outline::mark_read(d, n);
                if !self.report_input_in_value(ar, n) {
                    let children = format!("`<{}>`", d.str(n));
                    ar.warn_with(
                        n,
                        "doenet-w0107",
                        &format!(
                            "Invalid children for `<{owner}>`: Found invalid children: {children}"
                        ),
                        Vec::from([
                            ("componentType", owner.to_string()),
                            ("children", children.clone()),
                            ("rowOfTabular", "false".to_string()),
                        ]),
                    );
                }
                continue;
            }
            let member = self.parse_member(ar, t, scope, n, decl, None)?;
            // A choice made with `extend` or `copyWithState` is an error at
            // it, boxed before its input, and no choice of it (ANSWERS-2.2).
            if member.component_type.plays(crate::components::Role::Choice)
                && made_by_reference(d, n)
            {
                continue;
            }
            let g = decl
                .groups
                .iter()
                .position(|g| g.types.contains(&member.component_type))
                .expect("a member's group");
            children.groups[g].push(member);
        }
        children.content = match decl.kind {
            _ if content.is_empty() => Content::Absent,
            // A type that reads only groups reads no text or reference.
            ChildrenKind::None | ChildrenKind::Rendered => {
                let names: Vec<&str> = decl.groups.iter().map(|g| g.name).collect();
                return Err(Error::Unsupported(format!(
                    "the children of <{}> must be among its {}",
                    tag,
                    names.join(" or ")
                )));
            }
            ChildrenKind::Math => Content::Math(content.into()),
            // The blank text between two pieces of content is kept, so a
            // join of them keeps the space between (`$verb $animal`).
            ChildrenKind::Value => {
                let spaced = self.with_inner_blanks(kids, &content);
                // A `<number>`'s one reference to a select of several names
                // it whole, a list where one value is read (LISTS-1.7), and
                // a `<text>`'s is its picks (LISTS-1.1).
                let kind = ComponentType::from_tag(tag).and_then(ComponentType::text_kind);
                let number = matches!(kind, Some(crate::components::TextKind::Number(_)));
                let text = matches!(kind, Some(crate::components::TextKind::Text(_)));
                let several = (number || text && spaced.len() == 1)
                    && spaced
                        .iter()
                        .any(|&n| self.several_picks(ar, t, scope, n).is_some());
                let was = std::mem::replace(&mut ar.whole_select, several);
                let children = self.parse_value_children(ar, t, scope, spaced);
                ar.whole_select = was;
                let mut children = children?;
                // A reference to a group of what is written in it is read
                // as that content, as in a `<math>` (REFERENCES-1.3, #5646).
                if number
                    && let ChildValue::Reference(p) = children.value
                    && (self.group_of_text(ar, t, p).is_some()
                        || self.group_of_several(ar, t, p).is_some())
                {
                    children.value = ChildValue::Math;
                }
                Content::Value(children)
            }
            // The blank text between two references is kept too: it
            // separates them (`$a $b` is two entries, `$a$b` one, #4885).
            ChildrenKind::List => {
                let spaced = self.with_inner_blanks(kids, &content);
                Content::List(self.parse_list_children(ar, t, scope, tag, &spaced)?)
            }
        };
        Ok(children)
    }

    /// Whether `n`, a child of an input of choices (`decl`, written as
    /// `tag`), is a bare reference to a choice: whether that one was
    /// submitted, not the choice, so it adds none to the input, a warning
    /// at it (`doenet-w0210`, choiceInput.choice-reference, #2097).
    fn adds_no_choice(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        n: NodeId,
        decl: &ChildrenDecl,
        tag: &str,
    ) -> bool {
        let d = self.dast;
        let Some(choice) = choice_of(decl).filter(|_| self.names_a_choice(ar, t, scope, n)) else {
            return false;
        };
        let choice = choice.tag();
        let reference = format!("${}", d.macro_display(n));
        let message = format!(
            "`{reference}` is whether that `<{choice}>` was submitted, not the choice, so it \
             adds no choice to this `<{tag}>`. To include the choice, write \
             `<{choice} copy=\"{reference}\"/>`."
        );
        ar.warn_with(
            n,
            "doenet-w0210",
            &message,
            [("reference", reference)].into(),
        );
        true
    }

    /// Whether `n`, planned from `scope` of `t`, is a bare reference to a
    /// `<choice>`, and not to a property of one (`$c.selected`).
    pub(in crate::compile) fn names_a_choice(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        n: NodeId,
    ) -> bool {
        let d = self.dast;
        if d.kind(n) != NodeKind::Macro || d.macro_has_index(n) {
            return false;
        }
        let Ok(p) = self.plan_ref_naming(ar, t, scope, n) else {
            return false;
        };
        self.static_target(ar, t, p).is_some_and(|(rt, re)| {
            let el = &self.outlined(rt).elems[re.index()];
            el.component_type.plays(Role::Choice)
                && el.name != StrId::NONE
                && d.macro_path(n).last() == Some(&el.name)
        })
    }

    /// The members a `<group>` (a type looked through, choosing nothing)
    /// written with no attribute but a name holds, when it holds members
    /// of `decl`'s groups and nothing else; None otherwise. Nested groups
    /// are looked through too.
    fn grouped_members(&self, n: NodeId, decl: &ChildrenDecl) -> Option<Vec<NodeId>> {
        let d = self.dast;
        let tag = d.str(n);
        // A `<shuffle>` or a `<sort>` among choices orders them, a group
        // the choice input reads (#3694); a sort by its choices' text.
        let orders_choices = matches!(tag, "shuffle" | "sort")
            && decl
                .groups
                .iter()
                .any(|g| g.types.iter().any(|k| k.plays(Role::Choice)));
        let looked_through = orders_choices
            || ComponentType::from_tag(tag).is_some_and(|k| {
                matches!(
                    k.structure_kind(),
                    Some(StructureKind::Transparent { choice: None })
                )
            });
        let allowed = |a| {
            let name = d.attr_name(a);
            name == "name" || (tag == "sort" && name.eq_ignore_ascii_case("sortByProp"))
        };
        if !looked_through || !d.attrs(n).all(allowed) {
            return None;
        }
        let mut out = Vec::new();
        for &m in d.children(n) {
            if self.is_not_content(m) {
                continue;
            }
            if d.kind(m) == NodeKind::Text && d.str(m).trim().is_empty() {
                continue;
            }
            if d.kind(m) != NodeKind::Element {
                return None;
            }
            if let Some(inner) = self.grouped_members(m, decl) {
                out.extend(inner);
                continue;
            }
            let tag = d.str(m);
            if !decl
                .groups
                .iter()
                .any(|g| g.types.iter().any(|k| k.def().tags.contains(&tag)))
            {
                return None;
            }
            out.push(m);
        }
        (!out.is_empty()).then_some(out)
    }

    /// A `<conditionalContent>` whose cases hold members of one group of
    /// `decl` and nothing else ([`SourceReader::case_member_nodes`]), as
    /// one member of that group: its cases' members, parsed where the
    /// choice is written (a case names nothing a member reads). None for
    /// any other element.
    fn case_members(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        n: NodeId,
        decl: &ChildrenDecl,
    ) -> Result<Option<(usize, Member)>> {
        let Some((g, cases)) = self.case_member_nodes(decl, n) else {
            return Ok(None);
        };
        let component_type = ComponentType::from_tag(self.dast.str(n)).expect("a choice's tag");
        let cases = cases
            .into_iter()
            .map(|members| {
                members
                    .into_iter()
                    .map(|m| self.parse_member(ar, t, scope, m, decl, Some(g)))
                    .collect::<Result<Vec<_>>>()
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Some((
            g,
            Member {
                component_type,
                record: Record::default(),
                node: n,
                cases,
            },
        )))
    }

    /// The `copy` on member `n` read, where what it gives is all replaced:
    /// it writes content of its own, which replaces the source's
    /// (COPIES-1.10), and names one member of its tag that writes no
    /// attribute but its name, so there is nothing else to inherit
    /// (`<controlVectors copy="$cv">(2,2)</controlVectors>`, #4967). Any
    /// other copy of a member is left unread, an error.
    fn read_content_copy(&self, n: NodeId) {
        let d = self.dast;
        let Some(a) = d.attr_peek(n, "copy") else {
            return;
        };
        let &[m] = d.attr_children(a) else {
            return;
        };
        let &[name] = d.macro_path(m) else {
            return;
        };
        if d.macro_has_index(m) {
            return;
        }
        let own = d
            .children(n)
            .iter()
            .any(|&c| d.kind(c) != crate::dast::NodeKind::Text || !d.str(c).trim().is_empty());
        if !own {
            return;
        }
        let (name, tag) = (d.strings.get(name), d.str(n));
        let named = |s: NodeId| {
            d.kind(s) == crate::dast::NodeKind::Element
                && d.str(s) == tag
                && d.attr_peek(s, "name").is_some_and(|a| {
                    matches!(d.attr_children(a), &[c]
                        if d.kind(c) == crate::dast::NodeKind::Text && d.str(c).trim() == name)
                })
        };
        let mut sources = (0..d.len()).map(NodeId::from_index).filter(|&s| named(s));
        let (Some(source), None) = (sources.next(), sources.next()) else {
            return;
        };
        if d.attrs(source)
            .all(|a| crate::dast::same_attr(d.attr_name(a), "name"))
        {
            d.attr(n, "copy");
        }
    }

    /// Element child `n` as a member of a group of `decl` (of group `g`
    /// when it sits in that group's wrapper): an error when no group (or
    /// not that one) takes its type.
    fn parse_member(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        n: NodeId,
        decl: &ChildrenDecl,
        g: Option<usize>,
    ) -> Result<Member> {
        let tag = self.dast.str(n);
        let component_type = decl
            .groups
            .iter()
            .enumerate()
            .filter(|&(i, _)| g.is_none_or(|g| g == i))
            .flat_map(|(_, g)| g.types.iter().copied())
            .find(|k| k.def().tags.contains(&tag))
            .ok_or_else(|| {
                let names: Vec<&str> = decl.groups.iter().map(|g| g.name).collect();
                Error::Unsupported(format!("<{tag}> among the {}", names.join(" or ")))
            })?;
        let record = self.parse_node_record(ar, t, scope, n, component_type)?;
        self.read_content_copy(n);
        // A member is no component, so no reference reaches it by name: the
        // name the normalizer gives an unnamed element for compatibility
        // (`_function1`) is accepted, an author's is not (ADR 0092).
        if let Some(a) = self.dast.attr_peek(n, "name")
            && let [text] = self.dast.attr_children(a)
            && self.dast.kind(*text) == NodeKind::Text
            && self.dast.str(*text).starts_with('_')
        {
            self.dast.attr(n, "name");
        }
        Ok(Member {
            component_type,
            record,
            node: n,
            cases: Vec::new(),
        })
    }

    /// An attribute's nodes read as a list's entries ([`ListPiece`]):
    /// split at the commas outside any bracket pair when there is one, else
    /// at the spaces (LISTS-1.6), a piece that is one reference alone a reference, one of text alone text, and one
    /// mixing them math text (`exclude="$a $b-$a 7"` is three). A function
    /// macro's arguments (`by_commas`) are split at commas alone:
    /// `$$f($n + 1)` has one.
    fn parse_attr_entries(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
        by_commas: bool,
    ) -> Result<Vec<ListPiece>> {
        let d = self.dast;
        let mut pieces = Vec::new();
        let mut frags: Vec<PieceFrag> = Vec::new();
        let mut selects: Vec<Vec<RefId>> = Vec::new();
        let mut piece = String::new();
        let mut depth = 0i32;
        let bracket = |c: char| match c {
            '(' | '[' | '{' => 1,
            ')' | ']' | '}' => -1,
            _ => 0,
        };
        let commas = by_commas || {
            let mut depth = 0i32;
            (nodes.iter())
                .filter(|&&n| d.kind(n) == NodeKind::Text)
                .flat_map(|&n| d.str(n).chars())
                .any(|c| {
                    depth += bracket(c);
                    c == ',' && depth <= 0
                })
        };
        fn end(
            frags: &mut Vec<PieceFrag>,
            piece: &mut String,
            pieces: &mut Vec<ListPiece>,
            commas: bool,
        ) {
            if commas {
                // The spaces around an entry are no part of it, and each
                // comma separates two, an empty one with nothing there.
                if frags.is_empty() {
                    pieces.push(ListPiece::Text(piece.trim().to_string()));
                    piece.clear();
                    return;
                }
                piece.truncate(piece.trim_end().len());
                if let Some(PieceFrag::Text(first)) = frags.first_mut() {
                    *first = first.trim_start().to_string();
                    if first.is_empty() {
                        frags.remove(0);
                    }
                }
            }
            if !piece.is_empty() {
                frags.push(PieceFrag::Text(std::mem::take(piece)));
            }
            match std::mem::take(frags).as_slice() {
                [] => {}
                [PieceFrag::Ref(p)] => pieces.push(ListPiece::Reference(*p)),
                [PieceFrag::Text(text)] => pieces.push(ListPiece::Text(text.clone())),
                more => pieces.push(ListPiece::Math(more.to_vec())),
            }
        }
        for &n in nodes {
            match d.kind(n) {
                NodeKind::Text => {
                    for c in d.str(n).chars() {
                        depth += bracket(c);
                        let separates = match commas {
                            true => c == ',',
                            false => c.is_whitespace(),
                        };
                        if separates && depth <= 0 {
                            end(&mut frags, &mut piece, &mut pieces, commas);
                        } else {
                            piece.push(c);
                        }
                    }
                }
                NodeKind::Macro => {
                    if !piece.is_empty() {
                        frags.push(PieceFrag::Text(std::mem::take(&mut piece)));
                    }
                    // A select of several is its picks (LISTS-1.7, #4534).
                    let refs = self.list_item_refs(ar, t, scope, n)?;
                    if depth <= 0 {
                        frags.push(PieceFrag::Ref(refs[0]));
                        selects.extend((refs.len() > 1).then_some(refs));
                        continue;
                    }
                    for (k, p) in refs.into_iter().enumerate() {
                        if k > 0 {
                            frags.push(PieceFrag::Text(", ".into()));
                        }
                        frags.push(PieceFrag::Ref(p));
                    }
                }
                // An element written in the value (`$$f(<math>3</math>)`,
                // whose arguments are its `<evaluate>`'s `input`) is
                // refused, as one inside math is, rather than dropped.
                // One outlining made (a function reference's argument)
                // is read as a reference to it (ADR 0113).
                NodeKind::Element if let Some(x) = self.value_elem(t, n) => {
                    if !piece.is_empty() {
                        frags.push(PieceFrag::Text(std::mem::take(&mut piece)));
                    }
                    frags.push(PieceFrag::Ref(self.plan_value_elem(ar, x, n)));
                }
                NodeKind::Element => {
                    return Err(Error::Unsupported(format!(
                        "a <{}> inside an attribute's value: name it and write its value as a reference",
                        d.str(n)
                    )));
                }
                _ => {}
            }
        }
        end(&mut frags, &mut piece, &mut pieces, commas);
        Ok(self.with_picks(ar, pieces, &selects))
    }

    /// Content nodes read as a list's entries ([`ListPiece`]), as
    /// [`SourceReader::split_list_pieces`] splits them; each element child,
    /// outlined as a component of the list, a piece read through a plan
    /// naming it. A `<math>` child is one value (LISTS-1.7): one written
    /// with a comma outside brackets is `doenet-e0098`.
    fn parse_list_children(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        owner: &str,
        nodes: &[NodeId],
    ) -> Result<Vec<ListPiece>> {
        self.split_list_pieces(ar, t, scope, owner, nodes, &mut |ar, n| {
            // A math is one value (LISTS-1.7): one written with a comma
            // outside brackets is its own error (`doenet-e0098`, at it),
            // and a blank entry; the list shows the rest (#4280).
            // A group of one piece of text stands for it (LISTS-2.4,
            // #4443): `<group>[3,4]</group>` is the piece `[3,4]`.
            if let Some(text) = self.group_of_one_piece(n) {
                return Ok(ListPiece::Text(text));
            }
            Ok(ListPiece::Element(self.plan_child_elem(ar, t, n)?))
        })
    }

    /// The text of `<group>` element `n` written with no attribute and
    /// with text alone that is one piece of a list; none for anything
    /// else.
    fn group_of_one_piece(&self, n: NodeId) -> Option<String> {
        let d = self.dast;
        if d.str(n) != "group" || d.attrs(n).next().is_some() {
            return None;
        }
        let mut text = String::new();
        for &c in d.children(n) {
            match d.kind(c) {
                NodeKind::Text => text.push_str(d.str(c)),
                _ => return None,
            }
        }
        let pieces = crate::components::values::list::split_pieces(&text);
        match &pieces[..] {
            [one] if !one.trim().is_empty() => Some(one.trim().to_string()),
            _ => None,
        }
    }

    /// A plan naming element child `n` of a list, which outlining made a
    /// component of the list in template `t` (ADR 0041): read as a
    /// reference to it is.
    fn plan_child_elem(&self, ar: &mut Arenas, t: TemplateId, n: NodeId) -> Result<RefId> {
        let d = self.dast;
        let x = self
            .outlined(t)
            .elems
            .iter()
            .position(|el| el.node == n)
            .map(ElemId::from_index)
            .ok_or_else(|| Error::Internal(format!("<{}> was never outlined", d.str(n))))?;
        Ok(ar.push_ref(RefPlan {
            then: None,
            hops: 0,
            steps: vec![Step::Elem(x)],
            prop: None,
            entries: Vec::new(),
            display: RefDisplay::Spelled(format!("<{}>", d.str(n)).into()),
            node: NodeId::NONE,
        }))
    }

    /// `content`, among `kids` in their order, with the blank text among
    /// `kids` that sits between two of them.
    fn with_inner_blanks(&self, kids: &[NodeId], content: &[NodeId]) -> Vec<NodeId> {
        let d = self.dast;
        let at = |n: &NodeId| kids.iter().position(|k| k == n);
        let (Some(first), Some(last)) = (content.first().and_then(at), content.last().and_then(at))
        else {
            return content.to_vec();
        };
        kids[first..=last]
            .iter()
            .copied()
            .filter(|&k| {
                content.contains(&k) || (d.kind(k) == NodeKind::Text && d.str(k).trim().is_empty())
            })
            .collect()
    }

    /// Content nodes read as a value ([`ChildValue`]): a reference among
    /// them is planned here, where it was written.
    pub(in crate::compile) fn parse_value_children(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        nodes: Vec<NodeId>,
    ) -> Result<ValueChildren> {
        let d = self.dast;
        let (mut macros, mut macro_node) = (0, NodeId::NONE);
        let mut texts = Vec::new();
        let mut element = None;
        for &n in &nodes {
            match d.kind(n) {
                NodeKind::Macro => {
                    macros += 1;
                    macro_node = n;
                }
                // An element in a value position: a reference to the one
                // built for it (ADR 0113).
                NodeKind::Element if self.value_elem(t, n).is_some() => {
                    macros += 1;
                    macro_node = n;
                }
                NodeKind::Text => texts.push(n),
                // A `<setup>` adds nothing to the value it is written in
                // (PLACEMENT-1.4, #3278).
                NodeKind::Element if d.str(n) == "setup" => {}
                NodeKind::Element if element.is_none() && !self.is_presentation_child(n) => {
                    element = Some(d.str(n).to_string())
                }
                _ => {}
            }
        }
        let value = match (macros, texts.len()) {
            // An element is content no literal or reference holds: read as
            // math, which refuses it, not as the value with it dropped
            // (PLACEMENT-1.1).
            _ if element.is_some() => ChildValue::Math,
            // Blank text beside one reference (kept between pieces of
            // content) is no text of its own.
            (1, _) if texts.iter().all(|&n| d.str(n).trim().is_empty()) => {
                let p = self.plan_value_ref(ar, t, scope, macro_node, "a value")?;
                // A module of one component is it, as a group is (#5318).
                let p = match self.ref_target(ar, t, p) {
                    Ok((Some(ty), _)) if ty.plays(Role::Module) => {
                        self.stand_in_plan(ar, t, p).unwrap_or(p)
                    }
                    _ => p,
                };
                match self.shown_by_choice(ar, t, p) {
                    // Of words alone with no else: those, the empty text
                    // while no case is shown (CHOICES-1.3).
                    Some(_) if self.words_at_times(ar, t, p) => ChildValue::Math,
                    Some(q) => ChildValue::Reference(q),
                    // A conditional no stand-in reads, a case holding a
                    // `$ref`: its content as written, which shows nothing
                    // while no case is shown, not what a case holds back
                    // (CHOICES-1.8, #5217).
                    None if self.names_reactive_choice(ar, t, p) => ChildValue::Math,
                    None => ChildValue::Reference(p),
                }
            }
            (0, 1..) => ChildValue::Text {
                text: texts.iter().map(|&n| d.str(n)).collect(),
                id: (texts.len() == 1).then(|| d.str_id(texts[0])),
            },
            _ => ChildValue::Math,
        };
        Ok(ValueChildren {
            nodes: nodes.into(),
            value,
            element,
            references: macros,
        })
    }

    /// `source`, a reference given to attribute `decl`, where its type fits
    /// what the attribute wants; else the missing value, with a type-mix
    /// warning where it is written (VALUES-1.4, ADR 0076 §4): `hide="$n"` of a
    /// number.
    fn fitted(&self, ar: &mut Arenas, t: TemplateId, decl: &AttrDecl, source: Source) -> Source {
        let Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole))) = source else {
            return source;
        };
        let Typed::Is(have) = self.ref_type(ar, t, p) else {
            return source;
        };
        if decl.kind.wants_alone().fit(have) != Some(crate::components::Fit::Mismatch) {
            return source;
        }
        let node = ar.refs[p.index()].node;
        let shown = self.dast.macro_display(node);
        let test = if have.allows(ValueKind::Text) {
            format!("${shown} = true")
        } else {
            format!("${shown} != 0")
        };
        let message = format!(
            "`${shown}` is {}, not true or false, and '{}' wants true or false. To test it, write a comparison such as `{test}`",
            have.described(),
            decl.name
        );
        ar.type_mix(node, &message)
    }

    /// Attribute `a` of `node` holds `text`, a value it does not take: an
    /// error at the attribute, boxing nothing, and the element is made as
    /// if the attribute were not written (DIAGNOSTICS-2.8, #3072).
    fn invalid_value(&self, ar: &mut Arenas, node: NodeId, a: AttrId, error: InvalidKind) {
        let attr = self.dast.attr_name(a).to_string();
        let text = self.attr_text(a).unwrap_or_default().trim().to_string();
        let error = match error {
            InvalidKind::Number => Error::BadNumber { attr, text },
            InvalidKind::Size => Error::BadSize { attr, text },
            InvalidKind::Keyword(choices) => Error::BadKeyword {
                attr,
                text,
                allowed: choices_allowed(choices),
            },
        };
        ar.error_at(node, &error);
    }

    /// Whether attribute `a` of `node`, written as text, is a boolean:
    /// blank (a bare attribute), `true` or `false` in any case. Other
    /// text is an error at it, and the tag is made as if it were not
    /// written (DIAGNOSTICS-2.8, #3072). Text with a reference in it is
    /// not read here.
    fn literal_boolean(&self, ar: &mut Arenas, node: NodeId, a: AttrId) -> bool {
        let Some(text) = self.attr_text(a) else {
            return true;
        };
        let text = text.trim();
        let boolean = text.is_empty()
            || text.eq_ignore_ascii_case("true")
            || text.eq_ignore_ascii_case("false");
        if !boolean {
            self.invalid_value(ar, node, a, InvalidKind::Keyword(&["true", "false"]));
        }
        boolean
    }

    /// Whether attribute `name` of `node` is written as a condition: a
    /// reference among text that reads as logic or a comparison (`not
    /// $b`, `$n > 2`). Marks it read, for the planner reads it.
    fn condition_attr(&self, node: NodeId, name: &str) -> bool {
        let d = self.dast;
        let Some(a) = d.attr_peek(node, name) else {
            return false;
        };
        let nodes = d.attr_children(a);
        let condition = nodes.iter().any(|&n| d.kind(n) == NodeKind::Macro)
            && nodes.iter().any(|&n| {
                d.kind(n) == NodeKind::Text
                    && crate::compile::stages::plan::reads_as_condition(d.str(n))
            });
        if condition {
            d.attr(node, name);
        }
        condition
    }

    /// `value` of an attribute that is `unwritten` when it isn't written
    /// ([`ComponentType::unwritten`]): that while the conditional it names
    /// shows nothing (VALUES-1.7, #5822). What a case holds, by its name
    /// (`$cc.P`), is a blank then (VALUES-1.2).
    fn or_unwritten(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        unwritten: Option<&[f64]>,
        value: AttrValue,
    ) -> AttrValue {
        let (AttrValue::Scalar(Source::Flow(Flow::Alias(Arg::Ref(named, _))))
        | AttrValue::Point(PointAttr::Point(GivenPoint::Ref(named)))) = value
        else {
            return value;
        };
        let in_a_case = |s: &Step| matches!(s, Step::Iface(_, path) if !path.is_empty());
        if ar.refs[named.index()].steps.iter().any(in_a_case) {
            return value;
        }
        match (value, unwritten) {
            (AttrValue::Scalar(source), Some(&[v])) => {
                AttrValue::Scalar(self.or_default(ar, t, source, Arg::Const(v)))
            }
            (AttrValue::Point(PointAttr::Point(GivenPoint::Ref(p))), Some(&[x, y]))
                if self.shows_nothing_at_times(ar, t, p) =>
            {
                let coord = |j, v| {
                    Source::op(
                        OpSpec::NanTo,
                        vec![Arg::Ref(p, Sel::Coord(j)), Arg::Const(v)],
                    )
                };
                AttrValue::Point(PointAttr::Point(GivenPoint::Tuple([
                    coord(0, x),
                    coord(1, y),
                ])))
            }
            (value, _) => value,
        }
    }

    /// Attribute `decl` of `node`, planned from `scope`.
    fn parse_attr(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        node: NodeId,
        decl: &AttrDecl,
    ) -> Result<AttrValue> {
        let d = self.dast;
        let Some(a) = d.attr(node, decl.name) else {
            return Ok(AttrValue::Absent);
        };
        if let Some(error) = self.attr_commas(node, a) {
            ar.error_at(node, &error);
            return Ok(AttrValue::Absent);
        }
        // A kind read as written takes no reference but one to what never
        // changes, which the load wrote as what it holds
        // (`Dast::settle_fixed_settings`): reading another as absent or as
        // its text gave the default, or a wrong value, with no diagnostic.
        // It is an error at the attribute, and the element is made as if it
        // were not written (ATTRIBUTES-1.2, TYPES-2.5, DIAGNOSTICS-2.8), as
        // for a literal that is no number.
        let literal_only = matches!(
            decl.kind,
            AttrKind::Bool { .. }
                | AttrKind::On
                | AttrKind::Number { .. }
                | AttrKind::Text
                | AttrKind::Choice(_)
        );
        // So are the flags that decide the wiring ([`READ_AT_LOAD`]); what
        // another does with a reference is its planner's.
        let literal_only = literal_only
            || match decl.kind {
                AttrKind::LiteralFlag => is_read_at_load(d.str(node), decl.name, true),
                AttrKind::Flag { .. } => is_read_at_load(d.str(node), decl.name, false),
                _ => false,
            };
        if literal_only && self.attr_text(a).is_none() {
            // Done to its value after its operator, as the document runs.
            if ComponentType::from_tag(d.str(node)).is_some_and(|ty| {
                crate::components::operators::over_math::simplifies_after(ty, decl)
            }) && let Some(m) = self.single_macro(a)
            {
                return Ok(AttrValue::Ref(self.plan_ref(ar, t, scope, m)?));
            }
            let attr = d.attr_name(a).to_string();
            ar.error_at(node, &Error::AttributeWrittenAsReference { attr });
            return Ok(AttrValue::Absent);
        }
        // An expression is the `<boolean>` the load wrote of it
        // (`Dast::write_conditions`, ATTRIBUTES-1.3).
        if matches!(
            decl.kind,
            AttrKind::Flag { .. } | AttrKind::FlagOrWords(_) | AttrKind::OnOrRef
        ) && let &[made] = d.attr_children(a)
            && let Some(x) = self.value_elem(t, made)
        {
            return Ok(AttrValue::Scalar(Source::reference(
                self.plan_value_elem(ar, x, made),
            )));
        }
        // A flag is else a literal or exactly one reference; an expression
        // was read as a bare attribute, so always true.
        if matches!(
            decl.kind,
            AttrKind::Flag { .. } | AttrKind::FlagOrWords(_) | AttrKind::OnOrRef
        ) && self.attr_text(a).is_none()
            && self.single_macro(a).is_none()
        {
            return Err(Error::Banned(format!(
                "'{}' must be true, false or one reference, not an expression",
                decl.name
            )));
        }
        // The author's math that doesn't parse is a warning, and the value
        // the blank (VALUES-1.2, DIAGNOSTICS-2.2).
        let blank_on_bad_math = |ar: &mut Arenas, r: Result<Source>| match r {
            Err(error @ Error::BadMath { .. }) => {
                ar.warn_with(node, error.code(), &error.to_string(), error.args());
                Ok(Source::constant(crate::program::MISSING))
            }
            other => other,
        };
        Ok(match decl.kind {
            AttrKind::Scalar => {
                // What an `<indexOf>` looks for among texts, and what a
                // sequence of letters or maths runs from, by and to, are no
                // numbers: their planners read the text. A coordinate is
                // the math it writes, below.
                // A copy of a repeat that writes no `type` has its source's.
                let typed = match d.attr_peek(node, "type") {
                    None if d.copy_kind(node).is_some()
                        && matches!(decl.name, "from" | "to" | "step") =>
                    {
                        (self.outlined(t).elems.iter())
                            .find(|x| x.node == node && x.source() != NodeId::NONE)
                            .and_then(|x| d.attr_peek(x.attr_node(d, "type"), "type"))
                    }
                    written => written,
                };
                let as_held = matches!(decl.name, "target" | "x" | "y" | "z")
                    || matches!(decl.name, "from" | "to" | "step")
                        && typed
                            .and_then(|a| self.attr_text(a))
                            .is_some_and(|ty| !ty.trim().eq_ignore_ascii_case("number"));
                let scientific = || {
                    use crate::components::{ComponentType as C, types::PropType};
                    // Few are written so: looked at first.
                    crate::compile::read::scientific_literal(&self.attr_text(a)?).filter(|_| {
                        C::from_tag(d.str(node))
                            .and_then(|ty| ty.prop_type(decl.name))
                            .is_some_and(|ty| matches!(ty, PropType::Is(C::Number | C::Integer)))
                    })
                };
                // A sampler's `type` is its distribution, not what its
                // `from` holds.
                let of_letters_or_maths = || {
                    as_held
                        && typed.and_then(|a| self.attr_text(a)).is_some_and(|ty| {
                            let ty = ty.trim();
                            ty.eq_ignore_ascii_case("letters") || ty.eq_ignore_ascii_case("math")
                        })
                };
                let r = if let Some(v) = scientific()
                    && !of_letters_or_maths()
                {
                    Ok(Source::given(v))
                } else if as_held {
                    self.plan_scalar_as_held(ar, t, scope, d.attr_children(a))
                } else {
                    self.plan_scalar(ar, t, scope, d.attr_children(a))
                };
                let mut v = match r {
                    // What an `<indexOf>` or a `<searchSorted>` looks for,
                    // written so it doesn't parse: an error at it, and the
                    // blank (TYPES-2.6, DIAGNOSTICS-2.2).
                    // One written as the blank, `＿`, is the blank, with none.
                    Err(error @ Error::BadMath { .. }) if decl.name == "target" => {
                        let blank = matches!(&error, Error::BadMath { text, .. }
                            if text.chars().all(|c| c == '＿' || c.is_whitespace()));
                        if !blank {
                            ar.error_at_attribute(node, d.attr_name(a), &error);
                        }
                        Source::constant(crate::program::MISSING)
                    }
                    r => blank_on_bad_math(ar, r)?,
                };
                // A coordinate keeps the exact number it is written as
                // (`x="1/2"`, ADR 0141).
                // One written as a symbol (`x="2a"`) is its math.
                // So is a radius (`radius="a"`), whose number is written as
                // any other.
                // One a conditional may leave without is a number, for its
                // default to stand in (`or_unwritten`).
                let shows_nothing = decl.name == "radius"
                    && matches!(v, Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole)))
                        if self.shows_nothing_at_times(ar, t, p));
                if matches!(decl.name, "x" | "y" | "z" | "radius") && !shows_nothing {
                    let toks = || Result::Ok(self.math_text(d.attr_children(a))?.toks);
                    // A value named, `$m`, as in the content (`($m, 2)`): an
                    // entry's math comes evaluated (`plan_scalar`).
                    let named = match &v {
                        Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole))) => Some(*p),
                        Source::Flow(Flow::Op(spec, args)) => match (&**spec, &**args) {
                            (OpSpec::Sym(SymKind::Evaluate), [Arg::Ref(p, Sel::Whole)]) => Some(*p),
                            _ => None,
                        },
                        _ => None,
                    };
                    match v {
                        // A label, a type mix (#4976).
                        _ if let Some(p) = named
                            && self.names_what_shows_its_text(ar, t, p).is_some() =>
                        {
                            v = self.no_boolean(ar, t, v);
                        }
                        _ if let Some(p) = named
                            && self.coord_may_be_math(ar, t, p)
                            && !self.names_a_list_value(ar, t, p) =>
                        {
                            let id = ar.arena.push(Expr::Cell(p));
                            v = self.plan_coord(ar, t, id, &[]);
                        }
                        Source::Flow(Flow::Math(id)) if ar.arena.no_cells(id) => {
                            v = self.plan_coord(ar, t, id, &toks()?);
                        }
                        // Its text, references and all, is kept already.
                        Source::Flow(Flow::Math(id)) => {
                            v = self.plan_coord(ar, t, id, &[]);
                        }
                        // One that is no real number, `sqrt(-1)`, is its
                        // math (#3373).
                        ref given
                            if given
                                .literal()
                                .is_some_and(|v| v.is_nan() && !crate::program::is_missing(v)) =>
                        {
                            let toks = toks()?;
                            if let Ok(id) = crate::compile::ir::lower::parse(&toks, &mut ar.arena) {
                                v = self.plan_coord(ar, t, id, &toks);
                            }
                        }
                        ref given if given.literal().is_some() && decl.name != "radius" => {
                            v = self.exact_literal(ar, v, &toks()?);
                        }
                        _ => {}
                    }
                }
                // One an evaluation gives (`y="$$f(2)"`) is computed, not
                // given: a drag doesn't write it (CORE-REQUESTS row 50).
                if let Some(x) = v.literal()
                    && d.attr_children(a).iter().any(|&n| {
                        d.kind(n) == crate::dast::NodeKind::Element && d.str(n) == "evaluate"
                    })
                {
                    v = Source::constant(x);
                }
                // One reference naming a list (`x="$l"`): a list is not one
                // value, so it is the blank, with a warning at the
                // reference, as in math text (LISTS-1.7, CORE-REQUESTS row
                // 12).
                if let Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole))) = v
                    && let Some(m) = self.single_macro(a)
                    && self.names_a_list_value(ar, t, p)
                {
                    let display = d.macro_display(m);
                    v = ar.type_mix(m, &crate::compile::read::list_in_math(&display));
                }
                // True or false is no number (VALUES-1.4, #4541).
                if !as_held || matches!(decl.name, "x" | "y" | "z") {
                    v = self.no_boolean(ar, t, v);
                }
                if self.several_in_one(ar, t, a, &v) {
                    v = Source::constant(crate::program::MISSING);
                }
                AttrValue::Scalar(v)
            }
            // A checkbox's first value written bare is true, as a flag is
            // (`<booleanInput prefill/>`); `prefill=""` is not bare. Only
            // a checkbox's `prefill` is one value.
            AttrKind::Value if decl.name == "prefill" && d.attr_children(a).is_empty() => {
                AttrValue::Scalar(Source::given(1.0))
            }
            AttrKind::Value => {
                let r = self.plan_value(ar, t, scope, decl.name, d.attr_children(a), None);
                match r {
                    // Literal text that is no number: an error at the
                    // attribute, and the element is made as if it were not
                    // written (DIAGNOSTICS-2.8, #3075).
                    // A `credit` (a choice's) that is no number gives
                    // none, a warning at it, as an award's (#3734, #3760).
                    Err(Error::BadValue { text, .. })
                        if !text.is_empty()
                            && !self.reads_values(d.attr_children(a))
                            && decl.name == "credit" =>
                    {
                        let tag = d.str(node).to_string();
                        let warning =
                            crate::diagnostics::credit_not_a_number_written(node, tag, text);
                        // The record is read again where its element is
                        // planned: one warning.
                        if !ar
                            .warnings
                            .iter()
                            .any(|w| w.code == warning.code && w.node == warning.node)
                        {
                            ar.warnings.push(warning);
                        }
                        AttrValue::Absent
                    }
                    Err(Error::BadValue { text, .. })
                        if !text.is_empty() && !self.reads_values(d.attr_children(a)) =>
                    {
                        let attr = d.attr_name(a).to_string();
                        ar.error_at(node, &Error::BadNumber { attr, text });
                        AttrValue::Absent
                    }
                    // An action's target is refused by its planner, which
                    // says what to write (ACTIONS-1.6).
                    Ok(v)
                        if !(decl.name == "target" && d.str(node) == "updateValue")
                            && self.several_in_one(ar, t, a, &v) =>
                    {
                        AttrValue::Absent
                    }
                    // A choice's `credit` written as a condition the math
                    // reader can't read (`$d <= 0.25`): its answer plans it
                    // as a condition, so nothing is said here (#5223).
                    Err(Error::BadMath { .. })
                        if decl.name == "credit"
                            && d.attr_children(a).iter().any(|&n| {
                                d.kind(n) == NodeKind::Text
                                    && crate::compile::stages::plan::reads_as_condition(d.str(n))
                            }) =>
                    {
                        AttrValue::Absent
                    }
                    // An action's target is what it writes, no number.
                    r if decl.name == "target" => AttrValue::Scalar(blank_on_bad_math(ar, r)?),
                    r => {
                        let v = blank_on_bad_math(ar, r)?;
                        if decl.name == "credit" {
                            self.warn_credit_of_blank(ar, t, node, &v);
                            crate::compile::diagnostics::credit_out_of_range(ar, d, node);
                        }
                        let v = self.number_of_text_ref(ar, t, v);
                        if decl.name == "credit" {
                            self.note_credit(ar, node, &v);
                        }
                        AttrValue::Scalar(v)
                    }
                }
            }
            // An array or a set (`center="[3, 4]"`) isn't coordinates: an
            // error at the attribute, naming it and the tuple to write, and
            // the point blank (DIAGNOSTICS-2.3, #3327, #4868).
            AttrKind::Point
                if let Some(text) = d
                    .attr_children(a)
                    .iter()
                    .map(|&n| (d.kind(n) == NodeKind::Text).then(|| d.str(n)))
                    .collect::<Option<String>>()
                    && matches!(
                        crate::components::geometry::point::not_coordinates(&text),
                        Some(("array" | "set", _))
                    ) =>
            {
                let error =
                    crate::compile::read::not_coordinates_error(text.trim(), d.attr_name(a));
                ar.error_at(node, &error);
                let blank = || Source::constant(crate::program::MISSING);
                AttrValue::Point(PointAttr::Point(GivenPoint::Tuple([blank(), blank()])))
            }
            AttrKind::Point => AttrValue::Point(match self.plan_point_attr(ar, t, scope, a) {
                Ok(p) => {
                    // One a reader can change has its own info, whatever it
                    // is written as (`cells-position-from-input`); a point's
                    // planner says it of `coords`.
                    if decl.name != "coords"
                        && let GivenPoint::Ref(p) = p
                    {
                        self.say_array_named(ar, t, node, a, p, false);
                    }
                    PointAttr::Point(p)
                }
                // Not a point (`center="A"`): the planner's to warn about
                // or refuse.
                Err(e @ Error::BadMath { .. }) if self.single_macro(a).is_none() => {
                    match self.plan_other_dims(ar, t, scope, d.attr_children(a))? {
                        Some(coords) => PointAttr::OtherDims(coords, e),
                        None => PointAttr::NotAPoint(e),
                    }
                }
                Err(e) => return Err(e),
            }),
            AttrKind::Points {
                planar,
                spatial,
                live,
                first,
                ..
            } => {
                use crate::compile::read::PointDims;
                let dims = match (planar, spatial) {
                    (_, true) => PointDims::Spatial,
                    (true, false) => PointDims::Planar,
                    (false, false) => PointDims::Any,
                };
                AttrValue::Points(self.plan_point_list(ar, t, scope, node, a, dims, live, first)?)
            }
            AttrKind::Scalars => {
                match self.plan_scalar_list(ar, t, scope, node, a, decl.name == "xs") {
                    // An exclude holding what is no number is an error at
                    // it, read as not written (DIAGNOSTICS-2.8); with a
                    // `step` that is none, the error is the step's.
                    Err(Error::BadValue { .. })
                        if decl.name == "exclude" && self.attr_text(a).is_some() =>
                    {
                        let step = d.attr_peek(node, "step").and_then(|a| self.attr_text(a));
                        if step.is_none_or(|s| {
                            crate::compile::stages::plan::constant_math(s.trim()).is_some()
                        }) {
                            self.invalid_value(ar, node, a, InvalidKind::Number);
                        }
                        AttrValue::Absent
                    }
                    // So is a region's `boundaryValues` (#5234).
                    Err(Error::BadValue { .. })
                        if decl.name == "boundaryValues" && self.attr_text(a).is_some() =>
                    {
                        self.invalid_value(ar, node, a, InvalidKind::Number);
                        AttrValue::Absent
                    }
                    // So is any other list written with what is no number
                    // (an isBetween's `limits="-1 y"`, #4841).
                    Err(error @ Error::BadValue { .. }) => {
                        ar.error_at(node, &error);
                        AttrValue::Absent
                    }
                    list => {
                        let list = list?;
                        // A slope written that is no number is as if it
                        // weren't given (function.points-not-numbers).
                        if decl.name == "throughSlopes" && list.iter().any(is_no_number) {
                            self.invalid_value(ar, node, a, InvalidKind::Number);
                        }
                        AttrValue::Scalars(list)
                    }
                }
            }
            AttrKind::Entries => {
                let commas = d.kind(node) == NodeKind::Element && d.is_from_function_macro(node);
                AttrValue::Entries(self.parse_attr_entries(
                    ar,
                    t,
                    scope,
                    d.attr_children(a),
                    commas,
                )?)
            }
            AttrKind::Flag { default } => AttrValue::Scalar(match self.single_macro(a) {
                // A reference is bound, where it fits (ADR 0076 §4).
                Some(_) => {
                    let source = self.plan_scalar_as_held(ar, t, scope, d.attr_children(a))?;
                    let source = self.fitted(ar, t, decl, source);
                    match default {
                        true => self.or_default(ar, t, source, Arg::Const(1.0)),
                        false => source,
                    }
                }
                // A literal: a bare attribute is true; text that is no
                // boolean is an error at it, read as not written
                // (DIAGNOSTICS-2.8, #3072).
                None if !self.literal_boolean(ar, node, a) => return Ok(AttrValue::Absent),
                None => Source::given(if self.attr_flag(node, decl.name) {
                    1.0
                } else {
                    0.0
                }),
            }),
            // A word, or one reference to a text, read as words; else a
            // flag, as a `Flag` is one.
            AttrKind::FlagOrWords(words) => match self.single_macro(a) {
                Some(_) => {
                    let source = self.plan_scalar_as_held(ar, t, scope, d.attr_children(a))?;
                    match source {
                        Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole)))
                            if self.ref_value_kind(ar, t, p) == Some(ValueKind::Text)
                                || matches!(self.ref_type(ar, t, p), Typed::Is(have)
                                    if have.allows(ValueKind::Text)
                                        && !have.allows(ValueKind::Boolean)) =>
                        {
                            AttrValue::Ref(p)
                        }
                        source => AttrValue::Scalar(self.fitted(ar, t, decl, source)),
                    }
                }
                None => {
                    let text = self.attr_text(a).unwrap_or_default();
                    let text = text.trim();
                    let word = (words.iter().skip(2)).find(|w| w.eq_ignore_ascii_case(text));
                    match word {
                        Some(&w) => AttrValue::Choice(w),
                        None if text.is_empty()
                            || text.eq_ignore_ascii_case("true")
                            || text.eq_ignore_ascii_case("false") =>
                        {
                            // Written empty: a warning at it, as a flag's.
                            if !self.literal_boolean(ar, node, a) {
                                return Ok(AttrValue::Absent);
                            }
                            AttrValue::Scalar(Source::given(if self.attr_flag(node, decl.name) {
                                1.0
                            } else {
                                0.0
                            }))
                        }
                        None => {
                            self.invalid_value(ar, node, a, InvalidKind::Keyword(words));
                            AttrValue::Absent
                        }
                    }
                }
            },
            AttrKind::Bool { .. } if !self.literal_boolean(ar, node, a) => AttrValue::Absent,
            AttrKind::Bool { .. } => AttrValue::Bool(self.attr_flag(node, decl.name)),
            AttrKind::OnOrRef if self.single_macro(a).is_some() => {
                let source = self.plan_scalar_as_held(ar, t, scope, d.attr_children(a))?;
                AttrValue::Scalar(self.fitted(ar, t, decl, source))
            }
            AttrKind::On | AttrKind::OnOrRef => AttrValue::Bool(self.attr_on(node, decl.name)),
            AttrKind::Written => AttrValue::Bool(true),
            AttrKind::Number { default } => {
                let text = self.attr_text(a).unwrap_or_default();
                AttrValue::Number(crate::compile::read::written_number(&text).unwrap_or_else(
                    || {
                        self.invalid_value(ar, node, a, InvalidKind::Number);
                        default
                    },
                ))
            }
            // A width with text beside its reference (`width="$w%"`): the
            // planner reads what is written (`media::layout_following`).
            AttrKind::LengthOrRef
                if self.attr_text(a).is_none() && self.single_macro(a).is_none() =>
            {
                AttrValue::Absent
            }
            // One reference, for the planner to read as the document runs;
            // an expression is refused (ATTRIBUTES-1.2).
            AttrKind::ChoiceOrRef(_) | AttrKind::LengthOrRef | AttrKind::TextOrRef
                if self.attr_text(a).is_none() =>
            {
                let m = self.single_macro(a).ok_or_else(|| {
                    Error::Unsupported(format!(
                        "'{}' written as an expression: write it in a named <text> or <math> and reference it",
                        decl.name
                    ))
                })?;
                AttrValue::Ref(self.plan_ref(ar, t, scope, m)?)
            }
            AttrKind::Choice(choices) | AttrKind::ChoiceOrRef(choices) => {
                let text = self.attr_text(a).unwrap_or_default();
                let written = text.trim().to_ascii_lowercase();
                match choices.iter().find(|&&c| c == written) {
                    Some(c) => AttrValue::Choice(c),
                    None => {
                        self.invalid_value(ar, node, a, InvalidKind::Keyword(choices));
                        AttrValue::Absent
                    }
                }
            }
            AttrKind::LengthOrRef => {
                let text = self.attr_text(a).unwrap_or_default();
                match crate::components::Length::parse(&text) {
                    Some(l) => AttrValue::Length(l),
                    None => {
                        self.invalid_value(ar, node, a, InvalidKind::Size);
                        AttrValue::Absent
                    }
                }
            }
            AttrKind::Limit if self.limit_follows(ar, t, scope, a) => {
                let r = self.plan_scalar(ar, t, scope, d.attr_children(a));
                AttrValue::Scalar(blank_on_bad_math(ar, r)?)
            }
            AttrKind::Literal { .. } | AttrKind::Limit => {
                match self.literal_count(ar, t, scope, a, decl.name) {
                    // `NaN` written is no count (DIAGNOSTICS-2.8).
                    Ok(v) if v.is_nan() => {
                        self.invalid_value(ar, node, a, InvalidKind::Number);
                        AttrValue::Absent
                    }
                    v => AttrValue::Literal(v),
                }
            }
            AttrKind::LiteralFlag => AttrValue::LiteralFlag(
                self.attr_text(a)
                    .is_some()
                    .then(|| self.attr_flag(node, decl.name)),
            ),
            AttrKind::Content => {
                let nodes = d.attr_children(a).to_vec();
                let v = self.parse_value_children(ar, t, scope, nodes)?;
                // A group of several is no one value: a type mismatch, and
                // the attribute as if not written (VALUES-1.4, #3015).
                match v.value {
                    ChildValue::Reference(p)
                        if self.several_in_one(ar, t, a, &Source::reference(p)) =>
                    {
                        AttrValue::Absent
                    }
                    _ => AttrValue::Content(v),
                }
            }
            AttrKind::Text | AttrKind::TextOrRef => match self.attr_text(a) {
                Some(text) => AttrValue::Text(text),
                None => AttrValue::Absent,
            },
            AttrKind::Math => AttrValue::Math(d.attr_children(a).into()),
            // A value bound to an expression (`bindValueTo="$a+$b"`) would
            // be a math the input writes through; each input's planner
            // binds a reference.
            // A math input's binding written as an expression is the math
            // its planner reads from the attribute, which typing writes
            // through (INTERACTION-1.3, CORE-REQUESTS row 168).
            AttrKind::Ref
                if decl.name == "bindValueTo"
                    && matches!(d.str(node), "mathInput" | "slider")
                    && self.attr_text(a).is_none()
                    && self.single_macro(a).is_none() =>
            {
                AttrValue::Absent
            }
            AttrKind::Ref if self.attr_text(a).is_none() && self.single_macro(a).is_none() => {
                return Err(Error::Unsupported(format!(
                    "'{}' written as an expression: write the expression in a named <math> and reference it",
                    decl.name
                )));
            }
            AttrKind::Ref => {
                let m = self.single_macro(a).ok_or_else(|| {
                    let text = self.attr_text(a).unwrap_or_default();
                    let attr = decl.name.into();
                    if text.trim().is_empty() {
                        Error::BadValue { attr, text }
                    } else {
                        Error::BadReference { attr, text }
                    }
                })?;
                ar.evaluated = decl.name == "function" && d.str(node) == "evaluate";
                let p = self.plan_ref(ar, t, scope, m);
                ar.evaluated = false;
                let mut p = p?;
                if decl.name == "bindValueTo" {
                    self.name_chosen(ar, t, p);
                    // The value a conditional shows, as content that names
                    // one reads.
                    p = self.shown_by_choice(ar, t, p).unwrap_or(p);
                }
                // A list made from an iteration, as its content is read.
                if decl.name == "extend" {
                    p = self.sequence_of_an_iteration(ar, t, p);
                }
                AttrValue::Ref(p)
            }
            // A component, not a prop of one; the compile records it on the
            // plan as well (`Planning::plan_links`).
            AttrKind::Component => {
                let m = self.single_macro(a).ok_or_else(|| Error::BadValue {
                    attr: decl.name.into(),
                    text: self.attr_text(a).unwrap_or_default(),
                })?;
                // An action named in each case is each case's (#3840).
                let p = self.plan_link(ar, t, scope, decl, m)?;
                // An entry of a list whose entries are components (`$ml[2]`
                // of a list of maths) is the component there, as the build
                // links it (LISTS-2.6, #4695).
                let plan = &ar.refs[p.index()];
                let row = matches!(&plan.entries[..], [e] if !e.index.is_dynamic())
                    && plan.prop.is_some_and(|p| {
                        p.of.entry_row().is_some() && p.sel == PropSel::At(PropAt::List)
                    });
                if plan.prop.is_some() && !row {
                    if let Some(cycle) = self.cycle_through_holder(t, scope, m) {
                        return Err(cycle);
                    }
                    return Err(Error::UnsupportedFor {
                        reason: "property",
                        message: format!(
                            "{}=\"${}\" must name a component, not a property of one",
                            decl.name,
                            d.macro_written(m)
                        ),
                    });
                }
                AttrValue::Ref(p)
            }
            // Literal text, or one reference to a component.
            AttrKind::Link => match self.single_macro(a) {
                Some(m) => {
                    let p = self.plan_link(ar, t, scope, decl, m)?;
                    // An entry of a list of points is the point the list
                    // draws there (`$pl[3]`, #4697).
                    let plan = &ar.refs[p.index()];
                    let row = matches!(&plan.entries[..], [e] if !e.index.is_dynamic())
                        && plan.prop.is_some_and(|p| {
                            p.of.lists_points() && p.sel == PropSel::At(PropAt::List)
                        });
                    // Which object the run decides is followed by no label.
                    if decl.name == "forObject"
                        && plan.steps.iter().any(
                            |s| matches!(s, Step::Iter(i) | Step::Item(_, i) if i.is_dynamic()),
                        )
                    {
                        return Err(Error::Unsupported(format!(
                            "{}=\"${}\": a label follows no index a value gives",
                            decl.name,
                            d.macro_written(m)
                        )));
                    }
                    if plan.prop.is_some() && !row {
                        if let Some(cycle) = self.cycle_through_holder(t, scope, m) {
                            return Err(cycle);
                        }
                        if self.past_the_one_in_a_group(t, scope, m) {
                            return Err(Error::AtNode {
                                mark: m,
                                error: Box::new(Error::IndexPastEnd(d.macro_written(m))),
                            });
                        }
                        return Err(Error::UnsupportedFor {
                            reason: "property",
                            message: format!(
                                "{}=\"${}\" must name a component, not a property of one",
                                decl.name,
                                d.macro_written(m)
                            ),
                        });
                    }
                    AttrValue::Ref(p)
                }
                None => match self.attr_text(a) {
                    Some(text) => AttrValue::Text(text),
                    None => AttrValue::Absent,
                },
            },
            // Only whether it is written: the compile records what it names
            // on the plan (`Planning::plan_links`).
            AttrKind::After(_) => AttrValue::Bool(true),
        })
    }
}

/// The parse of children into the record, each kind against a type that
/// declares it, and the merge of an element's own children over its
/// referent's.
/// Reading the source, a list's pieces: text and references split as a
/// list's entries are, by every stage that reads a list.
impl SourceReader<'_> {
    /// Content nodes read as a list's entries ([`ListPiece`]): text split
    /// at the commas outside any bracket pair where there is one (`x + 1,
    /// y` is two), else at the spaces outside them (`(1, 2) [3, 4]` is
    /// two); a reference alone between separators one piece, planned
    /// here, where it was written, one beside text part of its piece's
    /// math text, and each element child outside brackets the piece
    /// `element` makes of it. A list's children are split so, and so is an
    /// attribute read as a list (ACTIONS-1.4).
    pub(in crate::compile) fn split_list_pieces(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        owner: &str,
        nodes: &[NodeId],
        element: &mut dyn FnMut(&mut Arenas, NodeId) -> Result<ListPiece>,
    ) -> Result<Vec<ListPiece>> {
        let d = self.dast;
        let mut pieces = Vec::new();
        // The piece being read: its references inside brackets with the
        // text before each, and the text after the last.
        let mut frags: Vec<PieceFrag> = Vec::new();
        let mut piece = String::new();
        // The picks of each select of several named whole outside brackets
        // (LISTS-2.5, #3015), which its first pick stands for until its
        // entry is read.
        let mut selects: Vec<Vec<RefId>> = Vec::new();
        let mut depth = 0i32;
        // Brackets that don't balance are ignored: the separators split
        // the text wherever they are (`doenet-i0058`, which outlining
        // gives).
        let text = || {
            nodes
                .iter()
                .filter(|&&n| d.kind(n) == NodeKind::Text)
                .flat_map(|&n| d.str(n).chars())
        };
        let balanced = crate::components::values::list::brackets_balance(text());
        let bracket = |c: char| -> i32 {
            match c {
                '(' | '[' | '{' | '⟨' if balanced => 1,
                ')' | ']' | '}' | '⟩' if balanced => -1,
                _ => 0,
            }
        };
        // A comma outside brackets separates the entries, and then only a
        // comma does (`x + 1, y` is two); else the spaces do.
        let commas = {
            let mut depth = 0i32;
            text().any(|c| {
                depth += bracket(c);
                c == ',' && depth <= 0
            })
        };
        // With commas, every comma separates two entries, so `a,,b` has
        // an empty one in the middle (LISTS-1.6); `filled` is whether an
        // element child was the entry since the last comma.
        let mut filled = false;
        // References side by side are one entry, or one operand, where the
        // owner's type takes them so.
        let joins = ar.refs_join
            && ComponentType::from_tag(owner).is_some_and(|ty| {
                crate::components::values::list::is_list(ty) || ty.joins_references()
            });
        fn end(
            frags: &mut Vec<PieceFrag>,
            piece: &mut String,
            pieces: &mut Vec<ListPiece>,
            empty: bool,
        ) {
            // The blank text beside a reference alone between commas.
            let blank = |f: &PieceFrag| matches!(f, PieceFrag::Text(t) if t.trim().is_empty());
            if piece.trim().is_empty()
                && frags.iter().filter(|f| !blank(f)).count() == 1
                && frags.iter().any(|f| matches!(f, PieceFrag::Ref(_)))
            {
                frags.retain(|f| !blank(f));
            }
            if frags.is_empty() {
                let text = piece.trim();
                if !text.is_empty() || empty {
                    pieces.push(ListPiece::Text(text.to_string()));
                }
            } else if let [PieceFrag::Ref(p)] = frags[..]
                && piece.trim().is_empty()
            {
                // A reference alone between commas.
                pieces.push(ListPiece::Reference(p));
                frags.clear();
            } else if frags.iter().all(|f| match f {
                PieceFrag::Text(t) => t.trim().is_empty(),
                PieceFrag::Ref(_) => false,
            }) && piece.trim().is_empty()
            {
                frags.clear();
            } else {
                if !piece.is_empty() {
                    frags.push(PieceFrag::Text(std::mem::take(piece)));
                }
                pieces.push(ListPiece::Math(std::mem::take(frags)));
            }
            piece.clear();
        }
        for &n in nodes {
            match d.kind(n) {
                NodeKind::Text => {
                    for c in d.str(n).chars() {
                        depth += bracket(c);
                        let at_top = depth <= 0;
                        if at_top && (if commas { c == ',' } else { c.is_whitespace() }) {
                            end(&mut frags, &mut piece, &mut pieces, commas && !filled);
                            filled = false;
                        } else {
                            piece.push(c);
                        }
                    }
                }
                // Split by spaces, a reference with no space beside it is
                // part of the entry the text there is (`2$a` is one
                // entry, `2 $a` two; LISTS-1.6), and so is one right after
                // another in a list or an operator (`$a$b` is their
                // product, #4885, #5718). Elsewhere each is its own.
                NodeKind::Macro if depth <= 0 && !commas => {
                    if piece.is_empty() && !frags.is_empty() && !joins {
                        end(&mut frags, &mut piece, &mut pieces, false);
                    }
                    if !piece.is_empty() {
                        frags.push(PieceFrag::Text(std::mem::take(&mut piece)));
                    }
                    let refs = self.list_item_refs(ar, t, scope, n)?;
                    frags.push(PieceFrag::Ref(refs[0]));
                    selects.extend((refs.len() > 1).then_some(refs));
                }
                NodeKind::Macro => {
                    frags.push(PieceFrag::Text(std::mem::take(&mut piece)));
                    let refs = self.list_item_refs(ar, t, scope, n)?;
                    if depth <= 0 {
                        frags.push(PieceFrag::Ref(refs[0]));
                        selects.extend((refs.len() > 1).then_some(refs));
                        continue;
                    }
                    // In brackets, its picks are the tuple's entries
                    // (LISTS-1.7).
                    for (k, p) in refs.into_iter().enumerate() {
                        if k > 0 {
                            frags.push(PieceFrag::Text(", ".into()));
                        }
                        frags.push(PieceFrag::Ref(p));
                    }
                }
                // Made before the owner, and no item of it (PLACEMENT-1.4).
                NodeKind::Element if d.str(n) == "setup" => {}
                // Left out of a `<list>`, with a warning outlining gave.
                NodeKind::Element
                    if ComponentType::from_tag(owner)
                        .is_some_and(crate::components::values::list::is_list)
                        && crate::components::values::list::leaves_out(d.str(n)) => {}
                // Only its owner reads it (a point's constraint): outlining
                // left it out, with `doenet-w0107` (DIAGNOSTICS-2.1).
                NodeKind::Element
                    if ComponentType::from_tag(d.str(n))
                        .is_some_and(ComponentType::only_in_owner) => {}
                NodeKind::Element if depth <= 0 => {
                    end(&mut frags, &mut piece, &mut pieces, false);
                    let piece = element(ar, n)?;
                    // A select of several written there gives its picks, as
                    // one named there does (LISTS-2.5, #4531).
                    match piece {
                        ListPiece::Element(p) => match self.picks_written(ar, t, p) {
                            Some(picks) => {
                                // The repeat over picks the check counts, as
                                // one named there (#4531).
                                pieces.extend(picks.into_iter().map(|q| {
                                    match ar.refs[q.index()].steps.last() {
                                        Some(Step::Item(..)) => ListPiece::Element(q),
                                        _ => ListPiece::Reference(q),
                                    }
                                }));
                            }
                            None => pieces.push(piece),
                        },
                        _ => pieces.push(piece),
                    }
                    filled = true;
                }
                // A function's value (`$$f(1)`), or a value written, in
                // brackets is a coordinate, or a part of a text, read as a
                // reference there is (#5225, #5723).
                NodeKind::Element
                    if matches!(
                        d.str(n),
                        "evaluate" | "math" | "number" | "integer" | "text"
                    ) =>
                {
                    frags.push(PieceFrag::Text(std::mem::take(&mut piece)));
                    match element(ar, n)? {
                        ListPiece::Element(p) | ListPiece::Reference(p) => {
                            frags.push(PieceFrag::Ref(p));
                        }
                        _ => {
                            return Err(Error::Unsupported(format!(
                                "<{}> inside brackets among the children of <{owner}>",
                                d.str(n)
                            )));
                        }
                    }
                }
                NodeKind::Element => {
                    return Err(Error::Unsupported(format!(
                        "<{}> inside brackets among the children of <{}>",
                        d.str(n),
                        owner
                    )));
                }
                _ => {}
            }
        }
        end(&mut frags, &mut piece, &mut pieces, commas && !filled);
        Ok(self.with_picks(ar, pieces, &selects))
    }

    /// `pieces` with the picks of each select of several in `selects`, read
    /// as its first pick's reference: alone in its entry, an entry each.
    fn with_picks(
        &self,
        ar: &mut Arenas,
        pieces: Vec<ListPiece>,
        selects: &[Vec<RefId>],
    ) -> Vec<ListPiece> {
        let d = self.dast;
        if selects.is_empty() {
            return pieces;
        }
        let mut out = Vec::with_capacity(pieces.len());
        for piece in pieces {
            let picks_of = |p: RefId| selects.iter().find(|picks| picks[0] == p);
            // The reference alone in its entry.
            let alone = match &piece {
                ListPiece::Reference(p) => Some(*p),
                ListPiece::Math(frags) => {
                    let mut written = frags
                        .iter()
                        .filter(|f| !matches!(f, PieceFrag::Text(text) if text.trim().is_empty()));
                    match (written.next(), written.next()) {
                        (Some(PieceFrag::Ref(p)), None) => Some(*p),
                        _ => None,
                    }
                }
                _ => None,
            };
            match piece {
                _ if let Some(picks) = alone.and_then(picks_of) => {
                    out.extend(picks.iter().map(|&q| ListPiece::Reference(q)));
                }
                // Beside text it is a list in a math (`2$s`): the blank,
                // with a warning (LISTS-1.7).
                ListPiece::Math(frags) => {
                    let frags = frags.into_iter().map(|f| match f {
                        PieceFrag::Ref(p) if picks_of(p).is_some() => {
                            let node = ar.refs[p.index()].node;
                            let shown = d.macro_display(node);
                            PieceFrag::Ref(
                                ar.mix_ref(p, &crate::compile::read::list_in_math(&shown)),
                            )
                        }
                        f => f,
                    });
                    out.push(ListPiece::Math(frags.collect()));
                }
                piece => out.push(piece),
            }
        }
        out
    }

    /// What reference `n` gives a list written in `t`: itself, or, of a
    /// select of several named whole, each of its picks (LISTS-2.5, #3015).
    pub(in crate::compile) fn list_item_refs(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        n: NodeId,
    ) -> Result<Vec<RefId>> {
        match self.plan_ref(ar, t, scope, n) {
            Ok(p) => {
                // One through a group or an iteration that holds nothing else
                // (LISTS-2.4).
                let one = self.through_groups_of_one(ar, t, p).ok();
                let picks = one.and_then(|q| self.picks_written(ar, t, q));
                Ok(picks.unwrap_or_else(|| vec![self.sequence_of_an_iteration(ar, t, p)]))
            }
            // Not one whose options hold text beside their component, which
            // no item would show.
            Err(error) => match self.plan_whole_select(ar, t, scope, n) {
                Some((_, cid)) if self.options_hold_text(cid) => Err(error),
                Some((p, cid)) if let Some(q) = self.first_listed_pick(ar, p, cid) => Ok(vec![q]),
                _ => self.select_picks(ar, t, scope, n).ok_or(error),
            },
        }
    }
}

/// The type of the choices children `decl` holds, a choice input's.
pub(in crate::compile) fn choice_of(decl: &ChildrenDecl) -> Option<ComponentType> {
    let mut types = decl.groups.iter().flat_map(|g| g.types.iter().copied());
    types.find(|k| k.plays(Role::Choice))
}

/// Whether element `node` is made with `extend` or `copyWithState`: an
/// `<award>` or a `<choice>` so made records its owner's submissions, an
/// error (ANSWERS-2.2).
pub(in crate::compile) fn made_by_reference(d: &crate::dast::Dast, node: NodeId) -> bool {
    d.attrs(node).any(|a| {
        let name = d.attr_name(a);
        name.eq_ignore_ascii_case("extend") || name.eq_ignore_ascii_case("copyWithState")
    })
}

/// Whether type `ty` is a list over a value: maths', texts' or booleans'.
pub(in crate::compile) fn is_list_whole(ty: ComponentType) -> bool {
    crate::components::values::over_value::is_over_value(ty)
        || ty.plays(Role::WrittenTexts)
        || ty.plays(Role::WrittenBooleans)
}

/// Whether `source` is a constant that is no number.
fn is_no_number(source: &Source) -> bool {
    matches!(source, Source::Leaf(super::Leaf::Const(v)) if v.is_nan())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::dast::{document, el, load, mac};
    use crate::testing::prop_value as value;

    fn no_errors(doc: &crate::Document) {
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| d.kind != crate::DiagnosticKind::Error),
            "{:?}",
            doc.diagnostics()
        );
    }

    /// `children: Value`: a literal, one reference, math text and a
    /// blank, presentation passed over.
    #[test]
    fn value_children_are_a_literal_a_reference_math_or_blank() {
        let doc = load(document([
            el("number").name("a").text("3"),
            el("number").name("b").child(mac("a")),
            el("number").name("c").child(mac("a")).text(" + 1"),
            el("number")
                .name("d")
                .child(el("label").text("L"))
                .text("4"),
            el("number").name("e"),
        ]))
        .unwrap();
        no_errors(&doc);
        assert_eq!(value(&doc, "a.value"), 3.0);
        assert_eq!(value(&doc, "b.value"), 3.0);
        assert_eq!(value(&doc, "c.value"), 4.0);
        assert_eq!(value(&doc, "d.value"), 4.0);
        assert!(value(&doc, "e.value").is_nan());
    }

    /// `children: Value` read by a planner: a `<text>` is its literal, or
    /// what its one reference names.
    #[test]
    fn value_children_reach_a_planner() {
        let doc = load(document([
            el("text").name("t").text("hello"),
            el("text").name("u").child(mac("t")),
            el("boolean").name("b").child(mac("c")),
            el("boolean").name("c").text("true"),
        ]))
        .unwrap();
        no_errors(&doc);
        assert_eq!(value(&doc, "b.value"), 1.0);
        let (t, u) = (value(&doc, "t.value"), value(&doc, "u.value"));
        assert_eq!(t, u);
    }

    /// `children: Math`: the element's own math text, else its
    /// referent's, planned where each was written.
    #[test]
    fn math_children_are_the_elements_own_else_its_referents() {
        let doc = load(document([
            el("testValue").name("v").attr("value", "5"),
            el("testShape").name("s").child(mac("v")).attr("b", "1"),
            // A copy with children of its own (an extend may not have
            // them: REFERENCES-1.9).
            el("testShape").name("own").attr("copy", mac("s")).text("7"),
            el("testShape")
                .name("theirs")
                .attr("extend", mac("s"))
                .attr("b", "2"),
        ]))
        .unwrap();
        no_errors(&doc);
        assert_eq!(value(&doc, "s.a"), 5.0);
        assert_eq!((value(&doc, "own.a"), value(&doc, "own.b")), (7.0, 1.0));
        assert_eq!(
            (value(&doc, "theirs.a"), value(&doc, "theirs.b")),
            (5.0, 2.0)
        );
    }

    /// A group of element children: its members directly under the
    /// element; a copy with none of
    /// its own takes its referent's, and one with its own keeps them.
    #[test]
    fn group_members_are_the_elements_own_else_its_referents() {
        let grid = |dx: &str| el("constrainToGrid").attr("dx", dx).attr("dy", dx);
        let doc = load(document([
            el("graph").child(el("point").name("p").text("(1.2, 1.2)").child(grid("1"))),
            el("graph").child(el("point").name("q").text("(1.2, 1.2)").child(grid("2"))),
            el("graph").child(
                el("point")
                    .name("r")
                    .attr("extend", mac("q"))
                    .attr("y", "3.2"),
            ),
            el("graph").child(
                el("point")
                    .name("s")
                    .attr("extend", mac("q"))
                    .attr("y", "3.2")
                    .child(grid("1")),
            ),
        ]))
        .unwrap();
        no_errors(&doc);
        assert_eq!((value(&doc, "p.x"), value(&doc, "p.y")), (1.0, 1.0));
        assert_eq!((value(&doc, "q.x"), value(&doc, "q.y")), (2.0, 2.0));
        assert_eq!((value(&doc, "r.x"), value(&doc, "r.y")), (2.0, 4.0));
        assert_eq!((value(&doc, "s.x"), value(&doc, "s.y")), (1.0, 3.0));
    }

    /// An element child no group takes is content, read as a reference
    /// to the element built for it (ADR 0113): `(1, 2)` times 3.
    #[test]
    fn an_element_no_group_takes_is_content() {
        let doc = load(document([el("graph").child(
            el("point")
                .name("p")
                .text("(1, 2)")
                .child(el("number").text("3")),
        )]))
        .unwrap();
        assert_eq!(doc.value("p", "x"), Some(3.0));
        assert_eq!(doc.value("p", "y"), Some(6.0));
    }

    /// The merge, each part on its own: absent content and an empty group
    /// are the referent's, and what the element has is its own.
    #[test]
    fn the_merge_takes_each_part_the_element_lacks() {
        let member = |v: f64| Member {
            component_type: ComponentType::from_tag("constrainToGrid").unwrap(),
            record: Record {
                values: vec![AttrValue::Literal(Ok(v))],
                children: Children::default(),
                tag: String::new(),
            },
            node: NodeId::NONE,
            cases: Vec::new(),
        };
        let record = |content: Content, members: Vec<Member>| Record {
            values: Vec::new(),
            children: Children {
                content,
                groups: vec![members],
            },
            tag: String::new(),
        };
        let nodes = |n: u32| Content::Math(vec![NodeId::from_index(n as usize)].into());
        let theirs = record(nodes(1), vec![member(2.0)]);
        let merged = record(Content::Absent, Vec::new()).merged_over(&theirs);
        assert_eq!(merged.child_math().unwrap()[0], NodeId::from_index(1));
        assert_eq!(merged.group(0).len(), 1);
        let merged = record(nodes(3), vec![member(4.0), member(5.0)]).merged_over(&theirs);
        assert_eq!(merged.child_math().unwrap()[0], NodeId::from_index(3));
        assert_eq!(merged.group(0).len(), 2);
    }
}
