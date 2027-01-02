//! Author types (ADR 0076): what a component, an entry or a reference *is*,
//! in words an author would use ("a text", "a point", "a list of maths"),
//! and the three relations that let a value of one type be used as another.
//!
//! Each component type declares its type here ([`ComponentType::type_decl`],
//! one exhaustive match, so a new component type does not compile without
//! one), and [`fit`] is the one judgment of a value of one type where
//! another is wanted. The compile's typing stage reads them
//! (`compile/read/types.rs`): planning's type questions are answered from
//! it, and an extend is judged by [`extend_as`]. The representation flags
//! beside them ([`EntryKind`](crate::components::EntryKind),
//! [`TextKind`](crate::components::TextKind),
//! [`ResponseKind`](crate::components::ResponseKind), `reads_as`) are the
//! build's, and this module's tests hold them in agreement. Anything finer
//! the core knows about a value (its representation, whether it is numeric
//! now, how many cells it has) is a fact of an analysis, never a type, and
//! decides no diagnostic and no value (ADR 0105).

use super::ComponentType;

/// The three kinds of type (LISTS-2.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeKind {
    /// A math, a number, an integer, a text or a boolean, or a type that
    /// *is a* one of them (a `<sum>` is a math).
    Value,
    /// A point, a line, a function, an answer, an input: a thing with
    /// props, which may stand in as one of them.
    Object,
    /// A paragraph, a section, markup: everything a document shows that is
    /// neither. All content is one type.
    Content,
}

/// What a type is to an author, as one exhaustive declaration per component
/// type ([`ComponentType::type_decl`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeDecl {
    /// A type named by its tag: a value, an object or content, with its
    /// relations to other types.
    Named(Typing),
    /// A list of entries of a type: a `<numberList>` is a list of numbers.
    ListOf(ComponentType),
    /// Another type's element, as the author wrote it: a math list whose
    /// count follows a math value (ADR 0063) is a `<mathList>`, a math the
    /// core holds as a tuple is a `<math>`.
    Presents(ComponentType),
    /// Typed from what is written in the element, not from its tag: a
    /// composite from its contents (ADR 0076 §5), a `<sequence>` by its
    /// `type`, a `<sort>` by its items, an answer's response by its input.
    ByElement,
}

/// A type named by its tag: its kind and its relations (ADR 0076 §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Typing {
    /// Value, object or content.
    pub kind: TypeKind,
    /// The types it *is a*, directly: an integer is a number. The relation
    /// is transitive.
    pub is_a: &'static [ComponentType],
    /// The prop it presents when a value is wanted, if any.
    pub stands_in: Option<StandsIn>,
    /// The types a different value may be made of it as, each with whether
    /// the conversion runs backward.
    pub converts_to: &'static [Converts],
}

impl Typing {
    /// A type with no relations of its own.
    const fn of(kind: TypeKind) -> Self {
        Typing {
            kind,
            is_a: &[],
            stands_in: None,
            converts_to: &[],
        }
    }

    /// A type that *is a* those.
    const fn is_a(mut self, is_a: &'static [ComponentType]) -> Self {
        self.is_a = is_a;
        self
    }

    /// A type that stands in as one of its props.
    const fn stands_in(mut self, stands_in: StandsIn) -> Self {
        self.stands_in = Some(stands_in);
        self
    }

    /// A type that converts to those.
    const fn converts_to(mut self, converts_to: &'static [Converts]) -> Self {
        self.converts_to = converts_to;
        self
    }
}

/// How a type presents one prop of itself when a value is wanted (REFERENCES-2.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StandsIn {
    /// It *is* its value (an input, an `<angle>`): it stands in as `ty`,
    /// and may then convert as `ty` does (`<number extend="$mi"/>`).
    IsItsValue {
        /// The prop read.
        prop: &'static str,
        /// What the prop is.
        ty: ComponentType,
    },
    /// It *has* a value to show (a line's equation, a label's text): it
    /// stands in as `ty` and nothing further (`<text extend="$line"/>` is a
    /// mismatch).
    Shows {
        /// The prop read.
        prop: &'static str,
        /// What the prop is.
        ty: ComponentType,
    },
}

impl StandsIn {
    /// The prop read.
    pub const fn prop(self) -> &'static str {
        match self {
            StandsIn::IsItsValue { prop, .. } | StandsIn::Shows { prop, .. } => prop,
        }
    }

    /// What the prop is.
    pub const fn ty(self) -> ComponentType {
        match self {
            StandsIn::IsItsValue { ty, .. } | StandsIn::Shows { ty, .. } => ty,
        }
    }
}

/// One declared conversion: to a type, and whether a change of the result
/// is written back (`<point extend="$v"/>` drags `v`; a text shown from a
/// number is not written back).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Converts {
    /// The type made.
    pub to: ComponentType,
    /// Whether the conversion runs backward.
    pub backward: bool,
}

/// A conversion both ways.
const fn both(to: ComponentType) -> Converts {
    Converts { to, backward: true }
}

/// A conversion one way.
const fn one_way(to: ComponentType) -> Converts {
    Converts {
        to,
        backward: false,
    }
}

/// A type as an author can say it (ADR 0076 §2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthorType {
    /// A component type, named by its tag (content all one type).
    Tag(ComponentType),
    /// Any number of entries, each of this type.
    List(ComponentType),
    /// A fixed number of entries with a type for each position.
    Tuple(&'static [ComponentType]),
}

impl AuthorType {
    /// The author type of a component type's element, from its tag alone:
    /// `None` for one typed by what is written in it
    /// ([`TypeDecl::ByElement`]).
    pub fn of(ty: ComponentType) -> Option<AuthorType> {
        match ty.type_decl() {
            TypeDecl::Named(_) => Some(AuthorType::Tag(ty)),
            TypeDecl::ListOf(entry) => Some(AuthorType::List(entry)),
            TypeDecl::Presents(other) => AuthorType::of(other),
            TypeDecl::ByElement => None,
        }
    }

    /// A tuple whose positions all agree is a list of that type (ADR 0076
    /// §2).
    fn normalized(self) -> AuthorType {
        match self {
            AuthorType::Tuple([first, rest @ ..]) if rest.iter().all(|t| t == first) => {
                AuthorType::List(*first)
            }
            other => other,
        }
    }
}

/// The answer of [`fit`]: how a value of one type is used where another is
/// wanted (ADR 0076 §4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fit {
    /// It *is a* the wanted type: used unchanged.
    Same,
    /// It stands in as one of its props, which is then used unchanged or
    /// converted.
    StandsIn {
        /// The prop read.
        prop: &'static str,
        /// The conversion after it, if one is needed.
        then: Option<Conversion>,
    },
    /// A different value is made of it.
    Converts(Conversion),
    /// No chain connects the two: what that does is the place's kind, not
    /// the pair's.
    Mismatch,
}

/// A conversion [`fit`] chose: from a type (after any stand-in), to a type,
/// and whether it runs backward.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Conversion {
    /// The type converted from: the value's, or a type it *is a*.
    pub from: AuthorType,
    /// The type made: the wanted one, or one that *is a* it.
    pub to: AuthorType,
    /// Whether a change of the result is written back.
    pub backward: bool,
}

/// Whether `a` *is a* `b`: the same type, the same kind of content, or by
/// the declared relation, transitively.
pub fn is_a(a: ComponentType, b: ComponentType) -> bool {
    if a == b {
        return true;
    }
    match (a.typing(), b.typing()) {
        (Some(x), Some(y)) if x.kind == TypeKind::Content && y.kind == TypeKind::Content => true,
        (Some(x), _) => x.is_a.iter().any(|&s| is_a(s, b)),
        _ => false,
    }
}

/// `a` and every type it *is a*, nearest first.
pub(crate) fn supertypes(a: ComponentType) -> Vec<ComponentType> {
    let mut out = vec![a];
    let mut k = 0;
    while k < out.len() {
        if let Some(t) = out[k].typing() {
            for &s in t.is_a {
                if !out.contains(&s) {
                    out.push(s);
                }
            }
        }
        k += 1;
    }
    out
}

/// The one conversion from `have` to `want`, with *is a* free at either
/// end: from `have` or a type it is, to `want` or a type that is it.
/// One straight to `want` is chosen over one to a type that is it: a text
/// to a math is parsed as a math, not as a number.
fn convert(have: ComponentType, want: ComponentType) -> Option<Conversion> {
    let declared = || {
        supertypes(have).into_iter().flat_map(|from| {
            let all = from.typing().map_or(&[][..], |t| t.converts_to);
            all.iter().map(move |c| (from, *c))
        })
    };
    let (from, c) = declared()
        .find(|(_, c)| c.to == want)
        .or_else(|| declared().find(|(_, c)| is_a(c.to, want)))?;
    Some(Conversion {
        from: AuthorType::Tag(from),
        to: AuthorType::Tag(c.to),
        backward: c.backward,
    })
}

/// How a value of type `have` is used where `want` is wanted (ADR 0076 §3,
/// §4): unchanged when it *is a* `want`; else through the longest chain,
/// one *stands in as* then one *converts to*, each optional, with *is a*
/// free at either end; else a mismatch. A conversion never follows a
/// conversion, and nothing follows a stand-in that shows a value.
pub fn fit(have: AuthorType, want: AuthorType) -> Fit {
    match (have.normalized(), want.normalized()) {
        (AuthorType::Tag(h), AuthorType::Tag(w)) => fit_tags(h, w),
        (AuthorType::List(h), AuthorType::List(w)) if is_a(h, w) => Fit::Same,
        // A list from the matching scalar.
        (AuthorType::Tag(h), AuthorType::List(w)) => {
            let to_list = |from: ComponentType| Conversion {
                from: AuthorType::Tag(from),
                to: AuthorType::List(w),
                backward: true,
            };
            match fit_tags(h, w) {
                Fit::Same => Fit::Converts(to_list(h)),
                Fit::StandsIn { prop, then: None } => Fit::StandsIn {
                    prop,
                    then: h
                        .typing()
                        .and_then(|t| t.stands_in)
                        .map(|s| to_list(s.ty())),
                },
                _ => Fit::Mismatch,
            }
        }
        (AuthorType::Tuple(h), AuthorType::Tuple(w))
            if h.len() == w.len() && h.iter().zip(w).all(|(&a, &b)| is_a(a, b)) =>
        {
            Fit::Same
        }
        _ => Fit::Mismatch,
    }
}

/// [`fit`] between two types named by their tags.
fn fit_tags(have: ComponentType, want: ComponentType) -> Fit {
    if is_a(have, want) {
        return Fit::Same;
    }
    let Some(typing) = have.typing() else {
        return Fit::Mismatch;
    };
    let stand_in = typing.stands_in;
    if let Some(s) = stand_in
        && is_a(s.ty(), want)
    {
        return Fit::StandsIn {
            prop: s.prop(),
            then: None,
        };
    }
    if let Some(c) = convert(have, want) {
        return Fit::Converts(c);
    }
    match stand_in {
        Some(StandsIn::IsItsValue { prop, ty }) => match convert(ty, want) {
            Some(c) => Fit::StandsIn {
                prop,
                then: Some(c),
            },
            None => Fit::Mismatch,
        },
        _ => Fit::Mismatch,
    }
}

/// What a collect gathers: what a component of it is taken for
/// ([`ComponentType::gathered_by`]), and with `numbers` a math only while its
/// value is a number (VALUES-1.8).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Wanted {
    pub ty: ComponentType,
    pub numbers: bool,
}

impl ComponentType {
    /// The row an entry of this list type is made as, from `row`, the
    /// one its entry's cell gives: a number entry of a list its type
    /// declares a list of maths (a list operator's) is a math row, as the
    /// current core makes it (`listEntryComponentType`, CORE-REQUESTS row
    /// 117), its value the number as math.
    pub fn row_as_math(self, row: ComponentType) -> bool {
        row == crate::components::Role::Value.ty()
            && matches!(self.type_decl(), TypeDecl::ListOf(ComponentType::Math))
    }

    /// The value type a `<collect>` takes a component of this type for: a
    /// math, a number, a text or a boolean, one written as such or computed
    /// (a `<sum>`, an `<and>`; `collect.component-type`). None for an
    /// object, a list, or a value with a type of its own (an interval).
    fn gathered_value(self) -> Option<ComponentType> {
        use ComponentType::*;
        if self.plays(crate::components::Role::MathValue) {
            return Some(Math);
        }
        if matches!(
            self,
            Matrix | Interval | SubsetOfReals | Coords | When | RightHandSide | ComponentSize
        ) || self.typing()?.kind != TypeKind::Value
        {
            return None;
        }
        let all = supertypes(self);
        [Number, Math, Text, Boolean]
            .into_iter()
            .find(|ty| all.contains(ty))
    }

    /// Whether a `<collect>` of `wanted` gathers a component of this type:
    /// one of the tag, a value of its type ([`Self::gathered_value`]), every
    /// number being a math, or one of a tag built on it, an object that
    /// declares it is one (a `<triangle>` is a `<polygon>`,
    /// `collect.component-type`, #3846).
    pub fn gathered_by(self, wanted: ComponentType) -> bool {
        self == wanted
            || self.built_on(wanted)
            || matches!(
                wanted,
                ComponentType::Math | ComponentType::Text | ComponentType::Boolean
            ) && self
                .gathered_value()
                .is_some_and(|v| v == wanted || is_a(v, wanted))
    }

    /// What a collect of `componentType` this type gathers, and what its
    /// items are: a collect of numbers, maths while they are numbers. None
    /// for an integer, which is a number, no type of its own (VALUES-1.8).
    pub(crate) fn wanted_by_collect(self) -> Option<Wanted> {
        let numbers = self == ComponentType::Number;
        (self != ComponentType::Integer).then_some(Wanted {
            ty: if numbers { ComponentType::Math } else { self },
            numbers,
        })
    }

    /// Whether the source says a written component of this type is one a
    /// collect of `wanted` gathers: a number is a math, and whether a math
    /// is a number its value says (VALUES-1.8).
    pub(crate) fn surely_gathered_by(self, wanted: Wanted) -> bool {
        match self {
            ComponentType::Math if wanted.numbers => false,
            ComponentType::Number | ComponentType::Integer => {
                matches!(wanted.ty, ComponentType::Math | ComponentType::Number)
            }
            _ => self == wanted.ty || self.built_on(wanted.ty),
        }
    }

    /// The `type`s of a list whose entries a collect of this type gathers:
    /// numbers are maths too (VALUES-1.8).
    pub(crate) fn list_types_gathered(self) -> impl Iterator<Item = &'static str> {
        [self.tag()]
            .into_iter()
            .chain((self == ComponentType::Math).then_some("number"))
    }

    /// Whether a component of this type is a number whatever its value is,
    /// which a collect of numbers always gathers (VALUES-1.8).
    pub fn is_always_number(self) -> bool {
        self.gathered_value() == Some(ComponentType::Number)
    }

    /// What a collect of numbers gathers where nothing it may gather is a
    /// math.
    pub(crate) const NUMBER_GATHERED: ComponentType = ComponentType::Number;

    /// Of what a collect of numbers may gather of a component of this type,
    /// whether it is a number whatever its value; None for a type it gathers
    /// nothing of.
    pub(crate) fn gathered_surely_a_number(self) -> Option<bool> {
        // A list may be of maths.
        if self.lists_entries()
            || self.entry_row().is_some()
            || crate::components::values::list::is_list(self)
        {
            return Some(false);
        }
        self.gathered_by(ComponentType::Math)
            .then(|| self.is_always_number())
    }

    /// Whether a `<collect>` of `wanted` gathers a `<p>` for each item of a
    /// component of this type while it writes paragraphs (its `unit`): a
    /// `<lorem>`'s (`lorem.count`, #5507).
    pub fn writes_gathered_paragraphs(self, wanted: ComponentType) -> bool {
        self == ComponentType::Lorem && wanted == ComponentType::P
    }

    /// Whether a `<collect>` of this type wraps what it gathers of no such
    /// type, a text ([`Self::writes_gathered_paragraphs`]).
    pub fn wraps_gathered_text(self) -> bool {
        self == ComponentType::P
    }

    /// Whether this is an object type built on object type `base`, by the
    /// relation the types declare, transitively.
    pub fn built_on(self, base: ComponentType) -> bool {
        self != base
            && self.typing().is_some_and(|t| t.kind == TypeKind::Object)
            && supertypes(self).contains(&base)
    }

    /// Whether the made rows of a list of this type are values a `<collect>`
    /// of maths gathers, each made a `<math>` ([`Self::gathered_by`]).
    pub fn rows_gathered_as_math(self, wanted: ComponentType) -> bool {
        wanted == ComponentType::Math && self.entry_row().is_some_and(|row| row.gathered_by(wanted))
    }

    /// The positions of a math type's `expr` and of the `value` that
    /// stands for it.
    pub fn math_ports(self) -> Option<(usize, usize)> {
        let value = self.prop_index(self.default_prop()?)?;
        Some((usize::from(self.expr_of(value)?.at), value))
    }

    /// What the type is to an author (ADR 0076 §7), declared for every
    /// type.
    pub const fn type_decl(self) -> TypeDecl {
        use ComponentType::*;
        use TypeDecl::*;
        use TypeKind::*;
        const fn value(is_a: &'static [ComponentType]) -> TypeDecl {
            Named(Typing::of(Value).is_a(is_a))
        }
        const fn object() -> TypeDecl {
            Named(Typing::of(Object))
        }
        const fn object_is(is_a: &'static [ComponentType]) -> TypeDecl {
            Named(Typing::of(Object).is_a(is_a))
        }
        /// An input, which *is* its value (REFERENCES-2.2).
        const fn input(prop: &'static str, ty: ComponentType) -> TypeDecl {
            Named(Typing::of(Object).stands_in(StandsIn::IsItsValue { prop, ty }))
        }
        // REFERENCES-2.2's pairs, each declared by the type converted from.
        // An angle is made from a math, a number or a text, its measure
        // (REFERENCES-2.2), and writes back to a math.
        const MATH: &[Converts] = &[
            both(Number),
            one_way(Text),
            both(Point),
            both(Vector),
            both(Angle),
            // A tuple's entries as coords (#5010).
            one_way(Coords),
        ];
        const SHOWN: &[Converts] = &[one_way(Text)];
        const PARSED: &[Converts] = &[one_way(Number), one_way(Math), one_way(Angle)];
        // A point's or a vector's coordinates as a coords (#5010).
        const POINT: &[Converts] = &[both(Vector), both(Math), one_way(Coords)];
        const VECTOR: &[Converts] = &[both(Point), both(Math), one_way(Coords)];
        match self {
            // The five value types (LISTS-2.5), and REFERENCES-2.2's pairs among them: math,
            // number and text among each other, text from a boolean. A
            // boolean and a number, and a text and a boolean, are not a
            // pair (VALUES-1.4).
            Math => Named(Typing::of(Value).converts_to(MATH)),
            // A number is a math (ADR 0076, Departures 1).
            Number => Named(Typing::of(Value).is_a(&[Math]).converts_to(SHOWN)),
            Integer => value(&[Number]),
            Text => Named(Typing::of(Value).converts_to(PARSED)),
            Boolean => Named(Typing::of(Value).converts_to(SHOWN)),

            // Values of those types, as an operator or a format makes them.
            Evaluate | Abs | Sign | Floor | Ceil | Round | SetSmallToZero | Sum | Product
            | Mean | Median | Min | Max | Mod | Gcd | Lcm | Count | Variance
            | StandardDeviation | Matrix | Interval | SubsetOfReals | ExtractMath => value(&[Math]),
            // A point's coordinates, a math whose tuples are vectors.
            Coords => value(&[Math]),
            ClampNumber | WrapNumberPeriodic => value(&[Number]),
            // An index is an integer.
            ArgMin | ArgMax | IndexOf | SearchSorted => value(&[Integer]),
            Pluralize | ExtractMathOperator | IntComma => value(&[Text]),
            And | Or | Xor | Iff | Implies | Not | IsInteger | IsNumber | IsBetween | IsBlank | When => {
                value(&[Boolean])
            }

            // Inputs, each its value (REFERENCES-1.3, REFERENCES-2.2); an input is not made from
            // a value (`doenet-e0062`), so none declares a conversion.
            NumberInput | Slider | ItemSlider => input("value", Number),
            BooleanInput => input("value", Boolean),
            TextInput | TextSlider => input("value", Text),
            // A choice input is the text of its choice (ADR 0077, amended):
            // the current core's `selectedValues`.
            ChoiceInput => input("selectedValue", Text),
            // One whose choices each hold a math is that math (#3731).
            MathChoiceInput => input("selectedValue", Math),
            MathInput | FractionInput | MatrixInput => input("value", Math),
            // An angle is its measure (REFERENCES-2.2).
            Angle => input("radians", Math),

            // Points and vectors, among each other and with a math
            // (REFERENCES-2.2).
            Point => Named(Typing::of(Object).converts_to(POINT)),
            Vector => Named(Typing::of(Object).converts_to(VECTOR)),
            Endpoint | EquilibriumPoint => object_is(&[Point]),

            // As a line, each shows its equation (#5565).
            BestFitLine | EquilibriumLine => {
                Named(
                    Typing::of(Object)
                        .is_a(&[Line])
                        .stands_in(StandsIn::Shows {
                            prop: "equation",
                            ty: Math,
                        }),
                )
            }
            Triangle | Rectangle | RegularPolygon => object_is(&[Polygon]),
            EquilibriumCurve => object_is(&[Curve]),
            Derivative | ClampFunction | WrapFunctionPeriodic | PiecewiseFunction => {
                object_is(&[Function])
            }
            // A line has its equation to show (REFERENCES-2.2): made into a math it is
            // its equation, and nothing further.
            Line => Named(Typing::of(Object).stands_in(StandsIn::Shows {
                prop: "equation",
                ty: Math,
            })),
            // An award shows whether it was awarded, and nothing further
            // (REFERENCES-1.3).
            Award => Named(Typing::of(Object).stands_in(StandsIn::Shows {
                prop: "awarded",
                ty: Boolean,
            })),
            // A choice shows whether it was submitted, and nothing further
            // (#3979).
            Choice => Named(Typing::of(Object).stands_in(StandsIn::Shows {
                prop: "submitted",
                ty: Boolean,
            })),
            // A function made into a math is its formula (REFERENCES-2.2,
            // #4511), and into nothing else.
            Function => {
                const FUNCTION: &[Converts] = &[one_way(Math)];
                Named(Typing::of(Object).converts_to(FUNCTION))
            }
            Circle | LineSegment | Polygon | Polyline | Ray | Parabola | Curve
            | Answer | UpdateValue | CallAction | TriggerSet
            | ConstrainTo | ConstrainToGrid | AttractTo | AttractToGrid
            | ConstrainToGraph | ConstrainToInterior | ConstrainToAngles | AttractToAngles
            | BezierControls | ControlVectors
            | FractionInputPart | MatrixInputRow | BoundMatrixInputRow | MatrixInputCell
            | SpreadsheetGrid | SpreadsheetRow
            | SummaryStatistics => object(),
            // structure-pages group: a button the host presses on its clock.
            AnimateFromSequence => object(),
            // A field drawn from its function (ADR 0092).
            SlopeField | VectorField => object(),
            // What an answer records beside its inputs (ADR 0098).
            ConsiderAsResponses => object(),
            // math-operators group
            SolveEquations | EigenDecomposition => object(),
            ConvertSetToList | Substitute => value(&[Math]),
            SubstituteText => value(&[Text]),
            HasSameFactoring | MatchesPattern => value(&[Boolean]),
            // A chart's group of data: its values.
            Series => ListOf(Number),
            // Its pieces, each a text, as a repeat's items are typed.
            Split | TextPieces | Iterates => ByElement,
            // inputs-ode group
            // An ODE system holds its solutions (ADR 0118); a right-hand
            // side is a math.
            OdeSystem => object(),
            RightHandSide => value(&[Math]),
            CodeEditor => input("value", Text),
            SubsetOfRealsInput => input("subsetValue", SubsetOfReals),

            // Lists (ADR 0041).
            NumberList
            | SelectRandomNumbers
            | SampleRandomNumbers
            | SelectPrimeNumbers
            | SamplePrimeNumbers
            | SampleMultivariateRandomNumber
            | CappedNumberList
            | IndexOfList => ListOf(Number),
            MathList | CumulativeSum | CumulativeProduct | CumulativeMin | CumulativeMax
            | Differences | MatrixRow | MatrixColumn | CappedMatrixRow | CappedMatrixColumn
            | CappedMathList => ListOf(Math),
            TextList | CappedTextList => ListOf(Text),
            BooleanList | CappedBooleanList => ListOf(Boolean),
            PointList | CappedPointList | Intersection => ListOf(Point),
            VectorList => ListOf(Vector),
            IntervalList => ListOf(Interval),
            // Indices and counts (ADR 0078).
            SortIndices | Tally | BinCounts => ListOf(Integer),

            // What the core makes of an element the author named otherwise.
            MathValue | Tuple => Presents(Math),
            PointListEntry => Presents(Point),
            CaseCondition => Presents(Case),
            OverValueMathList => Presents(MathList),
            OverValueNumberList => Presents(NumberList),
            OverValueTextList => Presents(TextList),
            OverValueBooleanList => Presents(BooleanList),
            OverValuePointList => Presents(PointList),
            OverValueVectorList => Presents(VectorList),
            PolylineOverIterations => Presents(Polyline),
            PolygonOverIterations => Presents(Polygon),
            CurveThroughLive => Presents(Curve),
            PointListOverIterations => Presents(PointList),
            BoundMatrixInput => Presents(MatrixInput),
            StructuralSequence | StructuralLetterSequence | StructuralMathSequence => {
                Presents(Sequence)
            }
            // The iterates of a function, a list of maths (LISTS-1.3).
            FunctionIterates => Presents(MathList),

            // Typed from what is written in it.
            Group | Select | ConditionalContent | Case | Collect | RepeatFor
            | RepeatForSequence | RepeatForTypedSequence | RepeatForLetterSequence | RepeatForMathSequence | Sequence
            | AddedChildren
            | SelectFromSequence | Sort
            | Shuffle | Response => ByElement,
            // A module is a group whose attributes it declares: what it
            // holds where a value is read (PLACEMENT-1.1, #5318).
            Module => ByElement,
            // Settled as a typed list before anything reads its type.
            UntypedList => ByElement,

            // A label has its text to show (REFERENCES-2.2), as a short
            // description does (#2866), and a title read as a prop of what it
            // titles (`$h.title`, REFERENCES-1.7), and an axis label read as
            // its graph's (`$g.xLabel`, #3000), and a `<displayDoenetML>` the
            // DoenetML it shows (#5594).
            Label | ShortDescription | Title | AxisLabel | DisplayDoenetML => Named(Typing::of(Content).stands_in(StandsIn::Shows {
                prop: "value",
                ty: Text,
            })),
            // An `<m>` shows its math: read where a value is, it is the
            // math of its LaTeX (#4267). Made into a text, it is the text of
            // that math (REFERENCES-2.2, #4511).
            InlineMath => {
                const INLINE_MATH: &[Converts] = &[one_way(Text)];
                Named(
                    Typing::of(Content)
                        .stands_in(StandsIn::Shows {
                            prop: "math",
                            ty: Math,
                        })
                        .converts_to(INLINE_MATH),
                )
            }
            // A `<latex>` is the math its LaTeX writes, and that math's
            // number (VALUES-2.7, #4516).
            Latex => Named(Typing::of(Content).stands_in(StandsIn::IsItsValue {
                prop: "math",
                ty: Math,
            })),
            // An `<me>` or `<md>` shows its text, the text of its math
            // (#4267).
            DisplayMath => Named(Typing::of(Content).stands_in(StandsIn::Shows {
                prop: "text",
                ty: Text,
            })),
            // A spreadsheet's place shows its text (`$s.cellB3`, ADR 0134),
            // as a table's cell does in a `<text>` (a math reads its math,
            // `math_in_math`, #4034).
            SpreadsheetPlace | Cell => Named(Typing::of(Content).stands_in(StandsIn::Shows {
                prop: "text",
                ty: Text,
            })),
            Document
            | Graph
            | P
            // A list of components is content holding them (LISTS-2.5).
            | ItemList
            | Error
            | Hint
            | Setup
            | Parts
            | LooseOption
            | StyleDefinition
            | StylePalette
            | StyleDefinitions
            | VariantControl
            | StickyGroup
            | Section
            | Ref
            | List
            | ListItem
            | MathRow
            | NumberedEquation
            | NumberedDisplayMath
            | Aside
            | SideBySide
            | Stack
            | Tabular
            | Spreadsheet
            | Row
            | Legend
            | Em
            | Alert
            | Term
            | Q
            | Sq
            | C
            | Attr
            | Span
            | Tag
            | Tagc
            | Tage
            | Ndash
            | Mdash
            | Nbsp
            | Ellipsis
            | Lq
            | Rq
            | Lsq
            | Rsq
            | Br
            | Hr
            | Div
            | Pre
            | BlockQuote
            | Ol
            | Proof
            | Solution
            | Introduction
            | Conclusion
            | Statement
            | Figure
            | Caption
            | Footnote
            | PostponeRenderContainer
            | Table
            | SbsGroup
            | Pretext
            | Article
            | Book
            | Col
            | Page
            | Cascade
            | CascadeMessage
            | Image
            | Video
            // markup-text group
            | Delete
            | Insert
            | GivenAnswer
            | Description
            | Annotations
            | Annotation
            | CellBlock
            // Placeholder text, content: its items are `<text>`s, but
            // like a repeat's they are no list's entries (ADR 0119).
            | Lorem => TypeDecl::Named(Typing::of(Content)),
            ComponentSize => value(&[Number]),

            // parsons group
            // A Parsons problem is read through its props, an object (D46);
            // its blocks are content; an `<anyOrder>` is typed from what is
            // written in it, as a `<group>`.
            Parsons => object(),
            Block => TypeDecl::Named(Typing::of(Content)),
            AnyOrder => ByElement,
            // A pretzel is read through its props, as an answer is; its
            // problems and their given answers are content; a problem's
            // box is an input's object, as a fraction input's.
            Pretzel | PretzelResponse => object(),
            PretzelArranger => ByElement,
            PretzelProblem => TypeDecl::Named(Typing::of(Content)),
            // A matching is read through its props, as an answer is; its
            // premises and responses are content, and a `<match>` holds
            // them as a group does.
            Matching => object(),
            Premise | MatchResponse => TypeDecl::Named(Typing::of(Content)),
            Match => ByElement,
            // A card sort as a matching: its cards are content, and a
            // `<pile>` holds them as a group does.
            CardSort => object(),
            Card => TypeDecl::Named(Typing::of(Content)),
            Pile => ByElement,

            // chemistry group
            // An atom and an ion have their name to show (D69 decision 1):
            // made into a text, that is what they are. An atom is made into
            // the ion of its element (the current core's adapter): an ion
            // of its atomic number.
            Atom => {
                const ATOM: &[Converts] = &[one_way(Ion)];
                Named(
                    Typing::of(Object)
                        .stands_in(StandsIn::Shows {
                            prop: "name",
                            ty: Text,
                        })
                        .converts_to(ATOM),
                )
            }
            Ion => Named(Typing::of(Object).stands_in(StandsIn::Shows {
                prop: "name",
                ty: Text,
            })),
            // A compound has its formula to show, a math (its one adapter).
            IonicCompound => Named(Typing::of(Object).stands_in(StandsIn::Shows {
                prop: "math",
                ty: Math,
            })),
            ElectronConfiguration => value(&[Math]),
            // A diagram is held as the text of its rows.
            OrbitalDiagram => value(&[Text]),
            OrbitalDiagramInput => input("value", OrbitalDiagram),

            // structure-pages group
            Paginator
            | PaginatorControls
            | FeedbackDefinition
            | ModuleAttributes => TypeDecl::Named(Typing::of(Content)),

            // regions-geometry group
            Pegboard | AttractToConstraint | ConstraintUnion | RegionHalfPlane => object(),
            RegionBetweenCurves | RegionBetweenCurveXAxis | CobwebPolyline => object(),
            // Built on `<math>`, as `<interval>` is.
            PeriodicSet => value(&[Math]),
            // Its values a list, as a `<numberList>`'s, drawn by no renderer.
            Chart => ListOf(Number),

            #[cfg(test)]
            TestValue | TestShape | TestList => object(),
        }
    }

    /// Whether an input of this type is a response of a value it records at
    /// a submission, not of a response kind ([`Self::recorded_prop`]).
    pub(crate) fn records_on_submit(self) -> bool {
        self.recorded_prop().is_some()
    }

    /// The prop an input of this type records at a submission, where it is
    /// of no response kind: a `<parsons>`'s solution order
    /// (`valueToRecordOnSubmit`, #5244), or the value of an input whose
    /// value is a set or a diagram (ANSWERS-1.2).
    pub(crate) fn recorded_prop(self) -> Option<&'static str> {
        if self.response().is_some() {
            return None;
        }
        if self.is_shown_input() && !self.is_input() {
            return self.def().default_prop;
        }
        let named = self.canonical_prop("valueToRecordOnSubmit");
        self.resolve_prop(named).is_some().then_some(named)
    }

    /// Whether the type has no value of its own and shows its equation (a
    /// `<line>`): a math read of a bare reference to one is that equation
    /// (REFERENCES-2.2).
    pub(crate) fn shows_equation(self) -> bool {
        self.def().default_prop.is_none()
            && matches!(
                self.typing().and_then(|t| t.stands_in),
                Some(StandsIn::Shows {
                    prop: "equation",
                    ..
                })
            )
    }

    /// The type's relations, for a type named by its tag.
    pub const fn typing(self) -> Option<Typing> {
        match self.type_decl() {
            TypeDecl::Named(t) => Some(t),
            _ => None,
        }
    }
}

#[path = "types.props.rs"]
mod props;
pub use props::{COMMON, COORDS_AS_MATH, MEASURES_AS_MATH, POINTS_AS_MATH, PropType};

#[path = "types.places.rs"]
mod places;
pub use places::{OVERRIDES, Place, Want};

#[path = "types.export.rs"]
mod export;
pub use export::{accepted_attributes, export, prop_names, schema};

#[cfg(test)]
#[path = "types.test.rs"]
mod tests;

/// The type of a composite whose branches may be any of `types` (ADR 0076
/// §5): the one type every branch *is a*, if there is one. A number beside
/// a math is a math; a point beside a vector is no type, though each
/// converts to the other. A latex beside texts is a text, its LaTeX
/// (CHOICES-1.5, #5615).
pub fn join(types: &[ComponentType]) -> Option<ComponentType> {
    use ComponentType as C;
    let (&first, rest) = types.split_first()?;
    supertypes(first)
        .into_iter()
        .find(|&s| rest.iter().all(|&t| is_a(t, s)))
        .or_else(|| {
            let all = types.iter().all(|&t| t == C::Latex || is_a(t, C::Text));
            (all && latex_among_texts(types)).then_some(C::Text)
        })
}

/// Whether some of `types` are a latex and some a text: one type, a text,
/// where the latex is its LaTeX and no math (CHOICES-1.5, #5615).
pub fn latex_among_texts(types: &[ComponentType]) -> bool {
    types.contains(&ComponentType::Latex) && types.iter().any(|&t| is_a(t, ComponentType::Text))
}

/// The type lists of these types join at by their items, where it is no
/// type of them all (ADR 0143, decision 1): lists of numbers beside lists
/// of maths are a list of maths, as a number beside a math is a math. None
/// unless every one is a list of numbers or of maths, one of maths.
pub fn join_lists(types: &[ComponentType]) -> Option<ComponentType> {
    use ComponentType as C;
    let items: Vec<ComponentType> = types
        .iter()
        .map(|&t| t.numeric_list_item())
        .collect::<Option<_>>()?;
    items.contains(&C::Math).then_some(C::MathList)
}

impl ComponentType {
    /// Whether a component of the type takes a child `<{tag}>` that
    /// describes it, a `<shortDescription>` or a `<title>`: what an author
    /// who writes it as an attribute is told to write.
    pub(crate) fn takes_child(self, tag: &str) -> bool {
        match tag {
            "shortDescription" => self.def().needs.is_some(),
            _ => self.prop_index(tag).is_some(),
        }
    }

    /// Whether prop `name` is a whole number (`numItems`), which no display
    /// setting rounds.
    pub(crate) fn is_whole_number_prop(self, name: &str) -> bool {
        self.prop_type(name) == Some(PropType::Is(ComponentType::Integer))
    }

    /// The item type of a list of numbers or of maths (a math, a number,
    /// an integer); none for any other type.
    /// The item type of a typed list (`TypeDecl::ListOf`).
    pub fn list_item_type(self) -> Option<ComponentType> {
        match self.type_decl() {
            TypeDecl::ListOf(i) => Some(i),
            _ => None,
        }
    }

    /// The item type of a list of numbers or of maths (a math, a number,
    /// an integer); none for any other type.
    pub fn numeric_list_item(self) -> Option<ComponentType> {
        use ComponentType as C;
        match self.type_decl() {
            TypeDecl::ListOf(i) if i == C::Math || is_a(i, C::Number) => Some(i),
            _ => None,
        }
    }
}

impl Conversion {
    /// Whether the build can make the conversion after a stand-in: a math
    /// as a number, which is the value either way, and a text as a number,
    /// which the number reads as the number the text writes (a
    /// `<textInput>`'s).
    pub fn is_built(self) -> bool {
        use ComponentType as C;
        matches!(
            (self.from, self.to),
            (
                AuthorType::Tag(C::Math | C::Text),
                AuthorType::Tag(C::Number | C::Angle)
            ) | (AuthorType::Tag(C::Text), AuthorType::Tag(C::Math))
                // A value shown as a text (REFERENCES-2.2): an input's, an angle's.
                | (
                    AuthorType::Tag(C::Math | C::Number | C::Boolean),
                    AuthorType::Tag(C::Text)
                )
        )
    }

    /// The prop of an `x` of type `x_type` that is `x` converted, where the
    /// build makes the conversion by reading one (ADR 0076, Migration step
    /// 8): a math as a number its value; a point as a vector or a math its
    /// coordinates; a vector as a point or a math its displacement; a math
    /// as a point or a vector its entries, where it holds two; a text as a
    /// number its text, which the number reads as the number it writes.
    /// `None` for one the build cannot make yet (a number shown as a
    /// text), which is refused saying so.
    pub fn built_prop(self, x_type: ComponentType) -> Option<&'static str> {
        use ComponentType as C;
        let (AuthorType::Tag(from), AuthorType::Tag(to)) = (self.from, self.to) else {
            return None;
        };
        let prop = match (from, to) {
            (C::Function, C::Math) => "formula",
            (C::InlineMath, C::Text) => "text",
            (C::Math, C::Number) => return x_type.default_prop(),
            // The text, which the number reads as the number it writes
            // (`SymKind::TextAsNumber`; REFERENCES-2.2).
            (C::Text, C::Number | C::Math) => return x_type.default_prop(),
            // A value shown as a text, as a `<text>` shows one written in it
            // (REFERENCES-2.2; a boolean as the word): the value, which the text's
            // content reads.
            (C::Math | C::Number | C::Boolean, C::Text) => return x_type.default_prop(),
            // An angle of that measure (REFERENCES-2.2): the value, which
            // the angle reads as its `radians`.
            (C::Math | C::Number | C::Text, C::Angle) => return x_type.default_prop(),
            (C::Point, C::Vector | C::Math | C::Coords) => "coords",
            (C::Vector, C::Point | C::Math | C::Coords) => "displacement",
            // Entries 1 and 2 of a math holding its entries (ADR 0064 §1),
            // which outlining checks are two.
            (C::Math, C::Point | C::Vector) => "entries",
            // A tuple as coords: its entries, which outlining checks are
            // a tuple, as a point's.
            (C::Math, C::Coords) => "entries",
            // chemistry group
            // The ion of an atom's element: its atomic number, which the
            // ion reads as its `atomicNumber`.
            (C::Atom, C::Ion) => "atomicNumber",
            _ => return None,
        };
        x_type.resolve_prop(prop).is_some().then_some(prop)
    }
}

/// What `<to extend="$x"/>` of an `x` of type `from` is (ADR 0076 §4, a
/// tag over an extend).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExtendAs {
    /// A copy of `x`, or a pair the build decides: the same type, or a
    /// type with no value to read.
    Copy,
    /// `x`'s value as the element's type: the extend of this prop of `x`.
    Prop(&'static str),
    /// A conversion REFERENCES-2.2 allows that the build cannot make yet (a text
    /// parsed as a number, a point's entries as a vector's): refused, for
    /// now, saying so.
    NotBuilt,
    /// An input made from a value it would hold (`doenet-e0062`).
    InputFromValue,
    /// No chain connects them: the form that works, if there is one.
    NotA(Option<String>),
}

/// What `<to extend="$x"/>` of an `x` of type `from` is, `referent` the
/// `$x` written.
pub fn extend_as(from: ComponentType, to: ComponentType, referent: &str) -> ExtendAs {
    // A referent boxed by an error of its own is the box's to report.
    // Every `<repeatForSequence>` is one tag, whatever its values.
    if from.same_tag_as(to) || from.plays(super::Role::Refused) {
        return ExtendAs::Copy;
    }
    // A choice input of maths and one of texts are one tag, which
    // outlining settles by its choices (#3731).
    if super::one_tag(from, to) {
        return ExtendAs::Copy;
    }
    // A tuple of a function's iterates is the math it holds
    // (functionIterates.values, #4287).
    if from == ComponentType::Tuple && AuthorType::of(to).is_some() && !to.container() {
        return match extend_as(ComponentType::Math, to, referent) {
            ExtendAs::Copy | ExtendAs::Prop(_) => ExtendAs::Prop("value"),
            not => not,
        };
    }
    let (Some(have), Some(want)) = (AuthorType::of(from), AuthorType::of(to)) else {
        return ExtendAs::Copy;
    };
    let read = |prop: Option<&'static str>| prop.map_or(ExtendAs::Copy, ExtendAs::Prop);
    // An `<integer>` of what a `<number>` can be made from is that number,
    // rounded, as `extend="$x.value"` is (#4494).
    if to == ComponentType::Integer && from != to {
        let number = extend_as(from, ComponentType::Number, referent);
        if from == ComponentType::Number {
            return read(from.default_prop());
        }
        if matches!(number, ExtendAs::Prop(_)) {
            return number;
        }
    }
    // A text of a `<latex>` is the LaTeX itself, not its math's text.
    if from == ComponentType::Latex && is_a(to, ComponentType::Text) {
        return read(Some("value"));
    }
    // An angle's measure is no tuple of coordinates and no matrix, which
    // are maths elsewhere (REFERENCES-2.2, #4515).
    if to == ComponentType::Angle && matches!(from, ComponentType::Coords | ComponentType::Matrix) {
        return ExtendAs::NotA(Some(format!(
            "An angle is made only from its measure, a math, a number or a text: to show it as it is, write ${referent}"
        )));
    }
    // A math of an atom or an ion is its symbol, its `math`, though it
    // stands in as a text elsewhere (REFERENCES-2.2, #4654).
    if to == ComponentType::Math && from.def().flags.math_in_math {
        return read(Some("math"));
    }
    // A number is no tuple of coordinates, which a coords always is
    // (#5010).
    if from == ComponentType::Coords && matches!(to, ComponentType::Number | ComponentType::Integer)
    {
        return ExtendAs::NotA(Some(format!(
            "A number is not made from coords, which are a tuple: to show them as they are, write ${referent}"
        )));
    }
    // A text is not made from coords, which are a tuple: coords are made
    // into a point, a vector, coords or a math alone (REFERENCES-2.2,
    // #5747).
    if from == ComponentType::Coords && is_a(to, ComponentType::Text) {
        return ExtendAs::NotA(None);
    }
    // A label holds a value, and is not made from one (REFERENCES-2.2).
    if to == ComponentType::Label
        && super::PropType::Is(from).value_kind().is_some()
        && !from.is_input()
    {
        return ExtendAs::NotA(Some(format!(
            "To show it in a <label>, write <label>${referent}</label>"
        )));
    }
    match fit(have, want) {
        Fit::Same => read(from.default_prop()),
        Fit::StandsIn { prop, then } if then.is_none_or(Conversion::is_built) => read(Some(prop)),
        // A point or a vector of an input's math value (REFERENCES-2.2):
        // the value, whose entries it reads as the document runs, as
        // `extend="$mi.value"` does.
        Fit::StandsIn {
            prop,
            then: Some(c),
        } if c.from == AuthorType::Tag(ComponentType::Math)
            && matches!(
                c.to,
                AuthorType::Tag(ComponentType::Point | ComponentType::Vector)
            ) =>
        {
            read(Some(prop))
        }
        Fit::Converts(c) => c
            .built_prop(from)
            .map_or(ExtendAs::NotBuilt, ExtendAs::Prop),
        Fit::StandsIn { .. } => ExtendAs::NotBuilt,
        Fit::Mismatch => {
            // An input whose value `from` would be (REFERENCES-2.2).
            let value = to.typing().and_then(|t| match t.stands_in {
                Some(StandsIn::IsItsValue { ty, .. }) => Some(ty),
                _ => None,
            });
            // (An angle stands in as its measure too, but is no input: from
            // anything but a value it is a mismatch, REFERENCES-2.2.)
            if to.response().is_some()
                && value.is_some_and(|v| fit(have, AuthorType::Tag(v)) != Fit::Mismatch)
            {
                return ExtendAs::InputFromValue;
            }
            ExtendAs::NotA(mismatch_hint(from, to, referent))
        }
    }
}

/// The form that works where a `from` is wanted as a `to` (DIAGNOSTICS-2.3, VALUES-1.4,
/// VALUES-1.4), with `$x` the reference written.
fn mismatch_hint(from: ComponentType, to: ComponentType, x: &str) -> Option<String> {
    use ComponentType as C;
    let kind = from.typing().map(|t| t.kind);
    if is_a(to, C::Boolean) {
        if is_a(from, C::Math) {
            return Some(format!("To test it, write <boolean>${x} != 0</boolean>"));
        }
        if is_a(from, C::Text) {
            return Some(format!("To test it, write <boolean>${x} = true</boolean>"));
        }
    }
    if is_a(from, C::Boolean) && (is_a(to, C::Number) || is_a(to, C::Math)) {
        return Some(format!(
            "To count it as 1 or 0, write <number convertBoolean>${x}</number>"
        ));
    }
    // A component made into what it shows, and nothing further (REFERENCES-2.2): the
    // prop that says what is meant (`<text>$line.equation</text>`).
    if let Some(StandsIn::Shows { prop, ty }) = from.typing().and_then(|t| t.stands_in) {
        return Some(format!(
            "It is made only into a <{}>, its {prop}: for its {prop} as a <{}>, write <{}>${x}.{prop}</{}>",
            ty.tag(),
            to.tag(),
            to.tag(),
            to.tag()
        ));
    }
    if kind == Some(TypeKind::Content) && is_a(to, C::Text) {
        return Some(format!("For its text, write <text extend=\"${x}.text\"/>"));
    }
    None
}

/// Whether a component of type `ty` can stand for whichever of several of
/// its type an index from a value names (`$r[$i]`, REFERENCES-1.3): its
/// props are all it shows. Content shows its children, as an input of
/// choices does.
pub(crate) fn chosen_by_index(ty: ComponentType) -> bool {
    !(ty.is_input() && ty.def().children.built())
        && ty.copyable()
        && (ty.list_entry().is_some()
            || ty.plays(crate::components::Role::MathValue)
            || ty.typing().is_some_and(|t| t.kind != TypeKind::Content))
}

/// Whether `sel` reads a list, or one of its sequences, whole: of the item
/// an index from a value names, as many as that one has.
pub(crate) fn reads_whole_list(sel: crate::components::PropSel) -> bool {
    use crate::components::{PropAt, PropSel};
    matches!(sel, PropSel::At(PropAt::List | PropAt::Sequence(_)))
}
