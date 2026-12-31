//! What each place wants (ADR 0076 §4): every attribute and the children
//! of every type, and the type of value that may arrive there.
//!
//! Most of it is a declaration made elsewhere, read here: an attribute that
//! gives a prop wants the prop's type ([`ComponentType::prop_type`]), and
//! an attribute's parse form ([`AttrKind`]) says whether it takes a value
//! or a literal read at load. [`OVERRIDES`] declares the places neither
//! says.

use super::{ComponentType, PropType};
use crate::components::{AttrKind, ChildrenKind, PropFrom};

/// A place a value arrives at on an element of a type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Place {
    /// The attribute of this name.
    Attr(&'static str),
    /// The element's children, as its `children:` declares them.
    Children,
    /// The element children of a group (`<award>`s of an `<answer>`).
    Group(&'static str),
    /// The children of the element that owns this one (an `<award>`'s
    /// `<answer>`), as that element types them.
    Owner,
    /// The one type the inputs written in the element share, through the
    /// composites they are written in (ANSWERS-1.3, ANSWERS-1.2).
    Inputs,
}

/// What a place wants (ADR 0076 §4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Want {
    /// A value of the type, which a reference may give: a point's `x` a
    /// number, `hide` a boolean. [`PropType::ByElement`] is a type the
    /// element decides (a list's entries by its `type`, a sort's by its
    /// items, one type across them, LISTS-2.5).
    Value(PropType),
    /// A literal of the type, written in the source and read at load: a
    /// setting (`simplify`, `numVertices="5"`, `type="text"`), never a
    /// reference (TYPES-2.1).
    Literal(ComponentType),
    /// The type another place of the element wants (ACTIONS-1.3): an
    /// `<updateValue>`'s `newValue` its `target`'s.
    SameAs(Place),
    /// A component, not a value: what an action acts on, what presses an
    /// element (ADR 0040, ADR 0042); of one of these types, any when
    /// empty.
    Component(&'static [ComponentType]),
    /// Content a renderer shows: any component.
    Content,
    /// Nothing: an attribute accepted only to be refused, children read by
    /// nothing.
    Nothing,
}

use ComponentType as C;

/// The places whose want neither a prop nor an attribute's parse form
/// says.
pub const OVERRIDES: &[(ComponentType, Place, Want)] = &[
    // A best-fit line's `data` prop is one math, its attribute points.
    (
        C::BestFitLine,
        Place::Attr("data"),
        Want::Value(PropType::ListOf(C::Point)),
    ),
    // A value of the type of what it writes (ACTIONS-1.3).
    (
        C::UpdateValue,
        Place::Attr("newValue"),
        Want::SameAs(Place::Attr("target")),
    ),
    (C::UpdateValue, Place::Attr("target"), Want::Component(&[])),
    // An answer compares what its inputs are, and an award holds a value
    // of what its answer compares (ANSWERS-1.3); a literal `type` names it
    // instead (TYPES-2.5).
    (C::Answer, Place::Children, Want::SameAs(Place::Inputs)),
    (C::Award, Place::Children, Want::SameAs(Place::Owner)),
    // `simplify="full"`, `expand`: a keyword, or on.
    (C::Math, Place::Attr("simplify"), Want::Literal(C::Text)),
    (C::Math, Place::Attr("expand"), Want::Literal(C::Text)),
];

impl ComponentType {
    /// Every place of the type: its attributes, its children unless it
    /// reads none, and its groups.
    pub fn places(self) -> Vec<Place> {
        let def = self.def();
        let mut places: Vec<Place> = def.attributes.iter().map(|a| Place::Attr(a.name)).collect();
        if def.children.kind != ChildrenKind::None {
            places.push(Place::Children);
        }
        places.extend(def.children.groups.iter().map(|g| Place::Group(g.name)));
        places
    }

    /// What `place` wants on an element of the type; `None` for a place the
    /// type does not have.
    pub fn wants(self, place: Place) -> Option<Want> {
        if let Some(&(_, _, want)) = OVERRIDES.iter().find(|(t, p, _)| *t == self && *p == place) {
            return Some(want);
        }
        let def = self.def();
        match place {
            Place::Attr(name) => {
                let kind = def.attributes.iter().find(|a| a.name == name)?.kind;
                Some(self.attr_wants(name, kind))
            }
            Place::Children => Some(match def.children.kind {
                ChildrenKind::None => Want::Nothing,
                ChildrenKind::Rendered => Want::Content,
                ChildrenKind::Value | ChildrenKind::Math => {
                    let given = def.props.iter().find(|p| p.from == PropFrom::Children);
                    let prop = given.map(|p| p.name).or(def.default_prop);
                    match prop.and_then(|p| self.prop_type(p)) {
                        Some(t) => Want::Value(t),
                        // What the element makes of them is its own (a
                        // function's pieces, an angle's measure).
                        None => Want::Value(PropType::ByElement),
                    }
                }
                ChildrenKind::List => Want::Value(match self.list() {
                    Some(list) => self
                        .prop_type(list.names.first().copied().unwrap_or(""))
                        .unwrap_or(PropType::ByElement),
                    None => PropType::ByElement,
                }),
            }),
            Place::Group(name) => {
                let group = def.children.groups.iter().find(|g| g.name == name)?;
                Some(Want::Component(group.types))
            }
            // Places of the relation graph alone, which wants say nothing
            // of.
            Place::Owner | Place::Inputs => None,
        }
    }

    /// What the attribute `name`, of parse form `kind`, wants: the type of
    /// the prop it gives, where it gives one, else what its form takes.
    fn attr_wants(self, name: &'static str, kind: AttrKind) -> Want {
        // A literal, a component, or one refused, whatever prop it gives.
        let alone = kind.wants_alone();
        if !matches!(alone, Want::Value(_)) {
            return alone;
        }
        // The prop it gives: one that reads it, one it binds, or the prop
        // of its name.
        let gives = self
            .prop_defs()
            .iter()
            .find(|p| p.attr == Some(name) || p.bind == Some(name))
            .map(|p| p.name)
            .or_else(|| self.prop_index(name).map(|_| name));
        if let Some(t) = gives.and_then(|p| self.prop_type(p)) {
            return Want::Value(t);
        }
        alone
    }
}

impl AttrKind {
    /// What an attribute of this parse form wants when it gives no prop:
    /// an on/off attribute a boolean, a point attribute a point, a list of
    /// them a list of points; a list's entries, a reference or a value as
    /// children are one, the type the element decides.
    pub fn wants_alone(self) -> Want {
        use AttrKind as K;
        match self {
            K::Bool { .. } | K::LiteralFlag | K::On => Want::Literal(C::Boolean),
            K::Number { .. } | K::Literal { .. } => Want::Literal(C::Number),
            K::Text | K::Choice(_) | K::Length => Want::Literal(C::Text),
            K::Written => Want::Nothing,
            K::Component | K::Link | K::After(_) => Want::Component(&[]),
            K::Flag { .. } | K::FlagOrWords(_) => Want::Value(PropType::Is(C::Boolean)),
            K::Point => Want::Value(PropType::Is(C::Point)),
            K::Points { .. } => Want::Value(PropType::ListOf(C::Point)),
            K::Scalars => Want::Value(PropType::ListOf(C::Number)),
            K::Math => Want::Value(PropType::Is(C::Math)),
            K::ChoiceOrRef(_) | K::TextOrRef => Want::Value(PropType::Is(C::Text)),
            K::LengthOrRef => Want::Value(PropType::ByElement),
            K::Scalar | K::Value | K::Limit => Want::Value(PropType::Is(C::Number)),
            K::Entries | K::Ref | K::Content => Want::Value(PropType::ByElement),
        }
    }
}

impl PropType {
    /// The type in an author's words: "a number", "a list of points".
    pub fn described(self) -> String {
        let a = |t: ComponentType| {
            let tag = t.tag();
            let article = if tag.starts_with(['a', 'e', 'i', 'o', 'u']) {
                "an"
            } else {
                "a"
            };
            format!("{article} <{tag}>")
        };
        match self {
            PropType::Is(t) => a(t),
            PropType::ListOf(t) => format!("a list of <{}>s", t.tag()),
            PropType::ByElement | PropType::Code => "a value".into(),
        }
    }

    /// The type as [`fit`](super::fit) judges it, when it is one an author
    /// can name: not a code, nor a type the element decides.
    pub fn author_type(self) -> Option<super::AuthorType> {
        match self {
            PropType::Is(t) => Some(super::AuthorType::Tag(t)),
            PropType::ListOf(t) => Some(super::AuthorType::List(t)),
            PropType::ByElement | PropType::Code => None,
        }
    }
}

impl Want {
    /// How a value of type `have` arriving at a place that wants this fits
    /// (ADR 0076 §4): `None` where the declarations alone cannot judge (a
    /// type the element decides, a code, a place that wants another
    /// place's type) or the place takes no value (a literal, content, a
    /// component).
    pub fn fit(self, have: PropType) -> Option<super::Fit> {
        match self {
            Want::Value(want) => Some(super::fit(have.author_type()?, want.author_type()?)),
            Want::Literal(_)
            | Want::SameAs(_)
            | Want::Component(_)
            | Want::Content
            | Want::Nothing => None,
        }
    }
}
