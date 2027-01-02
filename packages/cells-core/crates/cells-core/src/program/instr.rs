//! An instruction ([`Instr`]): an operator bound to its input cells and the
//! cell it writes. [`OpSpec`] is the operator before its inputs are bound, as
//! the build plans it; [`SymKind`] the symbolic instructions.

use crate::index::CellIdx;
use crate::program::{Op, OpSpec, TextMatch, VecOp};
use crate::sym::{Bracketed, Handle};

/// Samples a function curve owns: `Sample` writes this many y-values over
/// evenly spaced x-values from the graph's `xmin` to `xmax`.
pub const SAMPLES: usize = 200;

/// Where sample `i` of a curve sampled from `lo` to `hi` is: evenly
/// spaced, the last at `hi` itself, never a rounding past it (an end of a
/// domain).
pub fn sample_at(lo: f64, hi: f64, i: usize) -> f64 {
    if i + 1 == SAMPLES {
        hi
    } else {
        lo + (hi - lo) / (SAMPLES - 1) as f64 * i as f64
    }
}
const _: () = assert!(
    SAMPLES <= u8::MAX as usize,
    "`Op::Sym` keeps its outputs in a byte"
);

/// How a math reads a text in it, by its own settings
/// ([`SymKind::TextAsMathIn`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct TextRead {
    /// As LaTeX, not text.
    pub latex: bool,
    /// `splitSymbols="false"`: a word is one symbol.
    pub no_split: bool,
    /// `parseScientificNotation`.
    pub scientific: bool,
    /// `functionSymbols`, a string of them with spaces between; none
    /// where the math writes none.
    pub functions: Option<crate::dast::StrId>,
}

impl TextRead {
    /// Whether it reads as a math of no settings does, but for LaTeX.
    pub fn is_plain(&self) -> bool {
        !self.no_split && !self.scientific && self.functions.is_none()
    }
}

/// A symbolic instruction: it calls the document's symbolic engine. Inputs are
/// cells holding numbers or expression handles; every input is in
/// [`Program::operands`](crate::program::Program::operands). Each one keeps the input values it last ran on and its
/// outputs, and reruns only when an input changed.
///
/// A new kind gets a test tag of its own in `arity::tag` (the next free
/// one, raising `N_TAGS`) and an entry in `arity::every`. When two branches
/// each took the same tag, give one the next free tag at merge time:
/// `every_operator_has_its_own_tag` names a tag taken twice.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SymKind {
    /// The template with each cell leaf replaced by its cell's value (a number,
    /// or the expression a math cell holds), then `post`. Inputs are the
    /// template's leaf cells; `template` is an engine expression whose leaves
    /// are those cells.
    Instantiate {
        /// The engine expression whose leaves are the input cells.
        template: Handle,
        /// What to do to the result.
        post: Post,
    },
    /// A lowered math's expression, shown while its value is missing (ADR
    /// 0046): with input 0, the value, missing, the template instantiated
    /// as [`SymKind::Instantiate`] does (its leaves are inputs 1 on), so a
    /// missing operand shows as the blank in it (`＿ + 1`); otherwise NaN,
    /// the numeric math's expression (ADR 0005), at the cost of one check.
    /// Its cell keeps its port's type, a number: the handle is for the
    /// math's display alone, which reads it only while the value is
    /// missing.
    InstantiateBlank {
        /// The engine expression whose leaves are inputs 1 on.
        template: Handle,
        /// What to do to the result.
        post: Post,
    },
    /// The expression in input 0 as a number; NaN with free symbols.
    Evaluate,
    /// A coordinate read from a math (#3441): the expression in input 0
    /// as a number, as [`SymKind::Evaluate`] gives it, but an expression
    /// that gives no number is the symbolic number that shows it, a
    /// point's `q` read from an input. A request writes its number as the
    /// expression, as `Evaluate`'s does. A plan names beside it the value
    /// the coordinate is where it holds no math (a numeric math), which
    /// the build reads instead.
    Coordinate,
    /// An entry of a math's tuple (`$m.x`), the expression in input 0, as a
    /// number: as [`SymKind::Coordinate`], but as written, not simplified
    /// (math.content), with that math beside its number (ADR 0141).
    EntryNumber,
    /// Input 0 with `x` set to input 1.
    EvalAt,
    /// d/dx of input 0.
    Derivative,
    /// 1 if inputs 0 and 1 are mathematically equal (by sampling), else 0.
    Equals,
    /// 1 if inputs 0 and 1 are the same expression as written, else 0.
    EqualsSyntax,
    /// Input 0 at `SAMPLES` evenly spaced x from input 1 to input 2.
    Sample,
    /// `Program::tapes[tape]` at `SAMPLES` evenly spaced x from input 0 to
    /// input 1; inputs 2.. are the tape's parameter cells. What `Sample`
    /// becomes when the expression's shape is constant at build time.
    SampleTape {
        /// The compiled curve it runs.
        tape: TapeIdx,
    },
    /// Input 0, an expression in `x`, with its values held between inputs 1
    /// and 2 (`<clampFunction>`): an expression again. In the variable input
    /// 3 is, a math cell, where an ODE system's solution is read in it
    /// (`sym::applied`): the missing value where it is only shown.
    ClampFunction,
    /// Input 0, an expression in `x`, with its values wrapped periodically
    /// into the range from input 1 to input 2 (`<wrapFunctionPeriodic>`): an
    /// expression again, in input 3 as [`Self::ClampFunction`]'s.
    WrapFunctionPeriodic,
    /// `a x² + b x + c` (inputs 0 to 2) at `SAMPLES` evenly spaced x from
    /// input 3 to input 4: a `<parabola>`'s curve. Numeric, but a run of
    /// `SAMPLES` outputs, more than a vector instruction holds.
    SampleQuadratic,
    /// The text of each of `n` inputs, joined with `, `, interned (ADR
    /// 0053): a text reading a sequence (`<text>$tl</text>`, ADR 0041
    /// decision 5) or a value's text (`n` 1). An input reads as its kind
    /// in `kinds` (two bits each, `program::texts`): a string as it is, a
    /// number as it is shown (`true` or `false` when `booleans`), an
    /// expression as the engine prints it, the missing value as `＿`. No
    /// input is the missing value. A string id; it makes the one string a
    /// tick may make.
    Join {
        /// How many inputs.
        n: u8,
        /// What each input holds, filled in when it is bound.
        kinds: u128,
        /// Whether the numbers are booleans.
        booleans: bool,
        /// Whether a text is written back, each input its item: a `<text>`
        /// whose whole content is one list (text.change). All of the items
        /// or none; a text of another count writes nothing.
        writes: bool,
    },
    /// The text of each of `n` inputs, as `Join` writes each, joined with
    /// `sep` (ADR 0058): a section's full number ("2.1") and its automatic
    /// title ("Section 2.1"), which a count that changes in a tick changes.
    /// A string id; it makes a string as a join does.
    JoinWith {
        /// How many inputs.
        n: u8,
        /// What each input holds, filled in when it is bound.
        kinds: u128,
        /// What goes between two inputs' texts.
        sep: crate::program::texts::Sep,
    },
    /// The order of `n` inputs, as `<sort>` compares them (ADR 0041
    /// decision 7, LISTS-2.5): output `k` the 1-based position of the
    /// input that comes `k`-th. With a text among them, every one by its
    /// text (a number as JavaScript writes it, an expression as the
    /// engine prints it); else those with a numerical value first, by
    /// value, a NaN number after them, then the expressions with none, by
    /// their text. Blanks come after every value. Equal inputs keep
    /// their order. `kinds` as for `Join`.
    Order {
        /// How many inputs, and outputs.
        n: u8,
        /// What each input holds, filled in when it is bound.
        kinds: u128,
    },
    /// How many of `n` values equal each of `k` categories, as the
    /// current core's `<tally>` compares them (ADR 0078): inputs the
    /// values, then the categories; output `j` how many values equal
    /// category `j`. A number or an expression that evaluates to one
    /// compares by value with another, anything else by its text (a
    /// number as JavaScript writes it, an expression as the engine prints
    /// it, NaN among them); a blank equals nothing. `kinds` as for `Join`.
    Tally {
        /// How many values.
        n: u8,
        /// How many categories, and outputs.
        k: u8,
        /// What each input holds, filled in when it is bound.
        kinds: u128,
    },
    /// The distinct values among `n`, in order, and how many of the `n`
    /// equal each, as the current core's `<tally>` with no declared
    /// categories counts them (ADR 0086): output 0 how many distinct
    /// values there are (the live length), then `n` outputs, the 1-based
    /// position of the first input equal to the `k`-th distinct value,
    /// then `n`, how many inputs equal it; both the missing value past the
    /// live length. Values are equal as [`SymKind::Tally`]'s are, and one
    /// that is no number by kind is no value; they are ordered by value
    /// when every one is a number, else by text, as [`SymKind::Order`]
    /// orders them. `kinds` as for `Join`.
    TallyDistinct {
        /// How many values.
        n: u8,
        /// What each input holds, filled in when it is bound.
        kinds: u128,
    },
    /// `n` numbers with `lists` lists among them, each of so many live
    /// items: inputs 2k and 2k + 1 are where list k's items start (from
    /// 0) and how many are live, of the `cap` it has places for; the numbers come after those. Its outputs are the numbers
    /// with each list's items past its live ones taken out, then the
    /// missing value; every one the missing value where a count is none.
    PackLists {
        /// How many numbers.
        n: u8,
        /// How many lists are among them.
        lists: u8,
        /// How many places each list has.
        cap: u8,
    },
    // Functions of one variable with domains (ADR 0049). A function is
    // given as its domain and its pieces: `D` is four cells, an
    // interval's lower and upper endpoints and whether each is closed
    // (1) or open (0); a piece is six, its expression, the variable it is
    // in (a math cell holding a symbol) and its own domain. Its value at
    // `x` is the first piece whose domain holds `x`, evaluated there, and
    // a blank outside `D` or where no piece does ([`in_domain`]). An endpoint of `D` that
    // is no number is no bound; a piece with one is left out, as the
    // current core's `<function>` and `<piecewiseFunction>` read them. A
    // `<function>` is one piece on the whole line, its domain `D`.
    /// Input 1.. a function (`D`, then pieces) at input 0.
    EvalFunction,
    /// [`Self::EvalFunction`] as an iterate, whose input is the iterate
    /// before: the missing value where the function isn't defined at that
    /// number, no piece holding it or there being none, and NaN only where
    /// it is and gives no number, as with a symbol left in it (#5841).
    EvalIterate,
    /// Inputs 6.. a function (`D`, then pieces): the parameter of its
    /// graph's point nearest (input 0, input 1), distances measured in the
    /// scales of inputs 2 and 3, over the range from input 4 to input 5
    /// widened by a tenth of its width at each end, NaN for none. Its
    /// graph is drawn `x = f(y)` when `flipped`.
    NearestAlong {
        /// Whether its parameter is the second coordinate.
        flipped: bool,
    },
    /// Where a point asked at (input 0, input 1) is put on the graph of the
    /// function inputs 6.. give (`D`, then pieces), its x and y: over the
    /// one asked, held in the domain, where the function has a value there,
    /// else the graph's point nearest it, read as [`Self::NearestAlong`]
    /// reads inputs 2 to 5, else where it was asked to be. A request writes
    /// the point asked.
    OnFunction {
        /// Whether its parameter is the second coordinate.
        flipped: bool,
    },
    /// The point of a parametric curve nearest (input 0, input 1),
    /// distances measured in the scales of inputs 2 and 3, its parameter
    /// from input 4 to input 5: its x and y. Inputs 6.. are its two
    /// coordinates' functions (`D`, then one piece, each). Where it has no
    /// point there, where it was asked to be.
    NearestOnCurve,
    /// The point of a `<curve>`'s Bézier spline nearest (input 0, input
    /// 1), distances measured in the scales of inputs 2 and 3, its
    /// parameter from input 4 to input 5: its x and y. Inputs 6.. are the
    /// spline as [`Self::SampleBezier`] with `ends` reads it.
    NearestOnSpline {
        /// The uniform spline instead of the centripetal one.
        uniform: bool,
    },
    /// Inputs 2.. a function (`D`, then pieces) at `SAMPLES` evenly spaced
    /// x from input 0 to input 1: its curve.
    SampleFunction,
    /// d/dv of input 0, where input 1 is a math cell holding the symbol
    /// `v`: a derivative in a function's own variable.
    DerivativeBy,
    /// An evaluation as a function's formula reads it (`$$h(x)+1`): the
    /// function inputs 3.. give (`D`, then one piece) applied to the math
    /// in input 2: its value where that is a number, else a marker of it
    /// (`sym::applied`). Input 0, its expression, where it is symbolic
    /// (input 1 is 1) and has one, unless a domain has an end. A math cell.
    Applied,
    /// An evaluation of a function of several variables as a function's
    /// formula reads it: input 0, its expression at the `k` math cells
    /// from input 2 on, the blank where one that is a number is outside
    /// its domain, and a marker of each that is none yet (`sym::applied`);
    /// input 1 holds the domains ([`Self::Domains`]). A math cell.
    Within {
        /// How many inputs the function takes.
        k: u8,
    },
    /// Input 0, a formula that applies functions (`sym::applied`), as it
    /// shows: the blank where one has no formula. A math cell.
    Unapplied,
    /// A `<curve>`'s Bézier spline's analysis, its inputs
    /// [`SymKind::SampleBezier`]'s: the list of points where coordinate
    /// `kind`'s derivative is 0 (`xCriticalPoints` for 0,
    /// `yCriticalPoints` for 1), or where the curvature changes sign
    /// (`curvatureChangePoints`, 2), as the current core finds them, a
    /// math cell.
    BezierPoints {
        /// 0 for x, 1 for y, 2 for curvature.
        kind: u8,
        /// The uniform spline instead of the centripetal one.
        uniform: bool,
    },
    /// Coordinate `coord` of a `<curve>`'s Bézier spline through `n`
    /// points (ADR 0049) at `SAMPLES` evenly spaced parameters from 0 to
    /// `n - 1`: input 0 is the spline's tension, then [`BEZIER_POINT_CELLS`]
    /// per point, its coordinates, its two control vectors (toward the
    /// previous point and toward the next) and how they are given
    /// ([`bezier_controls`](crate::program::bezier_controls)). Numeric, but
    /// a run of `SAMPLES` outputs.
    ///
    /// With `ends`, the inputs end with whether it extrapolates backward,
    /// whether forward, and the graph's `xmin`, `xmax`, `ymin` and `ymax`
    /// (missing outside a graph); the parameters run from `-(n - 1)` when
    /// it extrapolates backward to `2(n - 1)` when forward, past each end
    /// the current core's line or parabola ([`SymKind::BezierEnds`]).
    SampleBezier {
        /// 0 for x, 1 for y.
        coord: u8,
        /// The uniform spline instead of the centripetal one.
        uniform: bool,
        /// Whether it may extrapolate past an end.
        ends: bool,
    },
    /// How a `<curve>`'s Bézier spline is extrapolated past its first
    /// point (`forward` false) or its last: 1 not at all, 2 as a line, 3
    /// as a parabola opening vertically, 4 horizontally, the current
    /// core's `extrapolateBackwardMode` and `extrapolateForwardMode`
    /// (`""`, `line`, `parabolaVertical`, `parabolaHorizontal`). Inputs
    /// as [`SymKind::SampleBezier`]'s with `ends`.
    BezierEnds {
        /// Past its last point.
        forward: bool,
        /// The uniform spline instead of the centripetal one.
        uniform: bool,
    },
    /// Part `part` of the subset of the reals input 0 names, in the
    /// variable input 1 holds (`x` when it holds none), written as
    /// intervals or as inequalities (`<subsetOfReals>`). The inverse of
    /// its `Value` writes the desired subset to input 0, as it would be
    /// written.
    Subset {
        /// Which part.
        part: crate::sym::SubsetPart,
        /// As inequalities in the variable.
        inequalities: bool,
    },
    /// How equal inputs 0 and 1 are, from 0 to 1, as `opts` compares them
    /// (an answer's `matchPartial`, `unorderedCompare`,
    /// `matchByExactPositions`; ADR 0041, decision 7): 1 when equal, a
    /// fraction only with `partial`.
    Compare {
        /// How they compare.
        opts: crate::sym::CompareOpts,
    },
    /// 1 when input 0 stands in relation `rel` to input 1 (`∈`, `∋`, `⊂`,
    /// `⊃`), sets compared as ANSWERS-1.6 says; 0 otherwise, also with a blank or
    /// a non-math input.
    SetRelation {
        /// Which relation.
        rel: crate::sym::SetRel,
        /// Which inputs name a list (bit 0 input 0, bit 1 input 1): the
        /// set of its entries, one of one entry included (boolean.lists).
        lists: u8,
        /// How elements compare (`caseInsensitiveMatch` and the rest, #3535).
        opts: crate::sym::CompareOpts,
    },
    /// The position (from 1) an index operator finds among `n` inputs
    /// compared as text (ADR 0053, ADR 0108): a value's text as
    /// [`SymKind::Order`] reads it, a missing input no value. `find`
    /// says what it looks for; one that looks for a target has it as
    /// input 0, the values after. 0 when there is none.
    TextFind {
        /// How many inputs.
        n: u8,
        /// What each input holds, filled in when it is bound.
        kinds: u128,
        /// What it looks for.
        find: crate::program::TextFind,
    },
    // regions-geometry group
    /// A `<periodicSet>`'s value from its offsets (input 0: a list, or one
    /// value), period (input 1) and least and greatest index (inputs 2 and
    /// 3, numbers): the engine's `discrete_infinite_set`
    /// ([`crate::sym::Engine::periodic_set`]), then 1 when two offsets
    /// differ by a multiple of the period, then its `asList` over the
    /// indices from input 4 to input 5 ([`crate::sym::Engine::periodic_list`]).
    /// Inputs 0 and 1 may be numbers or math cells. No inverse.
    PeriodicSet {
        /// What each input holds, filled in when it is bound.
        kinds: u128,
    },
    /// 1 when input 0 is wholly blank (`isblank()`, VALUES-2.5):
    /// the blank, missing or NaN, or an expression that is the blank
    /// itself; 0 for anything else, `x + ＿` included. Never blank.
    IsBlank {
        /// Whether a matrix of blanks alone is blank too: a matrix input
        /// submitted as it was, which is no response (#5825).
        matrix: bool,
    },
    /// Input 0, unless it is wholly blank, then input 1: a math's
    /// `valueOnBlank` (VALUES-2.5). Input 2 is 1 when input 0 is one
    /// reference to a math, whose NaN is the blank.
    MathOnBlank,
    /// Entry `k` (input 1) of the value input 0 holds, inside the math
    /// handle (ADR 0041, decision 2: a dynamic sequence with no cap): a
    /// list's, tuple's or vector's entry, a scalar's one entry its own;
    /// the missing value for an index that is no integer from 1 to the
    /// count. Its inverse writes input 0 with that entry replaced, its
    /// head kept.
    Entry,
    /// Entry `k` (input 1) of the value input 0 holds, as an author's
    /// index reads it (`$x[1]`, NAMES-1.3): [`SymKind::Entry`], but a
    /// scalar has no entries, so every index into one is the missing value
    /// and a write through it is dropped (ADR 0041, amended).
    EntryInside {
        /// Read by a coordinate's name (`$m.x`), which only a tuple or a
        /// vector has, not a matrix (LISTS-1.3, #3241).
        coordinate: bool,
    },
    /// Coordinate `k` (input 1) of the value input 0 holds, read as a
    /// point: [`SymKind::Entry`], but an array, a set or an interval isn't
    /// coordinates (LISTS-2.9), so it gives the missing value and takes no
    /// write (#3371).
    CoordEntry {
        /// Whether it is a shape's point, so that a number is none and gives
        /// the missing value, as one written is a blank
        /// (polygon.vertex-not-a-point, #5965): not a `<point>`'s, which has
        /// one coordinate then.
        point: bool,
    },
    /// How many coordinates the value input 0 holds gives a point:
    /// [`SymKind::Count`], but 1, the blank, of a value that isn't
    /// coordinates.
    CoordCount,
    /// Term `k` (input 0) of a math sequence from input 1 by input 2 (a
    /// `<sequence type="math">` whose length follows a value): `from +
    /// (k - 1) step`, expanded and simplified as a sequence counted when
    /// compiled is; the missing value for a `k` that is no whole number
    /// from 1. One-way.
    SequenceTerm,
    /// A math sequence's terms ([`SymKind::SequenceTerm`]) less those equal
    /// to an exclude (a `<sequence type="math">` whose `exclude` reads a
    /// value, #3799), as a sequence counted when compiled leaves them out.
    /// With `count`, inputs `length`, `from`, `step` and `n_exclude`
    /// values; output how many of the `length` terms are left, a number.
    /// Without, input `k` first, then the same; output the `k`-th term
    /// left, the missing value past them. A missing exclude leaves nothing
    /// out. One-way.
    SequenceTermsLeft {
        /// How many excluded values follow `step`.
        n_exclude: u8,
        /// Whether it counts the terms left, else gives one.
        count: bool,
    },
    /// How many entries the value input 0 holds (`numDimensions`): a
    /// list's, tuple's or vector's, 1 for a scalar, a number (no handle)
    /// or the blank expression.
    Count,
    /// The local minima, the global minimum and the infimum of a function
    /// of one variable (input 0 its `xscale`, then its domain and pieces as
    /// [`SymKind::EvalFunction`] reads them), or its maxima, maximum and
    /// supremum when `max` (ADR 0061): the tuple of a list of points `(x,
    /// f(x))` and two points, each the empty list when there is none, as
    /// the current core's `utils/extrema.js` searches. A `piecewise` one's
    /// pieces are searched each on what of the domain is theirs.
    Extrema {
        /// The maxima.
        max: bool,
        /// What the pieces are.
        of: crate::sym::extrema::Pieces,
    },
    /// The points of the lists in inputs 0 and 1 in order of their
    /// locations: a function's minima and maxima as its extrema (ADR 0061).
    MergeExtrema,
    /// The pieces of the spline through `n` given points (ADR 0061): input
    /// 0 the `xscale`, 1 the `yscale`, 2 the variable's math cell, then
    /// [`INTERPOLATE_POINT_CELLS`] per point (its kind and which of its
    /// coordinates and slope are given, then its `x`, `y` and slope).
    /// Writes the pieces as one value (a list of tuples, for a reader),
    /// then five cells per piece: its expression and its domain, the rest
    /// left out.
    Interpolate {
        /// How many points are given.
        n: u8,
        /// How many pieces it has cells for.
        pieces: u8,
    },
    // A matrix input's grid (ADR 0045, ADR 0041 decision 8).
    /// The matrix of input 0 rows by input 1 columns whose entries, by
    /// row, are inputs 2.. (a math cell each, NaN the blank): a matrix
    /// input's value, made by the build over the boxes it stamped. The
    /// blank expression when they do not fill it.
    Grid,
    /// How many rows (or, with `cols`, columns) input 0 has, read as a
    /// matrix input reads a value: a matrix's, a tuple's or vector's as a
    /// column, a transposed one's as a row, else 1 by 1. Its inverse
    /// writes input 0 resized ([`Engine::resize_matrix`](crate::sym::Engine::resize_matrix));
    /// with `remembers`, input 1 is the largest grid the value has had
    /// (a bound matrix input's, ADR 0094): an entry the resize adds is
    /// its entry there, and the inverse writes it too, the value merged
    /// over it ([`Engine::remember_grid`](crate::sym::Engine::remember_grid)),
    /// and input 2 is what an entry it adds holds where the grid has none
    /// (its `defaultEntry`, or missing; #5249).
    MatrixSize {
        /// Columns rather than rows.
        cols: bool,
        /// Input 1 is the largest grid, which a resize fills from.
        remembers: bool,
    },
    /// The anchor `(x, y)` of row `k` (input 1) a sort or a shuffle makes,
    /// from the list of anchors input 0 holds (its private `rowAnchors`,
    /// #4378), `(0, 0)` where it holds none: two outputs. Its inverse
    /// writes input 0 with that row's anchor set, the list grown to hold it.
    RowAnchor,
    /// The numerator (or, with `den`, the denominator) of the value input
    /// 0 holds, as a bound `<fractionInput>`'s box shows it
    /// ([`Engine::fraction_part`](crate::sym::Engine::fraction_part)).
    /// Its inverse writes input 0 with that part replaced.
    FractionPart {
        /// The denominator rather than the numerator.
        den: bool,
    },
    /// The fraction input 0 over input 1, two math cells, as a
    /// `<fractionInput>`'s value is: the blank while both are
    /// ([`Engine::fraction_of_parts`](crate::sym::Engine::fraction_of_parts)).
    /// Its inverse writes each the numerator and the denominator of what
    /// is asked, as its boxes split it (#4905).
    FractionOf,
    // A list over a math value (ADR 0063).
    /// Entry `k` (input 1) of the value input 0 holds, read as a list's
    /// entries: a list's item, else the value itself as entry 1 (a tuple
    /// is one point, one math); the missing value for an index that is no
    /// integer from 1 to the count. Its inverse writes input 0 with that
    /// entry replaced.
    ListItem,
    /// How many entries the value input 0 holds, read as a list's: a
    /// list's items, else 1; 0 for the missing value.
    ListCount,
    /// What a chart's drawing chooses from its data (#2960), as the
    /// current core's: input 0 its values, as a list (a number alone one
    /// value); for a histogram's bins input 1 what `bins` lists, the
    /// missing value for none. A list of numbers.
    ChartData {
        /// Which list it is.
        datum: ChartDatum,
    },
    /// One bound of a chart's axes as its drawing chooses them (#2960),
    /// as the current core's `xMin`, `yMin`, `xMax` or `yMax`: inputs the
    /// four bounds written (NaN for none), what `bins` lists (the missing
    /// value for none), then each series' values and its `x`, as lists,
    /// the missing value for a series that writes no `x`. The missing value
    /// where it has none ([`crate::program::chart_scale::bounds`]).
    ChartBound {
        /// How it is drawn.
        kind: crate::program::chart_scale::ChartKind,
        /// Which bound: 0 `xMin`, 1 `yMin`, 2 `xMax`, 3 `yMax`.
        which: u8,
    },
    /// Whether a series of a chart has something drawn for a legend to name,
    /// 1 or 0, from the inputs of [`SymKind::ChartBound`]
    /// ([`crate::program::chart_scale::series_seen`]).
    ChartSeriesSeen {
        /// How it is drawn.
        kind: crate::program::chart_scale::ChartKind,
        /// Which series, from 0.
        series: u16,
    },
    /// The value input 0 holds, read as a list's, its first `max` items
    /// where it has more: a list with `maxNumber` over a value (ACTIONS-1.4).
    /// Its inverse writes a value of at most `max` entries to input 0,
    /// and drops one of more, so the edit snaps back.
    ListAtMost {
        /// How many items it keeps; `u32::MAX` for no limit.
        max: u32,
        /// Whether it is a list of numbers': each item is evaluated (`1+1`
        /// is 2), and its inverse drops a value with an entry that is no
        /// number too (INTERACTION-1.1).
        numbers: bool,
    },
    /// The point the math input 0 holds with as many coordinates, 2 or 3,
    /// as input 1 says, each evaluated: a vertex of a shape in space, 0
    /// for a third it hasn't (ADR 0137). Its inverse writes input 0 the
    /// coordinates that change, of those it has.
    PointInSpace,
    /// A line's equation from its two points, inputs 0 to 3 (`x1`, `y1`,
    /// `x2`, `y2`), in the variables the math cells inputs 4 and 5 hold
    /// (REFERENCES-2.2): `0 = a x + b y + c`, as the current core writes it, the
    /// blank where the points are not two. One-way. With `coeffs`, a line
    /// given by an equation: the equation as written, input 5, while its
    /// coefficients, inputs 0 to 2 (`a`, `b`, `c`), are those it was
    /// written with, inputs 6 to 8; else, once a drag moved it,
    /// `0 = a x + b y + c` in the variables inputs 3 and 4, as the
    /// current core's line writes its equation back.
    LineEquation {
        /// From its coefficients and its equation as written, not its
        /// two points.
        coeffs: bool,
    },
    /// What a line through two points, inputs 0 to 3, has where a
    /// coordinate is a symbolic number, as math (ADR 0139): `(b - d)/(a - c)`
    /// of `(a,b)` and `(c,d)`. The missing value where a coordinate is, or
    /// where every one is a number, whose arithmetic says it. One-way.
    LineMath {
        /// Which of them.
        of: crate::sym::LineMath,
        /// Of a line from its coefficients, inputs 0 to 2, not its two
        /// points (`y = m x + b`, #4066).
        coeffs: bool,
    },
    /// `vy = m vx + k` of a slope `m` (input 0) and an intercept `k`
    /// (input 1) in the variables inputs 2 and 3, as the current core's
    /// best-fit line writes its equation; blank where either is no
    /// number. One-way.
    SlopeIntercept,
    /// The list of the 1-based places of the bits set in input 0, a
    /// whole number (bit 0 is place 1): a `<matching>` premise's matched
    /// responses, held as a mask, as the current core's list of their
    /// indices; the empty list for 0, the missing value, or no whole
    /// number. One-way.
    MaskList,
    /// The number in input 0 as an expression: what a choice's stand-in
    /// for a math reads from a case whose math is lowered, or a number
    /// (ADR 0076 §5), so a math leaf reading it has the number; the
    /// missing value stays missing; a sort's number operand among maths
    /// (#3859). Its inverse writes the number the expression written
    /// evaluates to, and drops one that evaluates to none, when `writes`.
    NumberAsMath {
        /// Whether a request writes its number; a number read as math
        /// elsewhere is one-way.
        writes: bool,
        /// Whether the number may be a symbolic one (ADR 0139), shown as
        /// its math and written one where the math asked is no number: a
        /// point's coordinate bound to a math input (#3441).
        symbolic: bool,
    },
    /// Inputs (value, written, expression): a math the build lowers to
    /// numbers, as math: its text as written (`3 + 1`, `2/4`), the first of
    /// `written` and `expression` that is math, while that evaluates to its
    /// value; else its value, as [`SymKind::NumberAsMath`] has it
    /// (math.content, VALUES-1.1). A request writes its value as that one
    /// that `writes` does, `symbolic` as there.
    NumberAsWritten {
        /// Whether the value may be a symbolic number, as there.
        symbolic: bool,
    },
    /// Inputs (expression, value): a math's value as a number, as math
    /// (`$m.number`, #3646): a real number, `a + b i` for a complex one,
    /// NaN where it has none; a math lowered to numbers its value.
    MathNumber,
    /// Inputs (written, expression, value): a math as written, what a
    /// comparison as written reads (`symbolicEquality`, #3471): its text
    /// as written where it is lowered to numbers (`-$n` as `-(-5)`), else
    /// its expression, else its value as a number.
    AsWritten,
    /// Inputs (expression, value, written): whether a math is a number as it
    /// stands (`isNumber`), or, `numeric`, whether it evaluates to a real
    /// number (`isNumeric`; #3646), 1 or 0. One lowered to numbers is a
    /// number as it stands only where it has no text of its own (`2^2` is
    /// none, VALUES-2.9); a type with no `written` gives its expression
    /// again.
    MathIs {
        /// `isNumeric`, not `isNumber`.
        numeric: bool,
    },
    /// Whether a math is `true`, 1 or 0; missing where there is none (an
    /// entry of a subset's `pointsClosed`, #5470).
    IsTrue,
    // A text answer (ADR 0067).
    /// 1 when the texts of inputs 0 and 1 (string ids) match, as `matching`
    /// says, else 0. Reads the strings and makes none. Two ids are never
    /// compared as numbers: a typed text is not interned, so equal texts may
    /// have different ids (`program::Typed`).
    TextEquals {
        /// Compare without regard to case.
        case_insensitive: bool,
        /// What makes the two match.
        matching: TextMatch,
        /// In a condition, whether a text holding a blank (`＿`) may equal
        /// another: it equals nothing, itself included, unless a condition
        /// matches blanks (VALUES-2.4, #4486).
        blanks: bool,
    },
    /// A presentation setting written as a text (ADR 0089): of the `n`
    /// pairs after input 1, the second text of the first pair whose first
    /// is the text of input 0 trimmed and lower-cased, else input 1 (the
    /// default), as the current core reads an attribute with valid values
    /// (`toLowerCase`, an invalid one its default). Every input is a
    /// string id; a missing or NaN input 0 reads as the empty text. Reads
    /// the strings and makes none.
    TextChoice {
        /// How many (written, value) pairs follow the default.
        n: u8,
    },
    /// Input 0 a size written as a text, input 1 the default, both string
    /// ids: input 0 in its normal form
    /// ([`crate::program::text_ops::normal_size`]), else the default, as
    /// a size written with a reference is read (textInput.size). A
    /// percentage is read only where `percent`. Makes its string.
    SizeText {
        /// Whether a percentage is a share of something here.
        percent: bool,
    },
    /// A length written as text (`300px`, `50%`, `3em`): input 0 a string
    /// id, its size and whether it is absolute (1, in pixels) or not (0,
    /// in percent), as an attribute's length is read
    /// ([`crate::components::Length::parse`]); NaN for both where it is no
    /// length (a `<componentSize>`, CORE-REQUESTS row 212). Reads the
    /// string and makes none.
    ParseLength,
    /// A side-by-side's layout for `n` panels (ATTRIBUTES-1.3, #3010):
    /// inputs 0 to 4 the texts it writes for `widths`, `width`,
    /// `margins`, `vAligns` and `vAlign`, 5 to 9 its `<sbsGroup>`'s, each
    /// a string id, or the missing value where not written, and 10 how many
    /// of the panels there are now (#5554), each past it missing. Writes each
    /// panel's width, the two margins and the gap, in percent of the row,
    /// then each panel's alignment as its place, from 1, among `middle`,
    /// `top` and `bottom` (`table_layout::panel_layout`), as the view
    /// resolves a layout written as literal text. Reads the strings and
    /// makes none.
    PanelLayout {
        /// How many panels, at most.
        n: u8,
    },
    /// A tabular's layout setting where one is written with a reference
    /// (ATTRIBUTES-1.2, #4032): every input is a string id, or the
    /// missing value where not written; what it reads of them, and by
    /// which rules, is `TableRead`'s. A text it reads is made.
    TableSetting(crate::components::containers::table_layout::TableRead),
    /// The place, from 1, of the first of the `n` texts after input 0
    /// that is the text of input 0, letter case and the spaces around
    /// each ignored, else 0: the choice a choice input bound to a text
    /// shows chosen (choiceInput.bind, #3695). Every input is a string
    /// id; a missing one reads as the empty text, which names no place.
    /// Reads the strings and makes none. The inverse writes the text at
    /// the place asked to input 0; a place naming no text is refused.
    TextPlace {
        /// How many texts follow input 0.
        n: u8,
    },
    /// The text of the `n` texts after inputs 0 and 1 at the place input
    /// 0 names, from 1, input 1 where it names none (the empty text, or
    /// the missing value): a choice input's selected value, its choices'
    /// texts by its selected index (#3695). The texts are string ids. The
    /// inverse writes the place of the text asked, as
    /// [`TextPlace`](Self::TextPlace) finds it, to input 0; a text naming
    /// none is refused.
    PlaceText {
        /// How many texts follow input 0.
        n: u8,
    },
    /// The math of the `n` maths after inputs 0 and 1 at the place input
    /// 0 names, from 1, input 1 where it names none (the missing value):
    /// a choice input of math choices' selected value, its choices' maths
    /// by its selected index (#3731). The maths are handles. The inverse
    /// writes to input 0 the place of the first math equal to the one
    /// asked, as `equals` compares them (the current core's
    /// `ChoiceInput.js`); a math equal to none is refused.
    PlaceMath {
        /// How many maths follow input 1.
        n: u8,
    },
    /// Which of the `n` texts after input 0 an item of the text of input
    /// 0, split at its commas, names, letter case and the spaces around
    /// each ignored: bit `i` of the number is set when the text `i + 1`
    /// is named. The choices a `selectMultiple` choice input bound to a
    /// text shows chosen (choiceInput.bind). Every input is a string id;
    /// a missing one reads as the empty text, which names none. Reads the
    /// strings and makes none. The inverse writes to input 0 the texts
    /// whose bits are set, in the order shown, joined by `, ` (it makes
    /// that string); a number that is no set of the places is refused.
    /// The order shown is the texts', or, `ordered`, that of `n` more
    /// inputs: the place from 1 of the text shown first, second, ….
    TextItemsNamed {
        /// How many texts follow input 0.
        n: u8,
        /// Whether the order shown is given, else as listed.
        ordered: bool,
        /// Whether input 0 is what another choice input has chosen
        /// ([`TextsRanked`](Self::TextsRanked)): none of them is written as
        /// the missing value, which clears that one, where an empty text
        /// names none of its choices and is refused.
        chosen: bool,
    },
    /// The texts chosen, joined by `, `: of `n` ranks, then the `n` texts
    /// they rank (then, `ordered`, the place from 1 of the text shown
    /// first, second, …: a shuffle's), those whose rank is set (above 0), in the order of their
    /// ranks: a `selectMultiple` choice input's response, and what a text
    /// input bound to it edits (choiceInput.write, #3695). The texts are
    /// string ids; it makes a string as a join does. The inverse writes
    /// every rank: from 1, in order, to each text an item of the text asked
    /// names, as [`TextItemsNamed`](Self::TextItemsNamed) finds them, in the
    /// order shown, and 0 to the rest; a text naming none is refused, and the
    /// missing value writes 0 to all.
    TextsRanked {
        /// How many texts, at most 64.
        n: u8,
        /// Whether the order shown is given, else as listed.
        ordered: bool,
    },
    /// What a spreadsheet's place shows once its formula is computed
    /// (`spreadsheet.evaluated-cells`, #2970): of the grid's texts, input 0
    /// (its rows joined by [`Sep::Record`](crate::program::texts::Sep::Record),
    /// each its places' by [`Sep::Unit`](crate::program::texts::Sep::Unit)),
    /// the place at row input 1 and column input 2, from 0: a formula's
    /// result written as text, or its error code; any other text as it is.
    /// Reads the strings and makes one.
    SheetEvaluated,
    /// The place, from 1, of the first of the `n` expressions after input
    /// 0 that is input 0 as written (`EqualsSyntax`), else 0: the choice
    /// a choice input bound to a math shows chosen, each choice's text
    /// read as math (choiceInput.bind). A blank input 0 names no place.
    /// The inverse writes the expression at the place asked to input 0; a
    /// place naming none is refused.
    MathPlace {
        /// How many expressions follow input 0.
        n: u8,
    },
    /// The place, from 1, of the first of the `n` numbers after input 0
    /// that is input 0, else 0: the choice a choice input bound to a
    /// number shows chosen, each choice's text read as a number
    /// (choiceInput.bind). NaN names no place. The inverse writes the
    /// number at the place asked to input 0; a place naming none, or a
    /// NaN, is refused.
    NumberPlace {
        /// How many numbers follow input 0.
        n: u8,
    },
    /// Input 0 (a string id), unless it is `＿` or the empty text, then
    /// input 1: a text's `valueOnBlank` (VALUES-2.5, VALUES-2.4). Reads the
    /// strings and makes none.
    TextOnBlank,
    /// The number the text of input 0 (a string id) writes, trimmed (`88`
    /// is 88), else NaN: a text among a `<summaryStatistics>`' operands,
    /// data only when it reads as a number (ADR 0067). Reads the strings
    /// and makes none.
    TextNumber,
    /// The number the text of input 0 (a string id) is, read as math reads
    /// text (VALUES-2.8: `1/2` is 0.5, `pi` is π, no JavaScript
    /// literals such as `1e3` or `Infinity`), else the missing value: a
    /// `<number>` of a text, a number list's text entry (REFERENCES-2.2, ADR 0064
    /// §3; REFERENCES-2.2: a text that is no number is missing). With `nan`,
    /// a text math reads as a math that is no number is NaN, one it reads
    /// as the blank still missing: a text a math reads in its content
    /// (VALUES-2.8, #4335). Reads the strings and makes none.
    TextAsNumber {
        /// Whether a text that is a math but no number is NaN.
        nan: bool,
        /// Whether the text is read as LaTeX (a `<latex>`'s, VALUES-2.7).
        latex: bool,
    },
    /// The word input 0, a boolean, shows as, `true` or `false`: a text
    /// input bound to a boolean (#3552). Its inverse reads the text written
    /// as the word, in English or the document's language, in any case and
    /// with the spaces around it left out (#3543), and refuses any other.
    /// Reads and makes strings.
    BooleanWord {
        /// Where it is the word of the document's language
        /// ([`Engine::boolean_word`](crate::sym::Engine), #3537), a
        /// boolean's `text`, which document's ([`Words::at`](crate::Words)).
        local: Option<u16>,
    },
    /// The word of a curve's control direction, input 0 a code
    /// ([`bezier_controls`](crate::program::bezier_controls)): `none`,
    /// `both`, `previous`, `next` or `symmetric`. Its inverse writes the
    /// code of the word asked, in any case, and refuses any other text.
    DirectionWord,
    /// The code of the control direction the text of input 0 names, in any
    /// case and with the spaces around it left out; `symmetric`'s, the
    /// default, for any other text. Its inverse writes the code's word.
    DirectionCode,
    /// The expression the text of input 0 (a string id) is, read as math
    /// reads text, as a handle; the blank expression for text that is no
    /// math, and the missing value for a missing text: a text inside math
    /// (`<math>$t + 1</math>`), a math made from a text, a math list's text
    /// entry (REFERENCES-2.2, ADR 0064 §3). Reads the strings and makes none; the
    /// engine keeps one handle per expression, so a text read again makes
    /// no new one.
    TextAsMath,
    /// The list of the expressions the items of the text of input 0 are
    /// ([`SplitBy::ListEntry`](crate::program::text_ops::SplitBy)), each
    /// read as [`SymKind::TextAsMath`] reads a text; the missing value for a
    /// missing text: a list of texts written as a whole, read by a list
    /// input. Its inverse writes the list asked, as text.
    TextListAsMath,
    /// [`SymKind::TextAsMath`] of a text as one shows a math, its Unicode
    /// subscripts and superscripts read back (`x²/2` is `x^2/2`): a
    /// choice's text a choice input bound to a math compares, as the
    /// current core's choice of a math reads as that math.
    ShownTextAsMath,
    /// The expression the text of input 0 (a string id) is, read as LaTeX
    /// (a `<text isLatex>`'s `math`, #2988), as a handle; the blank
    /// expression for LaTeX that is no math, the missing value for a
    /// missing text. Reads the strings and makes none.
    LatexAsMath,
    /// The expression the text of input 0 (a string id) is, read by the
    /// settings of the math that reads it (`splitSymbols`,
    /// `functionSymbols`, VALUES-2.7, #4049), as a handle; else as
    /// [`SymKind::TextAsMath`] and [`SymKind::LatexAsMath`].
    TextAsMathIn(TextRead),
    /// Math 0 (a handle) read again as a math input reads an entry, where
    /// its LaTeX, text 1, holds one of the strings the input takes out,
    /// text 2, separated by spaces: a prefill followed with
    /// `removeStrings` (mathInput.remove-strings, #3602). Text 3 is the
    /// input's `functionSymbols`, the missing value where it writes none.
    /// Math 0 as it is where it holds none, or where the rest is no math,
    /// and where it is missing.
    EntryAsMath {
        /// `splitSymbols`.
        split: bool,
        /// `parseScientificNotation`.
        scientific: bool,
        /// `unionFromU`.
        union_from_u: bool,
        /// Read whatever the LaTeX holds, math 0 its value only where it
        /// is no math: a `prefillLatex` that names a text.
        any: bool,
    },
    /// The text of math notation's LaTeX, input 0 (a string id): an
    /// `<m>`'s, or with `rows` an `<md>`'s, its rows' texts with their
    /// numbers ([`Engine::notation_text`](crate::sym::Engine::notation_text),
    /// #4266); a string id it makes, the missing value for a missing text.
    NotationText {
        /// An `<md>`'s: its rows apart.
        rows: bool,
    },
    /// The LaTeX of input 0 (a string id) between `\(` and `\)`, as a
    /// label's text holds math (#4375); a string id it makes, the missing
    /// value for a missing text. Its inverse writes the text asked, its
    /// delimiters taken off where it has them, to input 0.
    DelimitedLatex,
    /// The text of input 0 (a string id) between curly quotes, double or
    /// `single`, as a label holding its text in a `<q>` or an `<sq>` shows
    /// it (INHERITANCE-1.9, #5791); a string id it makes, the missing value
    /// for a missing text. Its inverse writes the text asked, its quotes,
    /// curly or straight, taken off where it has them, to input 0.
    QuotedText {
        /// Single quotes (an `<sq>`), not double (a `<q>`).
        single: bool,
    },
    /// The text of input 0 (a string id) with each run of LaTeX between
    /// `\(` and `\)` written as text, as a `<text>` reads a label
    /// (INHERITANCE-1.9, #5790); a string id it makes, the missing value
    /// for a missing text.
    DelimitedText,
    /// How many characters the text of input 0 (a string id) holds as a
    /// reader sees it, trimmed and each run of spaces and line breaks one
    /// space (VALUES-2.10): a text's `numCharacters`; 0 for a missing
    /// text. Reads the strings and makes none.
    TextLength,
    /// 1 when the text of input 0 (a string id) holds LaTeX between `\(`
    /// and `\)` on one line, as a label's `hasLatex` (the current core's
    /// `Label.js`); 0 otherwise, also for a missing text. Reads the
    /// strings and makes none.
    HasLatex,
    /// The letters of the number input 0 is (`1` is `a`, `27` is `aa`, as
    /// the current core's `numberToLetters`), in lower case when input 1
    /// is 1, else upper, as a string id: a sequence of letters' entry (ADR
    /// 0074). The compile interns every string its planner lets it meet,
    /// so it finds the id and makes none; missing for anything but a whole
    /// number from 1, and for one whose letters were not interned (past
    /// the bound of a sequence whose parameters follow a value, ADR 0104).
    Letters,
    /// The number of the letters input 0's text is (`a` 1, `aa` 27, in
    /// either case, as the current core's `lettersToNumber`), else NaN: a
    /// sequence of letters' exclude that is a reference (ADR 0074). Reads
    /// the strings and makes none.
    LetterNumber,
    /// 1 unless the text of input 0 is all upper-case letters (the empty
    /// text counts as such), else 0: whether a sequence of letters whose
    /// `from` (else `to`) follows a value shows lower case, as the current
    /// core's `lowercase` reads it (ADR 0104). Reads the strings and makes
    /// none.
    LettersLowercase,
    // A function evaluated at its inputs (ADR 0081).
    /// The function whose expression is input 7 and whose variables input
    /// 8 holds (a symbol, or a tuple of them) at the `k` inputs from 9 on
    /// (math cells): symbolically when input 0 is 1, its variables
    /// replaced by the inputs, simplified and expanded as input 1 says
    /// ([`substitute_post`]), else numerically, its value at the inputs'
    /// values, NaN where one has none. One input with entries is spread
    /// over several variables; inputs that do not match the variables in
    /// number, or a blank one, give the blank. Input 6 holds the domains,
    /// four numbers per variable as [`SymKind::EvalFunction`] reads `D`
    /// ([`SymKind::Pack`]), or, NaN, inputs 2 to 5 are the one variable's:
    /// where every input is a number and one is outside its variable's,
    /// the blank symbolically, NaN numerically. Input 9 is the function's
    /// `evalExpr`, read in place of its expression where it applies another
    /// function (`sym::applied`). A math cell, a tuple of outputs a vector.
    SubstituteFunction {
        /// How many inputs.
        k: u8,
        /// Which are lists given whole (bit `i` for input `i`), whose items
        /// are the inputs: a missing one is empty, and gives none.
        lists: u64,
    },
    /// [`Self::SubstituteFunction`] at the `n` entries of input 10, a
    /// tuple, of a function with as many outputs: an iterate from the one
    /// before (#4297). Output 0 is the tuple, output `j` its entry `j`: one
    /// instruction an iterate, where an [`Self::Entry`] for each input and
    /// output and a [`Self::Tuple`] would be `2 * n + 2`.
    ///
    /// A tuple, a function's inputs or its outputs of another number make
    /// no iterate: each output is the missing value (#4299). With `n` 0
    /// only the values say how many there are (`variables="$vars"`, #4404):
    /// as many as input 10 has, and output 0 alone.
    IterateFunction {
        /// How many inputs, and outputs.
        n: u8,
    },
    /// The tuple of its `n` inputs, numbers: a function's domains, four
    /// per variable (ADR 0081).
    Pack {
        /// How many inputs.
        n: u8,
    },
    /// A function's domain as the current core's `domain` reads: for each
    /// of its `n` variables, four inputs (the endpoints, ±∞ for none, and
    /// whether each end is closed, 1, or open, 0) as one interval: the
    /// list of them (ADR 0049, 0081).
    Domains {
        /// How many variables.
        n: u8,
    },
    /// The domain of a function of `vars` variables its `n` inputs give,
    /// each a math that is an interval or a list of them (an `<interval>`
    /// referenced, another function's `domain`): four numbers per variable,
    /// as [`Self::Domains`] reads them, of the first `vars` intervals; the
    /// whole line in each where they are fewer or one is no interval.
    IntervalEnds {
        /// How many maths.
        n: u8,
        /// How many variables.
        vars: u8,
    },
    /// Entry `k` of each entry of the list input 0 holds (a function's
    /// minima's, maxima's or extrema's locations, `k` 1, or values, `k`
    /// 2, as the current core's `minimumLocations` and the rest): a list,
    /// the empty list for none; a lone point its entry's list.
    Column {
        /// Which entry, from 1.
        k: u8,
    },
    /// The tuple of its `n` inputs, each a number or a math cell: a
    /// `<math>` written as a tuple, over the cells of its entries (ADR
    /// 0064 §1). A missing entry is the blank. Its inverse writes each
    /// entry a desired tuple of `n` entries changes: an expression to a
    /// math cell, its value to a number.
    Tuple {
        /// How many inputs.
        n: u8,
        /// What each input holds, filled in when it is bound.
        kinds: u128,
    },
    /// The list of its `n` inputs, as [`SymKind::Tuple`] is the tuple of
    /// them: a `<mathInput list>` bound to a `<list>`, over its entries'
    /// cells (INTERACTION-1.7). Its inverse writes each entry a desired list of
    /// `n` entries changes; one of another count is dropped.
    ListOf {
        /// How many inputs.
        n: u8,
        /// What each input holds, filled in when it is bound.
        kinds: u128,
    },
    /// The list of its inputs, any number of (expression, value) pairs:
    /// each entry the expression, or, where it is NaN (a math lowered to
    /// numbers), the value as a number; a missing one the blank. A list
    /// of the values of a repeat's iterations or a collect's items
    /// ([`AggOp::Values`](crate::components::AggOp::Values)), which may
    /// hold more than [`SymKind::ListOf`] reads. One-way.
    ListOfMath,
    /// [`SymKind::ListOfMath`]'s entries, each after whether it is there: a
    /// number over 0, or it is no entry. The values of a repeat whose
    /// iterations may show nothing (VALUES-1.7, #5955). One-way.
    ListOfShown,
    /// [`SymKind::ListOfMath`]'s pairs, each `per` of them one entry,
    /// their product: a repeat's iterations of several read in math
    /// ([`AggOp::Products`](crate::components::AggOp::Products), ADR
    /// 0136). One-way.
    ListOfProducts {
        /// Values per entry.
        per: u8,
    },
    /// A capped list read whole as one value (ADR 0041 decision 5): input
    /// 0 its live length, then its `n` entries of `width` cells each (a
    /// tuple when more than one). The first live entries: none the
    /// missing value, one that entry, more a list. A live length that is
    /// no whole number from 0 is none. One-way.
    LiveList {
        /// How many entries it holds: a sampler's may be a thousand.
        n: u16,
        /// Cells per entry.
        width: u8,
        /// Where the list sits among brackets (LISTS-2.9): what they make
        /// of its entries, or, among others, entries for the math around
        /// to splice in.
        bracket: Bracketed,
        /// What each input holds, filled in when it is bound.
        kinds: u128,
    },
    /// The list of its `n` inputs, read as [`SymKind::ListOf`] reads
    /// them, a list among them its items (ADR 0041 decision 5's
    /// `mergeMathLists`): a list target's new value of text and
    /// references, `$l 4`, as many entries as they hold (ACTIONS-1.4).
    /// Run backward, a value of as many entries as it holds writes each
    /// entry, and each list the items where it stands; another count
    /// writes nothing (#4106).
    ListJoin {
        /// How many inputs.
        n: u8,
        /// Which inputs are list values (bit `i` for input `i`), whose
        /// items join, none for a missing or blank one (an empty list's);
        /// each other input is one entry, a missing one blank.
        lists: u64,
        /// What each input holds, filled in when it is bound.
        kinds: u128,
        /// Whether it runs backward: a list input's binding does; a list
        /// target's new value and a sequence's join do not.
        writes: bool,
    },
    /// What `brackets` make of the items of its `n` inputs
    /// (LISTS-2.9): a list among them its items there, none for a missing
    /// or blank one, each other input one item, a missing one blank. One
    /// item is itself and none the blank, but in braces, a set of any
    /// count. A `<math>` written `($l, x)` of a list and a value of its
    /// own, or of a list whose length changes. Run backward, a value in
    /// the same brackets, of as many items as it holds, writes each item
    /// that changes where it stands (INTERACTION-1.3); one of another
    /// count, or that changes an item no write reaches, writes nothing.
    Bracketed {
        /// How many inputs.
        n: u8,
        /// Which inputs are list values (bit `i` for input `i`).
        lists: u64,
        /// What each input holds, filled in when it is bound.
        kinds: u128,
        /// The brackets.
        brackets: crate::sym::Brackets,
    },
    // A line's equation read in the tick (ADR 0083).
    /// The coefficients `(a, b, c)` of `a v1 + b v2 + c = 0` that the
    /// equation input 0 holds, linear in the symbols inputs 1 and 2 hold
    /// (math cells): three outputs, `a`, `b` and `c`, each NaN when the
    /// value is no such equation (no `=`, not linear in them), and a
    /// symbolic number where another symbol is in it (#4066). A `<line>` whose equation is a math value, a math
    /// input's.
    LineCoeffs,
    /// The best-fit line through the points the list input 0 holds, a
    /// tuple each: its coefficients `(m, -1, k)`, as
    /// [`VecOp::BestFitLine`] fits
    /// them, through any number of points; missing with none that is two
    /// numbers. A `<bestFitLine>` over a collect whose count changes
    /// (#3847). One-way.
    FitPoints,
    // A piecewise function's formula (ADR 0104).
    /// The cases a `<piecewiseFunction>` shows (ADR 0104): input 0 its
    /// variable (a math cell), then [`PIECE_CELLS`] per piece as
    /// [`SymKind::EvalFunction`] reads them. Each piece with a numeric
    /// domain takes what of it no earlier piece took, its formula in the
    /// function's variable; pieces of one formula share a line, and a
    /// piece on the whole line is the last, `otherwise` (as the current
    /// core's `latex` of one combines them). One with a letter for an end
    /// (its ends math cells, `WRITTEN_END` added to its closedness) is a
    /// line with its domain as written. The value is the formula
    /// alone when the first piece is on the whole line, else
    /// `piecewise((f1, c1), (f2, c2), ..)`, each condition inequalities in
    /// the variable, `true` for otherwise ([`crate::sym::piecewise`]).
    PiecewiseCases,
    /// The cases [`SymKind::PiecewiseCases`] gives, from its inputs, as they
    /// are drawn: a piece with no formula to write (one made through
    /// points) is a blank on its line, the other pieces as they are (#4828).
    PiecewiseDrawn,
    /// What a `<piecewiseFunction>` evaluates numerically (ADR 0104), from
    /// the inputs [`SymKind::PiecewiseCases`] reads, each piece's `xScale`
    /// after it: a list of a tuple per
    /// piece, its formula in the function's variable (an interpolated
    /// piece's pieces, a list, too) and its domain's endpoints and
    /// closedness, as [`SymKind::EvalFunction`] reads an interpolated
    /// function's pieces as one piece: at `x`, the first piece whose
    /// domain holds it; then its `xScale`, where that is a finite number.
    PiecewisePieces,
    /// A function made from another, in a variable of its own: where input
    /// 0, the other's `evalExpr`, is an interpolated or a piecewise
    /// function's pieces, they are its own, the variable input 1 holds
    /// replaced by the one input 2 holds in each; else input 3, its
    /// formula (function.from-function, #5204).
    PiecesIn,
    // What `<extractMath>` and `<extractMathOperator>` take out of a math
    // (ADR 0104, [`crate::sym::extract`]).
    /// Inputs (math, number): the part of the math `what` names, the
    /// operand's or the argument's of that number (NaN: none given), as the
    /// current core's tree has it; the blank when there is none.
    ExtractMath {
        /// What it takes out.
        what: crate::sym::Extract,
    },
    /// Input 0 a math: its top operator as the current core's tree names
    /// it (`+`, `apply`), a string the compile interned
    /// ([`crate::sym::extract::OPERATORS`]): a lookup that makes none, the
    /// missing value for an operator not among them.
    MathOperator,
    /// Input 0, a math, with `post` applied: a `<math simplify>` of text
    /// alone, whose state holds what is written to it and whose
    /// expression is that simplified (the current core simplifies a
    /// value written to it). A request writes its input.
    Normalize {
        /// What to do to the input.
        post: Post,
    },
    /// Input 0, a math, simplified as input 1, a string id, says, as a
    /// math's `simplify` reads it ([`simplify_level`]; text it does not
    /// name is no simplify), and expanded if `expand`: a `<math>` whose
    /// `simplify` is a reference (ATTRIBUTES-1.2, #3010). A request
    /// writes its input.
    NormalizeBy {
        /// Whether the math is expanded too.
        expand: bool,
        /// What it is simplified for, which says how.
        to: NormalizeFor,
    },
    /// Inputs (math, assumptions): the math simplified under the
    /// assumptions (a relation, an `and` of them, or a list of either;
    /// none when not a math), expanded first when the flag says: a
    /// `<math simplify assumptions="x > 0">` (ADR 0104), as the current
    /// core's `normalizeMathExpression`.
    SimplifyAssuming {
        /// Expanded before it is simplified.
        expand: bool,
    },
    // markup-text group
    /// Placeholder text (`<lorem>`, ADR 0119): item input 1 (a whole
    /// number from 1) of what input 2 says to make (0 a word, 1 a
    /// sentence, 2 a paragraph), drawn from the seed input 0 (a number in
    /// `[0, 1)`), with inputs 3 and 4 the least and most sentences of a
    /// paragraph and 5 and 6 the least and most words of a sentence
    /// ([`crate::program::lorem`]). A string id, interned as a join's is:
    /// the same inputs make the same text. Missing for an item or a unit
    /// that is none of those.
    Lorem,
    /// The empty text, reading nothing: what a reference reads of a
    /// prop with nothing written for it (a graph's `shortDescription`
    /// with no child, ADR 0127). A string id, interned as a join's is.
    EmptyText,
    // chemistry group
    /// A chemistry lookup or formula (`<atom>`, `<ion>`,
    /// `<ionicCompound>`, `<electronConfiguration>`, the orbital
    /// diagrams): what [`crate::sym::chemistry::Chem`] says, a number, a
    /// string id it interns, or an expression handle. It reads the strings
    /// and makes text, as a join does (ADR 0053).
    Chem {
        /// What it computes.
        f: crate::sym::chemistry::Chem,
        /// Which document's language its names are in
        /// ([`Words::at`](crate::Words)).
        words: u16,
    },
    // math-operators group
    /// Inputs (equation, variable, `minVar`, `maxVar`,
    /// `numDiscretizationPoints`): the list of the numerical solutions of
    /// the equation (a math cell) in the variable (a math cell holding a
    /// symbol), as a `<solveEquations>` searches them
    /// ([`crate::sym::solve`]); the empty list for no equation.
    SolveEquations,
    /// Inputs (math, match, replacement), math cells: the math with the
    /// symbol `match` holds replaced by the replacement, then `post`: a
    /// `<substitute>`. The math itself when match or replacement is
    /// missing, or match is no symbol. Its inverse writes input 0 the
    /// desired value with the replacement made the match again, when both
    /// are symbols, the replacement is not in the math and the match not
    /// in the desired value, as the current core's.
    Substitute {
        /// What to do to the result.
        post: Post,
    },
    /// Inputs (text, match, replacement, match case, whole word, preserve
    /// case), string ids and flags: the text with every match replaced
    /// ([`crate::program::text_ops::replace`]): a `<substitute
    /// type="text">`. The text itself when match or replacement is
    /// missing; a flag that is no value is off. Makes its string.
    SubstituteText,
    /// Input 0 a math: a set's distinct entries as a list, in order, as
    /// a `<convertSetToList>`; anything else as it is.
    SetToList,
    /// Input 0 a math in brackets (LISTS-2.9): what they make of a list's
    /// entries (`(<repeat>…</repeat>)`, a repeat's or a collect's values),
    /// or, among other entries, entries for the math around to splice in;
    /// a math that is no list is one entry, a missing one none. One-way.
    ListAmong {
        /// Where it sits among them.
        bracket: Bracketed,
    },
    /// Input 0 the missing value as a list of no entries, anything else
    /// as it is: a list input's value or response where no list is (a
    /// list input not shown, ANSWERS-1.2, #3681), or its binding to places
    /// with none chosen (#3695). The inverse writes the math asked to
    /// input 0; a text's is one-way.
    EmptyIfMissing {
        /// Input 0 a text (a choice input selecting several): the missing
        /// value as the empty text. Else a math.
        text: bool,
    },
    /// Input 0 a math: a tuple's or a vector's entries as a list, a list
    /// itself, anything else a list of it: a math input's `list` (#2996).
    /// One-way.
    EntriesList,
    /// Input 0 a math read as a vector, as the current core's `vector`:
    /// the tuple of its entries (a list's, tuple's or vector's, a one-row
    /// or one-column matrix's, a vector transposed's), one alone itself.
    /// One-way.
    EntriesVector,
    /// A list of texts a reader typed (input 0, split at commas outside
    /// matching brackets, each entry trimmed), or the `typed` texts first
    /// (a condition's list of texts, a comma in each kept), compared with
    /// the `n` texts after, each entry as [`SymKind::TextEquals`] compares an answer's
    /// texts: 1 when every entry matches in order (in any order when
    /// `unordered`); else, with `partial`, the most entries matched (the
    /// best common subsequence in order) over the longer count, else 0
    /// (answer.text-list, #3668).
    TextListEquals {
        /// How many entries are given before them, each one text; 0 for
        /// one text typed (input 0), split at commas.
        typed: u8,
        /// How many texts it is compared with.
        n: u8,
        /// Compare without regard to case.
        case_insensitive: bool,
        /// Some entries matching gives a fraction (`matchPartial`).
        partial: bool,
        /// Entries match in any order (`unorderedCompare`).
        unordered: bool,
        /// Entries match only where they stand (`matchByExactPositions`).
        exact: bool,
        /// The sides whose count follows a value (bit 0 the `typed` texts,
        /// bit 1 the `n`): a missing one there is past its end, no entry
        /// (the values chosen in a choice input, #3691).
        live: u8,
    },
    /// Input 0 a math read as a matrix, as a matrix input reads a value
    /// ([`Engine::matrix_size`](crate::sym::Engine::matrix_size)): a
    /// matrix itself, a tuple or vector a column, a transposed one a row,
    /// anything else 1 by 1: a math input's `matrix` (#2996). One-way.
    AsMatrix,
    /// Input 0 a math: the list of how many rows and columns it has, read
    /// as [`SymKind::AsMatrix`] reads it: a math input's `matrixSize`
    /// (#2996). One-way.
    MatrixSizeList,
    /// Input 0 a math read as [`SymKind::AsMatrix`] reads it: the list of
    /// its rows, each a vector, or with `cols` of its columns: a matrix's
    /// `rows` and `columns` (CORE-REQUESTS row 73, #3495). One-way.
    MatrixLines {
        /// Its columns, not its rows.
        cols: bool,
        /// Each a matrix of one row or column: a row of the matrix itself
        /// (`$m.matrix[2]`, #2996).
        matrices: bool,
    },
    /// The matrix of the rows, or columns, that are there (PLACEMENT-1.1,
    /// #5381), or of one math read as a matrix (#5373), cut or filled out
    /// to `rows` by `cols`, each 0 for as many as those have. Input 0 is
    /// what fills an entry nothing else gives. Of `lines` rows or columns,
    /// then how many entries each has and one more, 0 while it isn't there,
    /// then `width` entries of each, those past its own filled in. Of one
    /// math, then that math, then an entry for each place of the size
    /// written, where it is filled in. With `sized`, then how many rows and
    /// columns are asked for, in place of `rows` and `cols`: a whole number
    /// a matrix may have, anything else as if not written (ATTRIBUTES-1.2,
    /// #2965). Its inverse writes each entry that changes.
    MatrixFit {
        /// What it is of.
        by: MatrixBy,
        /// How many rows are asked for.
        rows: u32,
        /// How many columns are asked for.
        cols: u32,
        /// How many rows or columns there may be.
        lines: u32,
        /// How many entries of each it reads.
        width: u32,
        /// Whether its size is two last inputs.
        sized: bool,
    },
    /// A style's text prop (ADR 0126, decision 2): of
    /// `Program::style_texts[list]`, the words input 0, a `styleNumber`,
    /// picks; with a second input, whether the shape is filled, and a
    /// third, a regular polygon's side count. One-way.
    StyleText {
        /// The words it picks among.
        list: u32,
    },
    /// Input 0 a math: the tuple of a numeric square matrix's eigenvalues
    /// and its eigenvectors, each a list ([`crate::sym::eigen`]), both
    /// empty for anything else: an `<eigenDecomposition>`.
    Eigen,
    /// Inputs (math, pattern, parameters, excluded matches), math cells,
    /// then how it matches ([`crate::sym::PatternOpts`], in its order),
    /// each 1 for on: whether the math matches the pattern
    /// ([`crate::sym::pattern`]), and the list of what each parameter
    /// matched: two outputs, the list first (the empty list for no
    /// match), then 1 or 0. A `<matchesPattern>`.
    MatchPattern,
    /// Input 0 a text, how far a function's `simplify` says to simplify its
    /// formula once evaluated: the code [`substitute_post`] reads (#5710).
    SubstitutePostOf {
        /// Its `expand`.
        expand: bool,
    },
    /// Inputs (math, math, variable), math cells: 1 when the two are
    /// factored the same way in the variable
    /// ([`crate::sym::factoring`]), else 0: a `<hasSameFactoring>`. With
    /// `flags_from_args`, inputs 3 to 5 are its `restrictDivision`,
    /// `monomialFactorMustMatch` and `allowOnlySignDifferences`.
    SameFactoring {
        /// How strictly it compares.
        opts: crate::sym::FactoringOpts,
    },
    /// Input 0 a string id: how many pieces a `<split>` breaks it into
    /// ([`crate::program::text_ops::split`]); 0 for a missing one.
    SplitCount {
        /// How it breaks the text.
        by: crate::program::text_ops::SplitBy,
    },
    /// Inputs (text, index, how): piece `index` (from 1) of the text,
    /// broken as the code input 2 holds says
    /// ([`crate::program::text_ops::SplitBy::code`]), a string id it
    /// makes; missing past the last. A `<split>`'s item, which reads its
    /// owner's ports alone.
    SplitPiece,
    /// The text of input 0 (a string id) with the decimal number it begins
    /// with grouped as the samples of input 1 are, a string id too
    /// ([`crate::program::text_ops::group_leading_number`]), the rest kept
    /// as written (`1234567 89` is `1,234,567 89`), a string id it makes:
    /// an `<intComma>`'s value, as the current core's `IntComma.js`.
    GroupedText,
    /// Inputs (text, how): the text's pieces, broken as the code input 1
    /// holds says ([`crate::program::text_ops::SplitBy::code`]), each
    /// trimmed (a space character a blank) and joined by `, `, a string id
    /// it makes: what a text reads of `$t.words`,
    /// `$t.characters` or `$t.list` whole, as the current core's list of
    /// texts shows.
    SplitJoined,
    /// The text of input 0 with the nouns beside its numbers made plural
    /// ([`pluralized`](crate::program::plural::pluralized)), as it is where
    /// they can't be told: a `<pluralize>`'s. Input 1 is the plural's text,
    /// when written; input 2, when `given`, the number that decides. Reads
    /// and makes strings.
    Pluralized {
        /// Whether input 2 is the number that decides.
        given: bool,
    },
    /// The text of a list of texts joined from its `n` inputs, texts
    /// (`<list type="text">$l d</list>`, `$l` a list written whole): each a
    /// list bit `i` of `lists` says is its items (`SplitBy::ListEntry`),
    /// none for an empty one, any other one item; joined by `, `, a string
    /// id it makes. Run backward, a text of as many items as it holds
    /// writes each input the ones where it stands; another count writes
    /// nothing (ACTIONS-1.4).
    TextListJoin {
        /// How many inputs.
        n: u8,
        /// Which inputs are lists.
        lists: u64,
    },
    /// Inputs (expression, value, `displayDigits`, `displayDecimals`,
    /// `displaySmallAsZero`, `padZeros`, `avoidScientificNotation`,
    /// `displayBlanks`, and a `<math>`'s text as written, #3471, which it
    /// shows lowered to numbers): a math's text, its numbers' subscripts and
    /// superscripts in Unicode (`latex` false), or its LaTeX, rounded and
    /// written as its own display settings ask, a NaN setting not given;
    /// a string id it makes (#2987). A `number` shows its value alone, NaN
    /// where that is a symbol; one also `plain` is the value of a prop that
    /// may hold one (a coordinate `a`), shown as the math it is.
    MathText {
        /// LaTeX, not text.
        latex: bool,
        /// A number's: input 0 is not read, the value written as a
        /// number is (a `<number>`'s, whose value no handle holds).
        number: bool,
        /// A `<round>`'s: 14 digits where neither digits nor decimals
        /// are given, as it shows ([`Flags::shows_rounded_digits`]).
        ///
        /// [`Flags::shows_rounded_digits`]: crate::components::Flags::shows_rounded_digits
        rounded: bool,
        /// Its text writes scripts with `_` and `^`, not in Unicode: a
        /// math input's `text` (`x^2`, `7 * 10^(-10)`, #3603). Its LaTeX
        /// leaves a blank empty, as an editor holds it: a math input's
        /// `latex` (`\frac{}{x}`).
        plain: bool,
    },
    // An ODE system (`<odeSystem>`, ADR 0118). Inputs, both: the
    // independent variable (a math cell holding a symbol), its initial
    // value, `chunkSize`, `tolerance`, `maxIterations`,
    // `hideInitialCondition`, `displayDigits`, `displayDecimals`,
    // `displaySmallAsZero`, `padZeros`, `avoidScientificNotation`
    // ([`ODE_FIXED`] cells), then `n`
    // variables (math cells holding symbols), `n` right-hand sides'
    // expressions (math cells, NaN where a right-hand side is a number),
    // `n` their values, and `n` initial conditions (numbers or math
    // cells, evaluated).
    /// Component `k` (from 0) of the system's numerical solution: a math
    /// cell holding a marker ([`crate::sym::ode`]) the engine evaluates
    /// numerically, integrating the system lazily as the current core's
    /// `numericalSolutions` does.
    OdeSolution {
        /// How many equations.
        n: u8,
        /// Which component.
        k: u8,
        /// What each input holds, filled in when it is bound.
        kinds: u128,
    },
    /// The system's LaTeX (a string id), as the current core's `latex`
    /// writes it: `\frac{dx}{dt} &=  f\notag`, a line per equation, then,
    /// unless `hideInitialCondition`, `x(t0) &= x0\notag` per variable,
    /// each number rounded as the display settings ask. Tagged, one more
    /// input, the system's equation number, tags its first line
    /// `\tag{N}` instead, as the current core's numbered system.
    OdeLatex {
        /// How many equations.
        n: u8,
        /// What each input holds, filled in when it is bound.
        kinds: u128,
        /// Whether its first line carries its equation number.
        tagged: bool,
    },
}

/// How many inputs an ODE system's operators read before its equations'
/// ([`SymKind::OdeSolution`], [`SymKind::OdeLatex`]).
pub const ODE_FIXED: usize = 11;

/// What input 1 of a [`SymKind::SubstituteFunction`] says is done to the
/// substituted expression: bit 0 simplifies, bit 1 expands, as a
/// `<function>`'s `simplify` (on unless `none` or `false`) and `expand`;
/// bits 2 and 3, when not both clear, a level short of full instead of bit
/// 0 (1 `numbers`, 2 `numbersPreserveOrder`, 3 `normalizeOrder`; ADR
/// 0095).
pub fn substitute_post(code: f64) -> Post {
    let code = if code.is_nan() { 0 } else { code as u32 };
    let level = match (code >> 2) & 3 {
        1 => Some(SimplifyLevel::Numbers),
        2 => Some(SimplifyLevel::NumbersPreserveOrder),
        3 => Some(SimplifyLevel::NormalizeOrder),
        _ => None,
    };
    if let Some(level) = level {
        return Post::Level {
            level,
            expand: code & 2 != 0,
        };
    }
    match (code & 1 != 0, code & 2 != 0) {
        (true, true) => Post::SimplifyExpand,
        (true, false) => Post::Simplify,
        (false, true) => Post::Expand,
        (false, false) => Post::None,
    }
}

/// How many cells a given point takes in [`SymKind::Interpolate`]'s inputs.
pub const INTERPOLATE_POINT_CELLS: usize = 4;

/// How many cells a point takes in [`SymKind::SampleBezier`]'s inputs.
pub const BEZIER_POINT_CELLS: usize = 7;

/// How many cells a domain takes in [`SymKind::EvalFunction`]'s inputs.
pub const DOMAIN_CELLS: usize = 4;
/// How many cells a piece takes in [`SymKind::EvalFunction`]'s inputs.
pub const PIECE_CELLS: usize = 6;

/// Whether `x` lies in the domain `d` (lower, upper, lower closed, upper
/// closed), as the JavaScript core's `find_effective_domain` reads one: an
/// endpoint that is no number is no bound, and an infinite end holds
/// every number on its side. A `piece`'s domain with an endpoint that is
/// no number holds nothing, as the current core leaves such a piece out
/// of a `<piecewiseFunction>`.
pub fn in_domain(x: f64, d: &[f64], piece: bool) -> bool {
    let (lo, hi, lo_closed, hi_closed) = (d[0], d[1], d[2], d[3]);
    if piece && (lo.is_nan() || hi.is_nan()) {
        return false;
    }
    let above = lo.is_nan() || x > lo || (x == lo && (lo_closed != 0.0 || lo == f64::NEG_INFINITY));
    let below = hi.is_nan() || x < hi || (x == hi && (hi_closed != 0.0 || hi == f64::INFINITY));
    !x.is_nan() && above && below
}

/// A simplify level short of full, as the current core names them
/// (`simplify="numbers"`, ADR 0095).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SimplifyLevel {
    /// Numbers folded, the symbolic structure left (`numbers`).
    Numbers,
    /// Numbers folded where they stand, nothing reordered
    /// (`numbersPreserveOrder`).
    NumbersPreserveOrder,
    /// Operands put in the default order, nothing folded
    /// (`normalizeOrder`).
    NormalizeOrder,
}

/// What [`SymKind::NormalizeBy`] simplifies a math for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NormalizeFor {
    /// A `<math>`'s own value: expanded rather than simplified where both
    /// are asked.
    Math,
    /// A side of a condition's symbolic comparison (`simplifyOnCompare`
    /// written as a reference): simplified, then expanded, as a literal's.
    Side,
    /// A response or the content it is compared with, as a literal's
    /// ([`Engine::before_compare`](crate::sym::Engine::before_compare)):
    /// each number its float first, where numbers are folded.
    Content,
}

/// How far a `simplify` or `simplifyOnCompare` value says to simplify.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Simplify {
    /// Not at all (`none`, `false`).
    #[default]
    None,
    /// Fully (bare, `true`, `full`).
    Full,
    /// To a level short of full.
    Level(SimplifyLevel),
}

/// A `simplify` or `simplifyOnCompare` value as the current core reads it,
/// any case; `None` for a value it does not name.
pub fn simplify_level(text: &str) -> Option<Simplify> {
    Some(match text.trim().to_ascii_lowercase().as_str() {
        "none" | "false" => Simplify::None,
        "" | "true" | "full" => Simplify::Full,
        "numbers" => Simplify::Level(SimplifyLevel::Numbers),
        "numberspreserveorder" => Simplify::Level(SimplifyLevel::NumbersPreserveOrder),
        "normalizeorder" => Simplify::Level(SimplifyLevel::NormalizeOrder),
        _ => return None,
    })
}

impl Post {
    /// The post of a simplify read by [`simplify_level`] and an expand:
    /// a level's [`Post::Level`], else as the flags say.
    pub fn of_level(simplify: Simplify, expand: bool) -> Post {
        match (simplify, expand) {
            (Simplify::Level(level), _) => Post::Level { level, expand },
            (Simplify::Full, true) => Post::SimplifyExpand,
            (Simplify::Full, false) => Post::Simplify,
            (Simplify::None, true) => Post::Expand,
            (Simplify::None, false) => Post::None,
        }
    }
}

/// What a `<math>`, or an operator over math (ADR 0043), does to its
/// expression after instantiating it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Post {
    /// Nothing: the expression as instantiated.
    None,
    /// The engine's simplify.
    Simplify,
    /// The engine's expand.
    Expand,
    /// Simplified, then expanded (a `<boolean simplifyOnCompare
    /// expandOnCompare>`): the engine's expand does not simplify first.
    SimplifyExpand,
    /// Its absolute value: a number when it evaluates to one, else
    /// `abs(..)` (`<abs>`).
    Abs,
    /// Its sign, likewise (`<sign>`).
    Sign,
    /// Rounded down, likewise, a value within roundoff of an integer
    /// taken as it (`<floor>`).
    Floor,
    /// Rounded up, likewise (`<ceil>`).
    Ceil,
    /// Every number in it rounded to this many decimal places (`<round>`).
    RoundDecimals(i32),
    /// Every number in it rounded to this many significant digits.
    RoundDigits(i32),
    /// Every number in it of magnitude below the threshold, these bits of
    /// an `f64`, made 0 (`<setSmallToZero>`).
    SmallToZero(u64),
    /// The reduction `op` of its entries, read as a list's (ADR 0063): an
    /// operator reading one math value whose entries are its operands
    /// (`<sum>$mi</sum>`), reduced inside the value; a variance's or a
    /// standard deviation's a `population`'s when the flag says, then
    /// simplified and expanded as the flags say.
    Reduce {
        /// The reduction.
        op: crate::program::Reduction,
        /// A population's variance, not a sample's.
        population: bool,
        /// Simplified after.
        simplify: Simplify,
        /// Expanded after.
        expand: bool,
    },
    /// How equal the two entries of the pair it is are, as the engine
    /// compares them with these options, as a number from 0 to 1: a
    /// comparison of two references the type pass found may be math
    /// (`$a = $b` in a condition; ADR 0041, decision 7).
    ComparePair(crate::sym::CompareOpts),
    /// A one-input operator's post (`Abs` .. `SmallToZero`), then
    /// simplified and expanded as a `<math>`'s `simplify` and `expand`
    /// say (`<abs simplify>`, `simplify="numbers"`), as the current
    /// core's operators, maths, normalize their value.
    Then {
        /// The operator's own post.
        op: OneOp,
        /// How far it is simplified after.
        simplify: Simplify,
        /// Expanded after.
        expand: bool,
    },
    /// Its tuples made vectors (`createVectors`), then its tuples and
    /// arrays of two made intervals (`createIntervals`; ADR 0041, decision
    /// 8), then simplified, then expanded, as the flags say: a `<math>`'s
    /// post when it creates vectors or intervals.
    Shapes {
        /// Tuples made vectors.
        vectors: bool,
        /// Tuples and arrays of two made intervals.
        intervals: bool,
        /// Simplified after.
        simplify: bool,
        /// Expanded after.
        expand: bool,
    },
    /// Expanded as the flag says, then simplified to `level` (a
    /// `<math simplify="numbers">`, a `simplifyOnCompare="normalizeOrder"`;
    /// ADR 0095), as the current core's `normalizeMathExpression` does.
    Level {
        /// How far it is simplified.
        level: SimplifyLevel,
        /// Expanded first.
        expand: bool,
    },
    /// The number it evaluates to when every leaf it was instantiated over
    /// holds a number, else simplified and expanded as the flags say: a
    /// `<sum>`'s, a `<product>`'s and their kin's over operands each a
    /// number as written or a reference (ADR 0095: the operator computes
    /// over numbers when they are numbers as it runs, whatever ADR 0043's
    /// static rule typed it). Only an `Instantiate` knows its leaves
    /// ([`Engine::number_of_numbers`](crate::sym::Engine::number_of_numbers));
    /// elsewhere it is the simplify and expand.
    NumberOverNumbers {
        /// How far it is simplified after, when no number (a level, ADR
        /// 0095).
        simplify: Simplify,
        /// Expanded after, when no number.
        expand: bool,
    },
    /// Its entries, a list by row, made a matrix of `rows` by `cols`
    /// (ADR 0041, decision 8), its entries' tuples made vectors and pairs
    /// intervals, then simplified and expanded, as a `<math>`'s are: a
    /// `<matrix>`'s post.
    Matrix {
        /// How many rows.
        rows: u32,
        /// How many columns.
        cols: u32,
        /// How far it is simplified after.
        simplify: Simplify,
        /// Expanded after.
        expand: bool,
        /// Its entries' tuples made vectors (`createVectors`).
        vectors: bool,
        /// Its entries' tuples and arrays of two made intervals
        /// (`createIntervals`).
        intervals: bool,
    },
    /// Its numerator over its denominator, the blank when both are blank
    /// ([`Engine::as_fraction`](crate::sym::Engine::as_fraction)): a
    /// `<fractionInput>`'s fraction, as the current core's.
    Fraction,
    /// Simplified; the blank where it is a tuple or another value of
    /// entries, which is no measure: an `<angle>`'s made from a value
    /// (REFERENCES-2.2).
    Measure,
}

impl Post {
    /// Whether a template with this post is a `<math>`'s formula, solved
    /// for its one changeable leaf, each entry of a tuple on its own, when
    /// its value is asked for (INTERACTION-1.3, INTERACTION-2.2): written
    /// or simplified, expanded, or its tuples made vectors or intervals.
    pub fn solves(self) -> bool {
        matches!(
            self,
            Post::None
                | Post::Simplify
                | Post::Expand
                | Post::SimplifyExpand
                | Post::Shapes { .. }
                | Post::Level { .. }
                | Post::Measure
        )
    }

    /// Whether a formula with this post stays as written, neither simplified
    /// nor expanded: a value asked of it does too.
    pub fn keeps_form(self) -> bool {
        matches!(
            self,
            Post::None
                | Post::Shapes {
                    simplify: false,
                    expand: false,
                    ..
                }
        )
    }

    /// Whether a template with this post writes its leaves when its value
    /// is asked for: a `<matrix>`'s writes its entries (ADR 0060), a
    /// formula the leaf it is solved for ([`Self::solves`]). Not a lowered
    /// math's `blank`, made while its value is missing, nor, unsimplified,
    /// one reference `lone`, which stands for what it names; a value of a
    /// repeat's `for` is not `lone`.
    pub fn writes_through(self, blank: bool, lone: bool) -> bool {
        match self {
            Post::Matrix { .. } => true,
            Post::None => !blank && !lone,
            _ => self.solves() && !blank,
        }
    }
}

/// A one-input operator's own post, which [`Post::Then`] simplifies
/// and expands after.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OneOp {
    /// [`Post::Abs`].
    Abs,
    /// [`Post::Sign`].
    Sign,
    /// [`Post::Floor`].
    Floor,
    /// [`Post::Ceil`].
    Ceil,
    /// [`Post::RoundDecimals`].
    RoundDecimals(i32),
    /// [`Post::RoundDigits`].
    RoundDigits(i32),
    /// [`Post::SmallToZero`], its bits as two halves, low first, so that
    /// [`Post::Then`] keeps a [`SymKind`] its size.
    SmallToZero([u32; 2]),
}

impl OneOp {
    /// The post it stands for.
    fn post(self) -> Post {
        match self {
            OneOp::Abs => Post::Abs,
            OneOp::Sign => Post::Sign,
            OneOp::Floor => Post::Floor,
            OneOp::Ceil => Post::Ceil,
            OneOp::RoundDecimals(n) => Post::RoundDecimals(n),
            OneOp::RoundDigits(n) => Post::RoundDigits(n),
            OneOp::SmallToZero([lo, hi]) => {
                Post::SmallToZero(u64::from(lo) | (u64::from(hi) << 32))
            }
        }
    }
}

impl Post {
    /// An operator over math's simplify and expand after its own work:
    /// a full simplify then the expand, or a level's [`Post::Level`].
    pub fn normalized(simplify: Simplify, expand: bool) -> Post {
        match (simplify, expand) {
            (Simplify::Full, true) => Post::SimplifyExpand,
            (simplify, expand) => Post::of_level(simplify, expand),
        }
    }

    /// How far this, a `<math>`'s or an operator's post, simplifies, and
    /// whether it expands: the inverse of [`Post::normalized`].
    pub fn simplify_expand(self) -> (Simplify, bool) {
        match self {
            Post::Simplify => (Simplify::Full, false),
            Post::Expand => (Simplify::None, true),
            Post::SimplifyExpand => (Simplify::Full, true),
            Post::Level { level, expand } => (Simplify::Level(level), expand),
            _ => (Simplify::None, false),
        }
    }

    /// A one-input operator's post simplified and expanded after, as
    /// `simplify` and `expand` say; itself when neither does, or when it
    /// is no such post.
    pub fn then(self, simplify: Simplify, expand: bool) -> Post {
        if simplify == Simplify::None && !expand {
            return self;
        }
        let op = match self {
            Post::Abs => OneOp::Abs,
            Post::Sign => OneOp::Sign,
            Post::Floor => OneOp::Floor,
            Post::Ceil => OneOp::Ceil,
            Post::RoundDecimals(n) => OneOp::RoundDecimals(n),
            Post::RoundDigits(n) => OneOp::RoundDigits(n),
            Post::SmallToZero(bits) => OneOp::SmallToZero([bits as u32, (bits >> 32) as u32]),
            other => return other,
        };
        Post::Then {
            op,
            simplify,
            expand,
        }
    }

    /// `h` with this applied, by `engine`.
    pub fn apply(self, engine: &mut crate::sym::Engine, h: Handle) -> Handle {
        match self {
            Post::None => h,
            Post::Simplify => engine.simplify(h),
            Post::Expand => engine.expand(h),
            Post::SimplifyExpand => {
                let h = engine.simplify(h);
                engine.expand(h)
            }
            Post::Abs => engine.apply_numeric(h, "abs", f64::abs),
            Post::Sign => engine.apply_numeric(h, "sign", sign),
            Post::Floor => {
                engine.apply_numeric(h, "floor", |v| near_integer(v).unwrap_or(v.floor()))
            }
            Post::Ceil => engine.apply_numeric(h, "ceil", |v| near_integer(v).unwrap_or(v.ceil())),
            Post::RoundDecimals(n) => engine.round_decimals(h, n),
            Post::RoundDigits(n) => engine.round_digits(h, n),
            Post::SmallToZero(bits) => engine.small_to_zero(h, f64::from_bits(bits)),
            Post::ComparePair(opts) => engine.compare_pair(h, opts),
            Post::Then {
                op,
                simplify,
                expand,
            } => {
                let h = op.post().apply(engine, h);
                Post::normalized(simplify, expand).apply(engine, h)
            }
            Post::Shapes {
                vectors,
                intervals,
                simplify,
                expand,
            } => {
                let mut h = engine.normalize_shapes(h, vectors, intervals);
                if simplify {
                    h = engine.simplify(h);
                }
                if expand {
                    h = engine.expand(h);
                }
                h
            }
            Post::Level { level, expand } => {
                let h = if expand { engine.expand(h) } else { h };
                engine.simplify_level(h, level)
            }
            Post::NumberOverNumbers { simplify, expand } => {
                Post::normalized(simplify, expand).apply(engine, h)
            }
            Post::Matrix {
                rows,
                cols,
                simplify,
                expand,
                vectors,
                intervals,
            } => {
                let h = engine.matrix(h, rows, cols);
                let h = engine.normalize_shapes(h, vectors, intervals);
                Post::normalized(simplify, expand).apply(engine, h)
            }
            Post::Fraction => engine.as_fraction(h),
            Post::Measure => {
                let h = engine.simplify(h);
                engine.as_measure(h)
            }
            Post::Reduce {
                op,
                population,
                simplify,
                expand,
            } => {
                let h = engine.reduce_entries(h, op, population);
                Post::normalized(simplify, expand).apply(engine, h)
            }
        }
    }

    /// A math's post with its tuples made vectors and its pairs made
    /// intervals first, as asked (`createVectors`, `createIntervals`); the
    /// same when neither is.
    pub fn with_shapes(self, vectors: bool, intervals: bool) -> Post {
        if !vectors && !intervals {
            return self;
        }
        let (simplify, expand) = match self {
            Post::Simplify => (true, false),
            Post::Expand => (false, true),
            Post::SimplifyExpand => (true, true),
            _ => (false, false),
        };
        Post::Shapes {
            vectors,
            intervals,
            simplify,
            expand,
        }
    }
}

/// -1, 0 or 1 by the sign of `v`, as JavaScript's `Math.sign`.
fn sign(v: f64) -> f64 {
    if v == 0.0 { 0.0 } else { v.signum() }
}

/// The integer `v` is within roundoff of (relative 1e-15), as the current
/// core's `<floor>` and `<ceil>` take one.
fn near_integer(v: f64) -> Option<f64> {
    let r = v.round();
    ((r - v).abs() < 1e-15 * v.abs()).then_some(r)
}

/// What a matrix is made of ([`SymKind::MatrixFit`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MatrixBy {
    /// Its rows, each a list of entries.
    Rows,
    /// Its columns, each a list of entries.
    Columns,
    /// One math, read as a matrix.
    Whole,
}

/// What a symbolic operator does with a value's entries
/// ([`SymKind::entries`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entries {
    /// Nothing an inverse passes entry by entry.
    None,
    /// Makes a value of its inputs from `from` on, an entry each; its
    /// inverse writes those that change.
    Makes {
        /// Whether an item of the value is one of them; a tuple is one
        /// item, whole.
        list: bool,
        /// The first input that is an entry.
        from: usize,
    },
    /// Takes one entry of input 0, or one item of the list it is, which its
    /// inverse replaces.
    Takes {
        /// An item of a list: a tuple, whole, is one.
        item: bool,
    },
    /// Holds the entries of input 0, its inverse those that change.
    Keeps,
}

impl SymKind {
    /// Whether it reads a text as LaTeX, as a math.
    pub fn reads_latex(&self) -> bool {
        matches!(
            self,
            SymKind::LatexAsMath | SymKind::TextAsMathIn(TextRead { latex: true, .. })
        )
    }

    /// How many cells it writes: [`SAMPLES`] for a sampler, else 1.
    pub fn n_out(self) -> usize {
        match self {
            SymKind::Sample
            | SymKind::SampleTape { .. }
            | SymKind::SampleQuadratic
            | SymKind::SampleFunction
            | SymKind::SampleBezier { .. } => SAMPLES,
            SymKind::Order { n, .. } => n as usize,
            SymKind::Tally { k, .. } => k as usize,
            SymKind::TallyDistinct { n, .. } => 1 + 2 * n as usize,
            SymKind::PackLists { n, .. } => n as usize,
            SymKind::LineCoeffs | SymKind::FitPoints => 3,
            SymKind::RowAnchor => 2,
            SymKind::IterateFunction { n } => 1 + n as usize,
            SymKind::IntervalEnds { vars, .. } => 4 * vars as usize,
            SymKind::PanelLayout { n } => 2 * n as usize + 3,
            SymKind::ParseLength
            | SymKind::OnFunction { .. }
            | SymKind::NearestOnCurve
            | SymKind::NearestOnSpline { .. } => 2,
            SymKind::MatchPattern => 2,
            SymKind::PeriodicSet { .. } => 3,
            SymKind::Interpolate { pieces, .. } => {
                crate::sym::interpolate::HEAD_OUT
                    + crate::sym::interpolate::PIECE_OUT * pieces as usize
            }
            _ => 1,
        }
    }

    /// Whether it reads only its input's shape, how many entries it has or
    /// whether it is the blank, which no write goes through.
    pub fn shape_only(self) -> bool {
        matches!(
            self,
            SymKind::Count | SymKind::CoordCount | SymKind::ListCount | SymKind::IsBlank { .. }
        )
    }

    /// Whether it reads its inputs after the first only as a fallback for
    /// a blank first: a math's entries as a list read its number only
    /// where it was lowered to one (#2987), so a write to the math reaches
    /// it along one path (ADR 0026). A math's text reads its value only
    /// where it has no expression, and a number's reads its value alone,
    /// input 0 and 1 both; the display settings after say how to write
    /// it: a text written to it reaches its source once (#3613). So a
    /// lowered math's text as written says how to show its value.
    pub fn reads_fallback(self) -> bool {
        matches!(
            self,
            SymKind::EntriesList
                | SymKind::EntriesVector
                | SymKind::AsMatrix
                | SymKind::MatrixLines { .. }
                | SymKind::MathText { .. }
                | SymKind::NumberAsWritten { .. }
        )
    }

    /// What it does with the entries of a value, for the count of the
    /// paths a request takes ([`Entries`], ADR 0026, amended).
    pub fn entries(self) -> Entries {
        match self {
            SymKind::ListOf { .. } => Entries::Makes {
                list: true,
                from: 0,
            },
            SymKind::Tuple { .. } => Entries::Makes {
                list: false,
                from: 0,
            },
            SymKind::LiveList {
                width: 1, bracket, ..
            } => Entries::Makes {
                list: bracket == crate::sym::Bracketed::None,
                from: 1,
            },
            SymKind::ListItem => Entries::Takes { item: true },
            SymKind::Entry | SymKind::EntryInside { .. } | SymKind::CoordEntry { .. } => {
                Entries::Takes { item: false }
            }
            SymKind::ListAtMost { .. } | SymKind::PointInSpace => Entries::Keeps,
            _ => Entries::None,
        }
    }

    /// The input positions its inverse may write: `Evaluate`'s expression,
    /// and those of the operators below that invert.
    pub fn writes(self) -> u64 {
        match self {
            SymKind::Evaluate | SymKind::Coordinate | SymKind::EntryNumber => 1,
            // The point asked, whichever coordinate is.
            SymKind::OnFunction { .. } => 0b11,
            SymKind::Subset {
                part: crate::sym::SubsetPart::Value,
                ..
            } => 1,
            SymKind::Entry
            | SymKind::EntryInside { .. }
            | SymKind::CoordEntry { .. }
            | SymKind::ListItem
            | SymKind::PointInSpace
            | SymKind::ListAtMost { .. } => 1,
            // A line's coefficients write the equation they are read from
            // (#4102).
            SymKind::LineCoeffs => 1,
            // A math's entries as a list write its expression (#2987).
            SymKind::EntriesList | SymKind::EntriesVector => 1,
            // A math read as a matrix, or its rows or columns, writes its
            // expression, its shape kept (#2987).
            SymKind::AsMatrix | SymKind::MatrixLines { .. } => 1,
            SymKind::MatrixSize {
                remembers: true, ..
            } => 0b11,
            SymKind::MatrixSize { .. } | SymKind::FractionPart { .. } => 1,
            // A fraction input's value writes its two boxes (#4905).
            SymKind::FractionOf => 0b11,
            // A made row's anchor, the sort's list of them (#4378).
            SymKind::RowAnchor => 1,
            // A matrix input's boxes, not its size (#4549).
            SymKind::Grid => !0b11,
            // A text substitute's value, to its text (#5360).
            SymKind::Substitute { .. }
            | SymKind::SubstituteText
            | SymKind::Normalize { .. }
            | SymKind::NormalizeBy { .. }
            | SymKind::SimplifyAssuming { .. } => 1,
            // The value written, to what is shown where it isn't blank
            // (VALUES-2.5, #4492).
            SymKind::MathOnBlank | SymKind::TextOnBlank => 1,
            // The list asked, to the one it is (#3695).
            SymKind::EmptyIfMissing { text: false } => 1,
            // A `<text>`'s content of one text is that text
            // (INTERACTION-2.2).
            SymKind::JoinWith {
                n: 1,
                kinds: 0,
                sep: crate::program::texts::Sep::Spaced,
            } => 1,
            // The text the number written shows as (#4452).
            SymKind::TextAsNumber { .. } => 1,
            // A math's text or LaTeX writes its expression (#2987).
            SymKind::MathText { number: false, .. } => 1,
            // A number's text writes its value, input 1 (#3613).
            SymKind::MathText {
                number: true,
                latex: false,
                ..
            } => 0b10,
            // A text read as math writes the text of the math asked: a
            // spreadsheet's cell read as math (#3444, SAVING-2.1); one read
            // as LaTeX, its LaTeX.
            SymKind::TextAsMath
            | SymKind::TextAsMathIn(_)
            | SymKind::TextListAsMath
            | SymKind::LatexAsMath => 1,
            // LaTeX in delimiters writes the LaTeX (#4375).
            SymKind::DelimitedLatex => 1,
            // Quoted text writes the text between the quotes (#5791).
            SymKind::QuotedText { .. } => 1,
            // The word asked, true or false, to the boolean (#3552).
            SymKind::BooleanWord { .. } => 1,
            // A control direction's word and code, each to the other.
            SymKind::DirectionWord | SymKind::DirectionCode | SymKind::SubstitutePostOf { .. } => 1,
            // The text or the math at the place asked, to what it reads.
            SymKind::TextPlace { .. } | SymKind::MathPlace { .. } | SymKind::NumberPlace { .. } => {
                1
            }
            // The place of the text asked, to the place it reads.
            SymKind::PlaceText { .. } | SymKind::PlaceMath { .. } => 1,
            // The texts named, joined, to what it reads.
            SymKind::TextItemsNamed { .. } => 1,
            // A text that is one list writes each item (text.change).
            SymKind::Join { writes: true, .. } => u64::MAX,
            // The places of the texts named, to the ranks.
            SymKind::TextsRanked { n, .. } => u64::MAX >> (64 - u32::from(n).clamp(1, 64)),
            // A list of texts joined writes each it joins.
            SymKind::TextListJoin { .. } => u64::MAX,
            // A `<math>` of its entries writes each (ADR 0064 §1).
            SymKind::Tuple { .. } | SymKind::ListOf { .. } => u64::MAX,
            // A list joining lists writes each entry and each list its
            // items, at the count it holds (#4106).
            SymKind::ListJoin { writes: true, .. } | SymKind::Bracketed { .. } => u64::MAX,
            // A capped list read whole writes its live entries, never its
            // live length (#3892).
            // Nor the flag that says its brackets.
            SymKind::LiveList {
                n,
                width: 1,
                bracket: Bracketed::Angled,
                ..
            } => !1 & !(1u64.checked_shl(u32::from(n) + 1).unwrap_or(0)),
            SymKind::LiveList { width: 1, .. } => !1,
            // A number read as math writes the number it evaluates to.
            SymKind::NumberAsMath { writes: true, .. } => 1,
            // Its value, or its formula where the math is no number.
            SymKind::NumberAsWritten { .. } => 0b11,
            // Never what fills it, nor how many entries a line has.
            SymKind::MatrixFit { lines, .. } => match lines {
                0..63 => u64::MAX << (lines + 1),
                _ => 0,
            },
            // A `<matrix>` of its entries writes each (ADR 0060).
            SymKind::Instantiate {
                post: Post::Matrix { .. },
                ..
            } => u64::MAX,
            // A `<math>` of maths and references writes the one it is
            // solved for, each entry of a tuple on its own.
            SymKind::Instantiate { post, .. } if post.writes_through(false, false) => u64::MAX,
            _ => 0,
        }
    }

    /// Whether the output is a string id (a text cell): a join's.
    pub fn makes_text(self) -> bool {
        matches!(
            self,
            SymKind::Join { .. }
                | SymKind::JoinWith { .. }
                | SymKind::BooleanWord { .. }
                | SymKind::DirectionWord
                | SymKind::Letters
                | SymKind::MathOperator
                | SymKind::TextChoice { .. }
                | SymKind::PlaceText { .. }
                | SymKind::TextsRanked { .. }
                | SymKind::SizeText { .. }
                | SymKind::TextOnBlank
                | SymKind::Lorem
                | SymKind::EmptyText
                | SymKind::EmptyIfMissing { text: true }
                // math-operators group
                | SymKind::SubstituteText
                | SymKind::SplitPiece
                | SymKind::GroupedText
                | SymKind::SplitJoined
                | SymKind::Pluralized { .. }
                | SymKind::TextListJoin { .. }
                | SymKind::MathText { .. }
                | SymKind::NotationText { .. }
                | SymKind::DelimitedLatex
                | SymKind::QuotedText { .. }
                | SymKind::DelimitedText
                | SymKind::OdeLatex { .. }
                | SymKind::StyleText { .. }
                | SymKind::SheetEvaluated
        ) || matches!(self, SymKind::Chem { f, .. } if f.makes_text())
            || matches!(self, SymKind::TableSetting(read) if read.makes_text())
    }

    /// Whether it is told what each input holds when it is bound
    /// ([`SymKind::typed`]): one that reads text, and a tuple, whose
    /// inputs may be numbers or math cells.
    pub fn reads_kinds(self) -> bool {
        self.reads_text()
            || matches!(
                self,
                SymKind::Tuple { .. }
                    | SymKind::ListOf { .. }
                    | SymKind::ListJoin { .. }
                    | SymKind::Bracketed { .. }
                    | SymKind::LiveList { .. }
                    | SymKind::OdeSolution { .. }
                    | SymKind::PeriodicSet { .. }
            )
    }

    /// Whether it makes math of a number it reads, as the current core's
    /// math holds it: of `1/2`, the fraction (ADR 0141).
    pub(crate) fn makes_math_of_numbers(self) -> bool {
        matches!(
            self,
            SymKind::Instantiate { .. }
                | SymKind::InstantiateBlank { .. }
                | SymKind::NumberAsMath { symbolic: true, .. }
                | SymKind::NumberAsWritten { symbolic: true }
                | SymKind::Tuple { .. }
                | SymKind::ListOf { .. }
                | SymKind::LiveList { .. }
                | SymKind::ListJoin { .. }
                | SymKind::MathText { number: false, .. }
        )
    }

    /// Whether it reads text inputs: a join, an order, a text equality.
    pub fn reads_text(self) -> bool {
        matches!(
            self,
            SymKind::Join { .. }
                | SymKind::JoinWith { .. }
                | SymKind::BooleanWord { .. }
                | SymKind::DirectionWord
                | SymKind::DirectionCode
                | SymKind::SubstitutePostOf { .. }
                | SymKind::NormalizeBy { .. }
                | SymKind::Order { .. }
                | SymKind::Tally { .. }
                | SymKind::TallyDistinct { .. }
                | SymKind::TextFind { .. }
                | SymKind::TextEquals { .. }
                | SymKind::EmptyIfMissing { text: true }
                | SymKind::TextListEquals { .. }
                | SymKind::TextChoice { .. }
                | SymKind::SizeText { .. }
                | SymKind::TableSetting(_)
                | SymKind::PanelLayout { .. }
                | SymKind::ParseLength
                | SymKind::TextPlace { .. }
                | SymKind::PlaceText { .. }
                | SymKind::TextsRanked { .. }
                | SymKind::TextItemsNamed { .. }
                | SymKind::SheetEvaluated
                | SymKind::TextOnBlank
                | SymKind::TextNumber
                | SymKind::TextAsNumber { .. }
                | SymKind::TextAsMath
                | SymKind::TextAsMathIn(_)
                | SymKind::TextListAsMath
                | SymKind::ShownTextAsMath
                | SymKind::EntryAsMath { .. }
                | SymKind::LatexAsMath
                | SymKind::TextLength
                | SymKind::HasLatex
                | SymKind::Letters
                | SymKind::LetterNumber
                | SymKind::LettersLowercase
                | SymKind::MathOperator
                // It reads none, but runs where text is made.
                | SymKind::Lorem
                | SymKind::EmptyText
                | SymKind::Chem { .. }
                // math-operators group
                | SymKind::SubstituteText
                | SymKind::SplitCount { .. }
                | SymKind::SplitPiece
                | SymKind::GroupedText
                | SymKind::SplitJoined
                | SymKind::Pluralized { .. }
                | SymKind::TextListJoin { .. }
                | SymKind::MathText { .. }
                | SymKind::NotationText { .. }
                | SymKind::DelimitedLatex
                | SymKind::QuotedText { .. }
                | SymKind::DelimitedText
                | SymKind::OdeLatex { .. }
        )
    }

    /// This kind told what its inputs hold (`types`, in order), when it
    /// reads text ([`SymKind::reads_text`]) or is a tuple of numbers and
    /// math cells ([`SymKind::reads_kinds`]); else itself.
    pub fn typed(self, types: impl Iterator<Item = crate::program::ValueType>) -> SymKind {
        self.with_kinds(crate::program::texts::kinds_of(types))
    }

    /// [`Self::typed`], told `told`: a kinds mask, or for an operator of
    /// more inputs than one holds, where the engine keeps theirs
    /// ([`Engine::keep_kinds`](crate::sym::Engine::keep_kinds)).
    pub(crate) fn with_kinds(mut self, told: u128) -> SymKind {
        if let SymKind::Join { kinds, .. }
        | SymKind::Order { kinds, .. }
        | SymKind::Tally { kinds, .. }
        | SymKind::TallyDistinct { kinds, .. }
        | SymKind::TextFind { kinds, .. }
        | SymKind::Tuple { kinds, .. }
        | SymKind::ListOf { kinds, .. }
        | SymKind::ListJoin { kinds, .. }
        | SymKind::Bracketed { kinds, .. }
        | SymKind::LiveList { kinds, .. }
        | SymKind::PeriodicSet { kinds }
        | SymKind::JoinWith { kinds, .. }
        | SymKind::OdeSolution { kinds, .. }
        | SymKind::OdeLatex { kinds, .. } = &mut self
        {
            *kinds = told;
        }
        self
    }

    /// What makes the tuple of the `n` coordinates a point or a vector can
    /// have of those it has (#2989), its brackets as a flag says where
    /// `angled` (#3428).
    pub(crate) fn live_coords(n: usize, angled: bool) -> SymKind {
        SymKind::LiveList {
            n: crate::limits::two_bytes(n),
            width: 1,
            bracket: match angled {
                true => Bracketed::Angled,
                false => Bracketed::Alone(crate::sym::Shape::Tuple),
            },
            kinds: 0,
        }
    }

    /// Whether output `k`, past the first, is an expression handle too: a
    /// periodic set's listing, a spline's knots and its coefficients, an
    /// iterate's entries.
    pub(crate) fn makes_math_at(self, k: u8) -> bool {
        matches!(
            (self, k),
            (SymKind::PeriodicSet { .. }, 2)
                | (SymKind::Interpolate { .. }, 1 | 2)
                | (SymKind::IterateFunction { .. }, _)
        )
    }

    /// Whether the output is an expression handle (a math cell).
    pub fn makes_math(self) -> bool {
        matches!(
            self,
            SymKind::Instantiate { .. }
                | SymKind::PlaceMath { .. }
                | SymKind::Derivative
                | SymKind::ClampFunction
                | SymKind::WrapFunctionPeriodic
                | SymKind::DerivativeBy
                | SymKind::Applied
                | SymKind::Within { .. }
                | SymKind::Unapplied
                | SymKind::Subset { .. }
                | SymKind::Entry
                | SymKind::EntryInside { .. }
                | SymKind::CoordEntry { .. }
                | SymKind::ListItem
                | SymKind::PointInSpace
                | SymKind::ListAtMost { .. }
                | SymKind::LineEquation { .. }
                | SymKind::SlopeIntercept
                | SymKind::NumberAsMath { .. }
                | SymKind::NumberAsWritten { .. }
                | SymKind::MathNumber
                | SymKind::AsWritten
                | SymKind::MaskList
                | SymKind::Extrema { .. }
                | SymKind::BezierPoints { .. }
                | SymKind::MergeExtrema
                | SymKind::Grid
                | SymKind::ListOfMath
                | SymKind::ListOfShown
                | SymKind::ChartData { .. }
                | SymKind::ListOfProducts { .. }
                | SymKind::ListAmong { .. }
                | SymKind::EmptyIfMissing { text: false }
                | SymKind::ListJoin { .. }
                | SymKind::Bracketed { .. }
                | SymKind::LiveList { .. }
                | SymKind::SequenceTerm
                | SymKind::SequenceTermsLeft { count: false, .. }
                | SymKind::SubstituteFunction { .. }
                | SymKind::IterateFunction { .. }
                | SymKind::Pack { .. }
                | SymKind::Domains { .. }
                | SymKind::Column { .. }
                | SymKind::Tuple { .. }
                | SymKind::ListOf { .. }
                | SymKind::FractionPart { .. }
                | SymKind::FractionOf
                | SymKind::TextAsMath
                | SymKind::TextAsMathIn(_)
                | SymKind::TextListAsMath
                | SymKind::ShownTextAsMath
                | SymKind::EntryAsMath { .. }
                | SymKind::LatexAsMath
                | SymKind::PiecewiseCases
                | SymKind::PiecewiseDrawn
                | SymKind::PiecewisePieces
                | SymKind::PiecesIn
                | SymKind::ExtractMath { .. }
                | SymKind::SimplifyAssuming { .. }
                | SymKind::Normalize { .. }
                | SymKind::NormalizeBy { .. }
                | SymKind::MathOnBlank
                // Its first output, the set; the second a number; the
                // third its listing.
                | SymKind::PeriodicSet { .. }
                // Its first output, the pieces as one value (ADR 0061),
                // which an evaluation reads (ADR 0081).
                | SymKind::Interpolate { .. }
                // math-operators group
                | SymKind::SolveEquations
                | SymKind::Substitute { .. }
                | SymKind::SetToList
                | SymKind::EntriesList
                | SymKind::EntriesVector
                | SymKind::AsMatrix
                | SymKind::MatrixSizeList
                | SymKind::MatrixLines { .. }
                | SymKind::MatrixFit { .. }
                | SymKind::Eigen
                // Its first output, the matches.
                | SymKind::MatchPattern
                | SymKind::OdeSolution { .. }
        ) || matches!(self, SymKind::Chem { f, .. } if f.makes_math())
    }
}

crate::index::index_type! {
    /// A position in [`Program::tapes`](crate::program::Program::tapes): a compiled curve.
    pub struct TapeIdx;
}

crate::index::index_type! {
    /// A position in [`Program::instrs`](crate::program::Program::instrs): an instruction, by where it stands
    /// in the schedule. `NONE` is "no instruction" (an essential cell or a
    /// constant has no producer).
    pub struct InstrIdx;
}

crate::index::index_type! {
    /// A position in [`Program::operands`](crate::program::Program::operands), where a vector or symbolic
    /// instruction's input cells are parked: an index into that list, never
    /// into the cells.
    pub struct OperandIdx;
}

crate::index::index_type! {
    /// A position in a program's symbolic memo ([`SymState`](crate::program::SymState)), where a
    /// symbolic instruction keeps the input values it last ran on and its
    /// outputs.
    pub struct MemoIdx;
}

crate::index::index_type! {
    /// A position in [`Program::syms`](crate::program::Program::syms): a symbolic instruction's kind and
    /// memo.
    pub struct SymIdx;
}

/// A position in [`Program::vecs`](crate::program::Program::vecs), the program's distinct vector operators. A
/// `u16`, so that [`Op::Vec`] fits an instruction of 16 bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VecIdx(u16);

impl VecIdx {
    /// The position, as a `usize`.
    pub fn index(self) -> usize {
        self.0 as usize
    }
}

/// What a symbolic instruction runs: its kind, and where its memo starts
/// (the `n + n_out` entries it keeps in [`SymState`](crate::program::SymState)).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SymEntry {
    /// What it computes.
    pub kind: SymKind,
    /// Where its memo entries start.
    pub memo: MemoIdx,
}

/// What a build parks for the operators it binds: the operand list a program
/// keeps, the symbolic instructions' kinds and the distinct vector operators,
/// which an [`Op`] names by index, and how much of the symbolic memo its
/// instructions take.
#[derive(Debug, Clone, Default)]
pub struct Operands {
    /// The input cells of every vector and symbolic instruction, each run
    /// contiguous; an [`OperandIdx`] points into it.
    pub cells: Vec<CellIdx>,
    /// The symbolic instructions, by [`SymIdx`].
    pub syms: Vec<SymEntry>,
    /// The distinct vector operators, by [`VecIdx`].
    pub vecs: Vec<VecOp>,
    vec_ids: crate::fx::HashMap<VecOp, VecIdx>,
    /// How many memo entries the symbolic instructions take in all.
    pub memo_len: usize,
}

impl Operands {
    /// `op`'s position in `vecs`, added if new.
    fn intern(&mut self, op: VecOp) -> VecIdx {
        let n = self.vecs.len();
        *self.vec_ids.entry(op).or_insert_with(|| {
            self.vecs.push(op);
            VecIdx(u16::try_from(n).expect("more distinct vector operators than a u16 holds"))
        })
    }
}

/// One instruction: the cell it writes and the operator that computes it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Instr {
    /// The cell it writes; with several outputs, the first of their run.
    pub out: CellIdx,
    /// The operator, bound to its inputs.
    pub op: Op,
}

// A symbolic operator's entry in its program table: a variant with more
// fields takes them in less room, or grows every entry.
const _: () = assert!(std::mem::size_of::<SymKind>() == 32);

// Four instructions to a cache line: what the tick walks. A variant that
// needs more goes in a program table (`Operands`), as `Vec` and `Sym` do.
const _: () = assert!(std::mem::size_of::<Instr>() == 16);

/// A list a chart's drawing chooses ([`SymKind::ChartData`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChartDatum {
    /// A histogram's cut points, each bin `[a, b)`, or with `right`
    /// `(a, b]`.
    BinEdges {
        /// Whether a bin holds its upper cut point.
        right: bool,
    },
    /// How many of its values fall in each of those bins.
    BinCounts {
        /// Whether a bin holds its upper cut point.
        right: bool,
    },
    /// The values a box plot draws beyond its whiskers: more than one and
    /// a half interquartile ranges past the nearer quartile, in order.
    Outliers,
}

impl OpSpec {
    /// This instruction with the words it makes, if any, those at `place`
    /// of the document's ([`Words::at`](crate::Words)).
    pub(crate) fn in_language(self, place: u16) -> OpSpec {
        match self {
            OpSpec::Sym(SymKind::BooleanWord { local: Some(_) }) => {
                OpSpec::Sym(SymKind::BooleanWord { local: Some(place) })
            }
            OpSpec::Sym(SymKind::Chem { f, .. }) => OpSpec::Sym(SymKind::Chem { f, words: place }),
            other => other,
        }
    }

    /// How many inputs the operator reads; `usize::MAX` for one that takes
    /// any number (`accepts`).
    pub const fn arity(&self) -> usize {
        if let Some(n) = self.scalar_arity() {
            return n;
        }
        match self {
            OpSpec::Vec(v) => v.n_in(),
            OpSpec::Sym(
                SymKind::Instantiate { .. }
                | SymKind::InstantiateBlank { .. }
                | SymKind::SampleTape { .. }
                | SymKind::StyleText { .. }
                | SymKind::MathText { .. },
            ) => usize::MAX,
            OpSpec::Sym(
                SymKind::IsBlank { .. }
                | SymKind::Evaluate
                | SymKind::Coordinate
                | SymKind::EntryNumber
                | SymKind::Derivative
                | SymKind::Count
                | SymKind::IsTrue
                | SymKind::CoordCount
                | SymKind::ListCount
                | SymKind::ListAtMost { .. }
                | SymKind::NumberAsMath { .. }
                | SymKind::MaskList,
            ) => 1,
            OpSpec::Sym(SymKind::MathNumber) => 2,
            OpSpec::Sym(SymKind::MathIs { .. }) => 3,
            OpSpec::Sym(SymKind::AsWritten | SymKind::NumberAsWritten { .. }) => 3,
            OpSpec::Sym(SymKind::LineMath { coeffs: true, .. }) => 3,
            OpSpec::Sym(SymKind::SlopeIntercept | SymKind::LineMath { .. }) => 4,
            OpSpec::Sym(SymKind::LineEquation { coeffs }) => {
                if *coeffs {
                    9
                } else {
                    6
                }
            }
            OpSpec::Sym(SymKind::EvalAt | SymKind::Equals | SymKind::EqualsSyntax) => 2,
            OpSpec::Sym(SymKind::Sample) => 3,
            OpSpec::Sym(SymKind::ClampFunction | SymKind::WrapFunctionPeriodic) => 4,
            OpSpec::Sym(SymKind::SampleQuadratic) => 5,
            OpSpec::Sym(
                SymKind::Join { n, .. } | SymKind::JoinWith { n, .. } | SymKind::Order { n, .. },
            ) => *n as usize,
            OpSpec::Sym(SymKind::Tally { n, k, .. }) => *n as usize + *k as usize,
            OpSpec::Sym(SymKind::PackLists { n, lists, .. }) => *n as usize + 2 * *lists as usize,
            OpSpec::Sym(SymKind::TallyDistinct { n, .. } | SymKind::TextFind { n, .. }) => {
                *n as usize
            }
            OpSpec::Sym(
                SymKind::EvalFunction
                | SymKind::EvalIterate
                | SymKind::Applied
                | SymKind::NearestAlong { .. }
                | SymKind::OnFunction { .. }
                | SymKind::SampleFunction
                | SymKind::SampleBezier { .. }
                | SymKind::NearestOnSpline { .. }
                | SymKind::BezierEnds { .. },
            ) => usize::MAX,
            OpSpec::Sym(SymKind::NearestOnCurve) => 6 + 2 * (DOMAIN_CELLS + PIECE_CELLS),
            // With the allowed error its third operand (#5580).
            OpSpec::Sym(SymKind::Compare { opts }) if opts.error_from_arg => 3,
            OpSpec::Sym(
                SymKind::DerivativeBy
                | SymKind::Subset { .. }
                | SymKind::Compare { .. }
                | SymKind::SetRelation { .. }
                | SymKind::Entry
                | SymKind::EntryInside { .. }
                | SymKind::CoordEntry { .. }
                | SymKind::ListItem
                | SymKind::PointInSpace,
            ) => 2,
            OpSpec::Sym(SymKind::Extrema { .. } | SymKind::BezierPoints { .. }) => usize::MAX,
            OpSpec::Sym(
                SymKind::PiecewiseCases | SymKind::PiecewiseDrawn | SymKind::PiecewisePieces,
            ) => usize::MAX,
            OpSpec::Sym(SymKind::MergeExtrema) => 2,
            OpSpec::Sym(SymKind::ChartData {
                datum: ChartDatum::Outliers,
            }) => 1,
            OpSpec::Sym(SymKind::ChartData { .. }) => 2,
            OpSpec::Sym(SymKind::ChartBound { .. } | SymKind::ChartSeriesSeen { .. }) => usize::MAX,
            OpSpec::Sym(SymKind::Interpolate { n, .. }) => {
                3 + INTERPOLATE_POINT_CELLS * *n as usize
            }
            OpSpec::Sym(SymKind::Grid) => usize::MAX,
            OpSpec::Sym(
                SymKind::ListOfMath | SymKind::ListOfShown | SymKind::ListOfProducts { .. },
            ) => usize::MAX,
            OpSpec::Sym(SymKind::MatrixSize { remembers, .. }) => 1 + 2 * *remembers as usize,
            OpSpec::Sym(SymKind::FractionPart { .. }) => 1,
            OpSpec::Sym(SymKind::FractionOf) => 2,
            OpSpec::Sym(SymKind::RowAnchor) => 2,
            OpSpec::Sym(SymKind::TextEquals { .. }) => 2,
            OpSpec::Sym(SymKind::TextListEquals { typed, n, .. }) => {
                (if *typed == 0 { 1 } else { *typed as usize }) + *n as usize
            }
            OpSpec::Sym(SymKind::TextChoice { n }) => 2 + 2 * *n as usize,
            OpSpec::Sym(SymKind::TextPlace { n }) => 1 + *n as usize,
            OpSpec::Sym(SymKind::PlaceText { n } | SymKind::PlaceMath { n }) => 2 + *n as usize,
            OpSpec::Sym(SymKind::TextItemsNamed { n, ordered, .. }) => {
                1 + (1 + *ordered as usize) * *n as usize
            }
            OpSpec::Sym(SymKind::TextsRanked { n, ordered }) => {
                (2 + *ordered as usize) * *n as usize
            }
            OpSpec::Sym(SymKind::TextListJoin { n, .. }) => *n as usize,
            OpSpec::Sym(SymKind::SheetEvaluated) => 3,
            OpSpec::Sym(SymKind::SizeText { .. }) => 2,
            OpSpec::Sym(SymKind::TableSetting(read)) => read.n_in(),
            OpSpec::Sym(SymKind::PanelLayout { .. }) => 11,
            OpSpec::Sym(SymKind::ParseLength) => 1,
            OpSpec::Sym(SymKind::MathPlace { n }) => 1 + *n as usize,
            OpSpec::Sym(SymKind::NumberPlace { n }) => 1 + *n as usize,
            OpSpec::Sym(SymKind::TextOnBlank) => 2,
            OpSpec::Sym(SymKind::TextNumber) => 1,
            OpSpec::Sym(SymKind::TextAsNumber { .. }) => 1,
            OpSpec::Sym(SymKind::TextAsMath | SymKind::TextAsMathIn(_)) => 1,
            OpSpec::Sym(SymKind::BooleanWord { .. }) => 1,
            OpSpec::Sym(SymKind::DirectionWord | SymKind::DirectionCode) => 1,
            OpSpec::Sym(SymKind::TextListAsMath) => 1,
            OpSpec::Sym(SymKind::ShownTextAsMath) => 1,
            OpSpec::Sym(SymKind::EntryAsMath { .. }) => 4,
            OpSpec::Sym(SymKind::LatexAsMath) => 1,
            OpSpec::Sym(SymKind::NotationText { .. }) => 1,
            OpSpec::Sym(SymKind::DelimitedLatex) => 1,
            OpSpec::Sym(SymKind::QuotedText { .. }) => 1,
            OpSpec::Sym(SymKind::DelimitedText) => 1,
            OpSpec::Sym(SymKind::TextLength) => 1,
            OpSpec::Sym(SymKind::HasLatex) => 1,
            OpSpec::Sym(SymKind::Letters) => 2,
            OpSpec::Sym(SymKind::LetterNumber) => 1,
            OpSpec::Sym(SymKind::LettersLowercase) => 1,
            OpSpec::Sym(SymKind::Lorem) => 7,
            OpSpec::Sym(SymKind::EmptyText) => 0,
            OpSpec::Sym(SymKind::ExtractMath { .. }) => 2,
            OpSpec::Sym(SymKind::MathOperator | SymKind::Unapplied) => 1,
            OpSpec::Sym(SymKind::SimplifyAssuming { .. }) => 2,
            OpSpec::Sym(SymKind::Normalize { .. }) => 1,
            OpSpec::Sym(SymKind::NormalizeBy { .. }) => 2,
            OpSpec::Sym(SymKind::MathOnBlank) => 3,
            OpSpec::Sym(SymKind::PiecesIn) => 4,
            OpSpec::Sym(SymKind::SubstituteFunction { k, .. }) => 10 + *k as usize,
            OpSpec::Sym(SymKind::Within { k }) => 2 + *k as usize,
            OpSpec::Sym(SymKind::IterateFunction { .. }) => 11,
            OpSpec::Sym(SymKind::Pack { n } | SymKind::IntervalEnds { n, .. }) => *n as usize,
            OpSpec::Sym(SymKind::Domains { n }) => 4 * *n as usize,
            OpSpec::Sym(SymKind::Column { .. }) => 1,
            OpSpec::Sym(
                SymKind::Tuple { n, .. }
                | SymKind::ListOf { n, .. }
                | SymKind::ListJoin { n, .. }
                | SymKind::Bracketed { n, .. },
            ) => *n as usize,
            OpSpec::Sym(SymKind::LiveList {
                n, width, bracket, ..
            }) => 1 + *n as usize * *width as usize + matches!(bracket, Bracketed::Angled) as usize,
            OpSpec::Sym(SymKind::MatrixFit {
                by,
                rows,
                cols,
                lines,
                width,
                sized,
            }) => {
                let held = match by {
                    MatrixBy::Whole => {
                        let (rows, cols) = (*rows as usize, *cols as usize);
                        2 + (rows + (rows == 0) as usize) * (cols + (cols == 0) as usize)
                    }
                    MatrixBy::Rows | MatrixBy::Columns => {
                        1 + *lines as usize * (1 + *width as usize)
                    }
                };
                held + if *sized { 2 } else { 0 }
            }
            OpSpec::Sym(SymKind::LineCoeffs) => 3,
            OpSpec::Sym(SymKind::FitPoints) => 1,
            OpSpec::Sym(SymKind::SequenceTerm) => 3,
            OpSpec::Sym(SymKind::SequenceTermsLeft { n_exclude, count }) => {
                3 + *n_exclude as usize + !*count as usize
            }
            OpSpec::Sym(SymKind::Chem { f, .. }) => f.arity(),
            // math-operators group
            OpSpec::Sym(SymKind::SolveEquations) => 5,
            OpSpec::Sym(SymKind::Substitute { .. }) => 3,
            OpSpec::Sym(SymKind::SubstituteText) => 6,
            OpSpec::Sym(
                SymKind::SetToList
                | SymKind::ListAmong { .. }
                | SymKind::EmptyIfMissing { .. }
                | SymKind::EntriesList
                | SymKind::EntriesVector
                | SymKind::AsMatrix
                | SymKind::MatrixSizeList
                | SymKind::MatrixLines { .. }
                | SymKind::Eigen,
            ) => 1,
            OpSpec::Sym(SymKind::MatchPattern) => 9,
            OpSpec::Sym(SymKind::SameFactoring { opts }) => {
                if opts.flags_from_args {
                    6
                } else {
                    3
                }
            }
            OpSpec::Sym(SymKind::SubstitutePostOf { .. }) => 1,
            OpSpec::Sym(SymKind::SplitCount { .. }) => 1,
            OpSpec::Sym(SymKind::SplitPiece) => 3,
            OpSpec::Sym(SymKind::GroupedText) => 2,
            OpSpec::Sym(SymKind::SplitJoined) => 2,
            OpSpec::Sym(SymKind::Pluralized { .. }) => 3,
            OpSpec::Sym(SymKind::OdeSolution { n, .. }) => ODE_FIXED + 3 * *n as usize,
            OpSpec::Sym(SymKind::OdeLatex { n, tagged, .. }) => {
                ODE_FIXED + 3 * *n as usize + *tagged as usize
            }
            OpSpec::Sym(SymKind::PeriodicSet { .. }) => 6,
            _ => unreachable!(),
        }
    }

    /// Whether the operator can read `n` inputs: its arity, or any number
    /// for a template's leaves.
    pub const fn accepts(&self, n: usize) -> bool {
        match self {
            OpSpec::Sym(
                SymKind::Instantiate { .. }
                | SymKind::InstantiateBlank { .. }
                | SymKind::SampleTape { .. },
            ) => true,
            // A math's written text last, where it has one (#3471); no
            // `displayBlanks` where its value is never blank (`<argMax>`).
            OpSpec::Sym(SymKind::MathText { .. }) => n >= 7 && n <= 9,
            // A math, then, where it may be lowered to one, its number.
            OpSpec::Sym(
                SymKind::EntriesList
                | SymKind::EntriesVector
                | SymKind::AsMatrix
                | SymKind::MatrixLines { .. },
            ) => n == 1 || n == 2,
            // A coordinate's math, and in a plan the value it is where
            // it holds no math (a numeric math), which the build reads.
            OpSpec::Sym(SymKind::Coordinate) => n == 1 || n == 2,
            // A style number, then whether it is filled and its sides.
            OpSpec::Sym(SymKind::StyleText { .. }) => n >= 1 && n <= 3,
            // A domain and at least one piece, after the input or range.
            OpSpec::Sym(SymKind::EvalFunction | SymKind::EvalIterate) => {
                n > 1 + DOMAIN_CELLS && (n - 1 - DOMAIN_CELLS).is_multiple_of(PIECE_CELLS)
            }
            OpSpec::Sym(SymKind::NearestAlong { .. } | SymKind::OnFunction { .. }) => {
                n > 6 + DOMAIN_CELLS && (n - 6 - DOMAIN_CELLS).is_multiple_of(PIECE_CELLS)
            }
            OpSpec::Sym(SymKind::SampleFunction) => {
                n > 2 + DOMAIN_CELLS && (n - 2 - DOMAIN_CELLS).is_multiple_of(PIECE_CELLS)
            }
            OpSpec::Sym(
                SymKind::SampleBezier { ends: false, .. } | SymKind::BezierPoints { .. },
            ) => n >= 1 && (n - 1).is_multiple_of(BEZIER_POINT_CELLS),
            OpSpec::Sym(SymKind::NearestOnSpline { .. }) => {
                n >= 13 && (n - 13).is_multiple_of(BEZIER_POINT_CELLS)
            }
            OpSpec::Sym(SymKind::SampleBezier { .. } | SymKind::BezierEnds { .. }) => {
                n >= 7 && (n - 7).is_multiple_of(BEZIER_POINT_CELLS)
            }
            // The `xscale`, the domain and any number of pieces, each with
            // a cell more where it may be nested.
            OpSpec::Sym(SymKind::Extrema { of, .. }) => {
                let piece = match of {
                    crate::sym::extrema::Pieces::Nested => PIECE_CELLS + 1,
                    _ => PIECE_CELLS,
                };
                n > DOMAIN_CELLS && (n - 1 - DOMAIN_CELLS).is_multiple_of(piece)
            }
            OpSpec::Sym(SymKind::Applied) => n == 3 + DOMAIN_CELLS + PIECE_CELLS,
            // Its size, then any number of entries.
            OpSpec::Sym(SymKind::Grid) => n >= 2,
            // The four bounds and the bins, then two per series.
            OpSpec::Sym(SymKind::ChartBound { .. } | SymKind::ChartSeriesSeen { .. }) => {
                n >= 5 && (n - 5).is_multiple_of(2)
            }
            // Any number of entries, none included.
            OpSpec::Sym(
                SymKind::ListOfMath | SymKind::ListOfShown | SymKind::ListOfProducts { .. },
            ) => true,
            // The variable and any number of pieces.
            OpSpec::Sym(SymKind::PiecewiseCases | SymKind::PiecewiseDrawn) => {
                n >= 1 && (n - 1).is_multiple_of(PIECE_CELLS)
            }
            // Each with its `xScale`.
            OpSpec::Sym(SymKind::PiecewisePieces) => {
                n >= 1 && (n - 1).is_multiple_of(PIECE_CELLS + 1)
            }
            _ => self.arity() == n,
        }
    }

    /// How many cells the operator writes.
    pub fn n_out(&self) -> usize {
        match self {
            OpSpec::Vec(v) => v.n_out(),
            OpSpec::Sym(k) => k.n_out(),
            _ => 1,
        }
    }

    /// Bind to input cells. Vector and symbolic operators park their inputs
    /// in `operands`; a symbolic one also reserves a memo entry for each
    /// input and each output.
    pub fn bind(&self, inputs: &[CellIdx], operands: &mut Operands) -> Op {
        // The compile checks every planned operator (`compile::check_arity`);
        // one the build makes with the wrong count is a core bug, stopped
        // here with its name rather than at an index out of bounds.
        assert!(
            self.accepts(inputs.len()),
            "{self:?} bound to {} inputs",
            inputs.len()
        );
        let park = |operands: &mut Operands, leaves: &[CellIdx]| {
            let start = OperandIdx::new(operands.cells.len() as u32);
            operands.cells.extend_from_slice(leaves);
            (start, crate::limits::two_bytes(leaves.len()))
        };
        match *self {
            OpSpec::Sym(kind) => {
                let (start, n) = park(operands, inputs);
                let memo = MemoIdx::new(operands.memo_len as u32);
                operands.memo_len += n as usize + kind.n_out();
                let sym = SymIdx::from_index(operands.syms.len());
                operands.syms.push(SymEntry { kind, memo });
                Op::Sym(n, kind.n_out() as u8, sym, start)
            }
            OpSpec::Vec(v) => {
                let (start, n) = park(operands, inputs);
                Op::Vec(n, v.n_out() as u8, operands.intern(v), start)
            }
            _ => self.bind_scalar(inputs),
        }
    }
}

#[cfg(test)]
mod arity {
    use super::*;
    use crate::program::vector::{PairBy, Reflex, RegularBy, RigidOpts, VecOp};

    /// Every operator: the scalar ones, then every vector and symbolic one.
    fn every() -> Vec<OpSpec> {
        let mut ops = OpSpec::scalars();
        ops.extend([
            OpSpec::Vec(VecOp::Shape {
                n: 3,
                opts: RigidOpts::RIGID,
            }),
            OpSpec::Vec(VecOp::CircleCenterPoint),
            OpSpec::Vec(VecOp::Magnitude),
            OpSpec::Vec(VecOp::CirclePoints { n: 3 }),
            OpSpec::Vec(VecOp::CircleTwoPointsRadius),
            OpSpec::Vec(VecOp::PolarSlope),
            OpSpec::Vec(VecOp::PolarDirection {
                perpendicular: true,
            }),
            OpSpec::Vec(VecOp::LinePointsFromCoeffs),
            OpSpec::Vec(VecOp::ProjectCircle),
            OpSpec::Vec(VecOp::ProjectLine),
            OpSpec::Vec(VecOp::First { n: 3 }),
            OpSpec::Vec(VecOp::Choose { n: 3 }),
            OpSpec::Vec(VecOp::ChooseY { n: 3 }),
            OpSpec::Vec(VecOp::Follow),
            OpSpec::Vec(VecOp::WeightedMean { n: 3 }),
            OpSpec::Vec(VecOp::Clamp),
            OpSpec::Vec(VecOp::Centroid { n: 3 }),
            OpSpec::Vec(VecOp::SequencePick { n_exclude: 1 }),
            OpSpec::Vec(VecOp::Reduce {
                op: crate::program::Reduction::Sum,
                n: 3,
            }),
            OpSpec::Vec(VecOp::Wrap),
            OpSpec::Vec(VecOp::Pair {
                by: PairBy::Offset,
                dim: 2,
            }),
            OpSpec::Vec(VecOp::Extent),
            OpSpec::Vec(VecOp::Span),
            OpSpec::Vec(VecOp::AngleAt {
                reflex: Reflex::Allowed,
            }),
            OpSpec::Vec(VecOp::PolygonMeasures { n: 3, closed: true }),
            OpSpec::Vec(VecOp::Turn),
            OpSpec::Vec(VecOp::Attract),
            OpSpec::Vec(VecOp::HeldIn),
            OpSpec::Vec(VecOp::SegmentPolar {
                slope_written: true,
            }),
            OpSpec::Vec(VecOp::SegmentMirror),
            OpSpec::Vec(VecOp::SegmentMeasures),
            OpSpec::Vec(VecOp::RegularFrame {
                by: RegularBy::CenterVertex,
            }),
            OpSpec::Vec(VecOp::Scan {
                op: crate::program::Scan::Sum,
                n: 3,
            }),
            OpSpec::Vec(VecOp::Sort {
                n: 3,
                decreasing: true,
            }),
            OpSpec::Vec(VecOp::Shuffle { n: 3 }),
            OpSpec::Vec(VecOp::ChosenPlaces { n: 3 }),
            OpSpec::Vec(VecOp::Draws {
                dist: crate::program::Dist::Uniform,
                n: 2,
                n_exclude: 0,
                counted: false,
            }),
            OpSpec::Vec(VecOp::BestFitLine { n: 3 }),
            OpSpec::Vec(VecOp::Intersect {
                a: crate::program::Figure::Line { segment: true },
                b: crate::program::Figure::Circle,
            }),
            OpSpec::Vec(VecOp::Parabola {
                through: 2,
                vertex: false,
            }),
            OpSpec::Sym(SymKind::Instantiate {
                template: Handle::new(0),
                post: Post::None,
            }),
            OpSpec::Sym(SymKind::InstantiateBlank {
                template: Handle::new(0),
                post: Post::None,
            }),
            OpSpec::Sym(SymKind::Evaluate),
            OpSpec::Sym(SymKind::Coordinate),
            OpSpec::Sym(SymKind::EntryNumber),
            OpSpec::Sym(SymKind::EvalAt),
            OpSpec::Sym(SymKind::Derivative),
            OpSpec::Sym(SymKind::Equals),
            OpSpec::Sym(SymKind::EqualsSyntax),
            OpSpec::Sym(SymKind::Sample),
            OpSpec::Sym(SymKind::SampleTape {
                tape: TapeIdx::new(0),
            }),
            OpSpec::Sym(SymKind::ClampFunction),
            OpSpec::Sym(SymKind::WrapFunctionPeriodic),
            OpSpec::Sym(SymKind::SampleQuadratic),
            OpSpec::Sym(SymKind::Join {
                n: 3,
                kinds: 0,
                booleans: false,
                writes: false,
            }),
            OpSpec::Sym(SymKind::Order { n: 3, kinds: 0 }),
            OpSpec::Sym(SymKind::Tally {
                n: 2,
                k: 2,
                kinds: 0,
            }),
            OpSpec::Sym(SymKind::TallyDistinct { n: 3, kinds: 0 }),
            OpSpec::Sym(SymKind::PackLists {
                n: 33,
                lists: 1,
                cap: 32,
            }),
            OpSpec::Sym(SymKind::EvalFunction),
            OpSpec::Sym(SymKind::EvalIterate),
            OpSpec::Sym(SymKind::NearestAlong { flipped: false }),
            OpSpec::Sym(SymKind::OnFunction { flipped: false }),
            OpSpec::Sym(SymKind::NearestOnCurve),
            OpSpec::Sym(SymKind::NearestOnSpline { uniform: false }),
            OpSpec::Sym(SymKind::SampleFunction),
            OpSpec::Sym(SymKind::DerivativeBy),
            OpSpec::Sym(SymKind::SampleBezier {
                coord: 1,
                uniform: false,
                ends: false,
            }),
            OpSpec::Sym(SymKind::BezierEnds {
                forward: true,
                uniform: false,
            }),
            OpSpec::Vec(VecOp::IntoDomain),
            OpSpec::Vec(VecOp::DomainRange),
            OpSpec::Vec(VecOp::DomainHull { n: 2 }),
            OpSpec::Sym(SymKind::Subset {
                part: crate::sym::SubsetPart::Value,
                inequalities: false,
            }),
            OpSpec::Sym(SymKind::Compare {
                opts: crate::sym::CompareOpts::default(),
            }),
            OpSpec::Sym(SymKind::SetRelation {
                rel: crate::sym::SetRel::ElementOf,
                lists: 0,
                opts: crate::sym::CompareOpts::default(),
            }),
            OpSpec::Sym(SymKind::IsBlank { matrix: false }),
            OpSpec::Sym(SymKind::TextFind {
                n: 3,
                kinds: 0,
                find: crate::program::TextFind::Equal,
            }),
            OpSpec::Vec(VecOp::SequenceParams { given: 0b0110 }),
            OpSpec::Vec(VecOp::SequenceCount { n_exclude: 1 }),
            OpSpec::Vec(VecOp::SequenceEntry { n_exclude: 1 }),
            OpSpec::Vec(VecOp::SequenceWritten),
            OpSpec::Vec(VecOp::BinCounts {
                edges: 3,
                values: 2,
                right: true,
                counted: false,
            }),
            OpSpec::Sym(SymKind::Entry),
            OpSpec::Sym(SymKind::EntryInside { coordinate: false }),
            OpSpec::Sym(SymKind::EntryInside { coordinate: true }),
            OpSpec::Sym(SymKind::Count),
            OpSpec::Sym(SymKind::CoordEntry { point: true }),
            OpSpec::Sym(SymKind::CoordCount),
            OpSpec::Sym(SymKind::JoinWith {
                n: 3,
                kinds: 0,
                sep: crate::program::texts::Sep::Dot,
            }),
            OpSpec::Vec(VecOp::Moments {
                dist: crate::program::Dist::Uniform,
                n_exclude: 0,
            }),
            OpSpec::Sym(SymKind::Extrema {
                max: true,
                of: crate::sym::extrema::Pieces::One,
            }),
            OpSpec::Sym(SymKind::Extrema {
                max: false,
                of: crate::sym::extrema::Pieces::Nested,
            }),
            OpSpec::Sym(SymKind::MergeExtrema),
            OpSpec::Sym(SymKind::BezierPoints {
                kind: 2,
                uniform: false,
            }),
            OpSpec::Sym(SymKind::Interpolate { n: 2, pieces: 7 }),
            OpSpec::Sym(SymKind::Grid),
            OpSpec::Sym(SymKind::ListOfMath),
            OpSpec::Sym(SymKind::ListOfShown),
            OpSpec::Sym(SymKind::ListOfProducts { per: 2 }),
            OpSpec::Sym(SymKind::ListJoin {
                n: 2,
                lists: 0b01,
                kinds: 0,
                writes: false,
            }),
            OpSpec::Sym(SymKind::Bracketed {
                n: 2,
                lists: 0b01,
                kinds: 0,
                brackets: crate::sym::Brackets::Round,
            }),
            OpSpec::Sym(SymKind::MatrixSize {
                cols: true,
                remembers: true,
            }),
            OpSpec::Sym(SymKind::ListItem),
            OpSpec::Sym(SymKind::PointInSpace),
            OpSpec::Sym(SymKind::ListCount),
            OpSpec::Sym(SymKind::ChartData {
                datum: ChartDatum::BinEdges { right: false },
            }),
            OpSpec::Sym(SymKind::ChartData {
                datum: ChartDatum::Outliers,
            }),
            OpSpec::Sym(SymKind::ChartBound {
                kind: crate::program::chart_scale::ChartKind::Point { line: false },
                which: 0,
            }),
            OpSpec::Sym(SymKind::ChartSeriesSeen {
                kind: crate::program::chart_scale::ChartKind::Pie,
                series: 0,
            }),
            OpSpec::Sym(SymKind::TextEquals {
                case_insensitive: false,
                matching: crate::program::TextMatch::Answer,
                blanks: true,
            }),
            OpSpec::Sym(SymKind::TextListEquals {
                typed: 0,
                n: 2,
                case_insensitive: false,
                partial: true,
                unordered: false,
                exact: false,
                live: 0,
            }),
            OpSpec::Sym(SymKind::TextNumber),
            OpSpec::Sym(SymKind::TextChoice { n: 1 }),
            OpSpec::Sym(SymKind::TextPlace { n: 2 }),
            OpSpec::Sym(SymKind::PlaceText { n: 2 }),
            OpSpec::Sym(SymKind::PlaceMath { n: 2 }),
            OpSpec::Sym(SymKind::TextItemsNamed {
                n: 2,
                ordered: false,
                chosen: false,
            }),
            OpSpec::Sym(SymKind::TextsRanked {
                n: 2,
                ordered: false,
            }),
            OpSpec::Sym(SymKind::TextListJoin { n: 2, lists: 1 }),
            OpSpec::Sym(SymKind::SheetEvaluated),
            OpSpec::Sym(SymKind::SizeText { percent: true }),
            OpSpec::Sym(SymKind::TableSetting(
                crate::components::containers::table_layout::TableRead::Size,
            )),
            OpSpec::Sym(SymKind::PanelLayout { n: 2 }),
            OpSpec::Sym(SymKind::ParseLength),
            OpSpec::Sym(SymKind::MathPlace { n: 2 }),
            OpSpec::Sym(SymKind::NumberPlace { n: 2 }),
            OpSpec::Sym(SymKind::TextOnBlank),
            OpSpec::Sym(SymKind::TextAsNumber {
                nan: true,
                latex: false,
            }),
            OpSpec::Sym(SymKind::TextAsNumber {
                nan: false,
                latex: true,
            }),
            OpSpec::Sym(SymKind::TextAsMath),
            OpSpec::Sym(SymKind::TextAsMathIn(TextRead::default())),
            OpSpec::Sym(SymKind::BooleanWord { local: None }),
            OpSpec::Sym(SymKind::DirectionWord),
            OpSpec::Sym(SymKind::DirectionCode),
            OpSpec::Sym(SymKind::SubstitutePostOf { expand: false }),
            OpSpec::Sym(SymKind::TextListAsMath),
            OpSpec::Sym(SymKind::ShownTextAsMath),
            OpSpec::Sym(SymKind::EntryAsMath {
                split: true,
                scientific: false,
                union_from_u: false,
                any: false,
            }),
            OpSpec::Sym(SymKind::LatexAsMath),
            OpSpec::Sym(SymKind::NotationText { rows: false }),
            OpSpec::Sym(SymKind::DelimitedLatex),
            OpSpec::Sym(SymKind::QuotedText { single: false }),
            OpSpec::Sym(SymKind::DelimitedText),
            OpSpec::Sym(SymKind::TextLength),
            OpSpec::Sym(SymKind::HasLatex),
            OpSpec::Sym(SymKind::LineEquation { coeffs: false }),
            OpSpec::Sym(SymKind::SlopeIntercept),
            OpSpec::Sym(SymKind::LineMath {
                of: crate::sym::LineMath::Slope,
                coeffs: false,
            }),
            OpSpec::Sym(SymKind::NumberAsMath {
                writes: false,
                symbolic: false,
            }),
            OpSpec::Sym(SymKind::MathNumber),
            OpSpec::Sym(SymKind::AsWritten),
            OpSpec::Sym(SymKind::NumberAsWritten { symbolic: false }),
            OpSpec::Sym(SymKind::MathIs { numeric: false }),
            OpSpec::Sym(SymKind::IsTrue),
            OpSpec::Sym(SymKind::MaskList),
            OpSpec::Sym(SymKind::Letters),
            OpSpec::Sym(SymKind::LetterNumber),
            OpSpec::Sym(SymKind::LettersLowercase),
            OpSpec::Sym(SymKind::Lorem),
            OpSpec::Sym(SymKind::EmptyText),
            OpSpec::Sym(SymKind::SequenceTerm),
            OpSpec::Sym(SymKind::SequenceTermsLeft {
                n_exclude: 1,
                count: true,
            }),
            OpSpec::Sym(SymKind::SequenceTermsLeft {
                n_exclude: 2,
                count: false,
            }),
            OpSpec::Vec(VecOp::Constrain { n_in: 7, axis: 0 }),
            OpSpec::Sym(SymKind::SubstituteFunction { k: 2, lists: 0 }),
            OpSpec::Sym(SymKind::IterateFunction { n: 2 }),
            OpSpec::Sym(SymKind::Pack { n: 4 }),
            OpSpec::Sym(SymKind::Domains { n: 1 }),
            OpSpec::Sym(SymKind::IntervalEnds { n: 1, vars: 1 }),
            OpSpec::Sym(SymKind::Column { k: 1 }),
            OpSpec::Sym(SymKind::Tuple { n: 2, kinds: 0 }),
            OpSpec::Sym(SymKind::FractionPart { den: true }),
            OpSpec::Sym(SymKind::FractionOf),
            OpSpec::Sym(SymKind::RowAnchor),
            OpSpec::Sym(SymKind::LineCoeffs),
            OpSpec::Sym(SymKind::FitPoints),
            OpSpec::Sym(SymKind::PiecewiseCases),
            OpSpec::Sym(SymKind::PiecewiseDrawn),
            OpSpec::Sym(SymKind::PiecewisePieces),
            OpSpec::Sym(SymKind::PiecesIn),
            OpSpec::Sym(SymKind::Applied),
            OpSpec::Sym(SymKind::Within { k: 2 }),
            OpSpec::Sym(SymKind::Unapplied),
            OpSpec::Sym(SymKind::ExtractMath {
                what: crate::sym::Extract::Operand,
            }),
            OpSpec::Sym(SymKind::MathOperator),
            OpSpec::Sym(SymKind::SimplifyAssuming { expand: false }),
            OpSpec::Sym(SymKind::Normalize {
                post: Post::Simplify,
            }),
            OpSpec::Sym(SymKind::NormalizeBy {
                expand: false,
                to: NormalizeFor::Math,
            }),
            OpSpec::Sym(SymKind::MathOnBlank),
            // chemistry group
            OpSpec::Sym(SymKind::Chem {
                f: crate::sym::chemistry::Chem::Ion(crate::sym::chemistry::IonPart::Text),
                words: 0,
            }),
            // math-operators group
            OpSpec::Sym(SymKind::SolveEquations),
            OpSpec::Sym(SymKind::Substitute { post: Post::None }),
            OpSpec::Sym(SymKind::SubstituteText),
            OpSpec::Sym(SymKind::SetToList),
            OpSpec::Sym(SymKind::ListAmong {
                bracket: Bracketed::Entry,
            }),
            OpSpec::Sym(SymKind::EmptyIfMissing { text: false }),
            OpSpec::Sym(SymKind::EntriesList),
            OpSpec::Sym(SymKind::EntriesVector),
            OpSpec::Sym(SymKind::AsMatrix),
            OpSpec::Sym(SymKind::MatrixSizeList),
            OpSpec::Sym(SymKind::MatrixLines {
                cols: false,
                matrices: false,
            }),
            OpSpec::Sym(SymKind::MatrixFit {
                by: MatrixBy::Rows,
                rows: 0,
                cols: 2,
                lines: 2,
                width: 2,
                sized: false,
            }),
            OpSpec::Sym(SymKind::StyleText { list: 0 }),
            OpSpec::Sym(SymKind::Eigen),
            OpSpec::Sym(SymKind::MatchPattern),
            OpSpec::Sym(SymKind::SameFactoring {
                opts: crate::sym::FactoringOpts::default(),
            }),
            OpSpec::Sym(SymKind::SplitCount {
                by: crate::program::text_ops::SplitBy::Letter,
            }),
            OpSpec::Sym(SymKind::SplitPiece),
            OpSpec::Sym(SymKind::GroupedText),
            OpSpec::Sym(SymKind::SplitJoined),
            OpSpec::Sym(SymKind::Pluralized { given: true }),
            OpSpec::Sym(SymKind::MathText {
                latex: false,
                number: false,
                rounded: false,
                plain: false,
            }),
            OpSpec::Sym(SymKind::PeriodicSet { kinds: 0 }),
            OpSpec::Vec(VecOp::RegularVertex),
            OpSpec::Vec(VecOp::RegularSizes),
            OpSpec::Vec(VecOp::RegularRadius { from: 3 }),
            OpSpec::Vec(VecOp::BezierControl {
                first: false,
                last: true,
                uniform: false,
            }),
            OpSpec::Vec(VecOp::BezierCoordinate {
                first: false,
                last: true,
                uniform: false,
                part: 3,
            }),
            OpSpec::Sym(SymKind::OdeSolution {
                n: 1,
                k: 0,
                kinds: 0,
            }),
            OpSpec::Sym(SymKind::OdeLatex {
                n: 1,
                kinds: 0,
                tagged: false,
            }),
            OpSpec::Sym(SymKind::LiveList {
                n: 2,
                width: 2,
                bracket: Bracketed::None,
                kinds: 0,
            }),
        ]);
        ops
    }

    /// A number per vector and symbolic operator, each its own, from 0 to
    /// `N_TAGS - 1`: what `every_operator_works_at_its_arity` checks
    /// `every` covers. A new operator takes the next free tag and raises
    /// `N_TAGS`. Two branches can each take the same tag; at merge time,
    /// give one of them the next free tag (the test names a tag taken
    /// twice, and the free ones).
    fn tag(op: &OpSpec) -> Option<usize> {
        Some(match op {
            OpSpec::Vec(v) => match v {
                VecOp::Shape { .. } => 0,
                VecOp::CircleCenterPoint => 1,
                VecOp::Magnitude => 210,
                VecOp::CirclePoints { .. } => 2,
                VecOp::CircleTwoPointsRadius => 3,
                VecOp::PolarSlope => 4,
                VecOp::PolarDirection { .. } => 5,
                VecOp::LinePointsFromCoeffs => 6,
                VecOp::ProjectCircle => 7,
                VecOp::ProjectLine => 8,
                VecOp::First { .. } => 9,
                VecOp::Choose { .. } => 10,
                VecOp::ChooseY { .. } => 171,
                VecOp::Follow => 150,
                VecOp::WeightedMean { .. } => 11,
                VecOp::Clamp => 12,
                VecOp::Centroid { .. } => 13,
                VecOp::SequencePick { .. } => 14,
                VecOp::Reduce { .. } => 15,
                VecOp::Wrap => 16,
                VecOp::Pair { .. } => 17,
                VecOp::Extent => 18,
                VecOp::AngleAt { .. } => 19,
                VecOp::RegularFrame { .. } => 20,
                VecOp::Scan { .. } => 21,
                VecOp::Sort { .. } => 22,
                VecOp::Shuffle { .. } => 23,
                VecOp::ChosenPlaces { .. } => 163,
                VecOp::Draws { .. } => 24,
                VecOp::BestFitLine { .. } => 25,
                VecOp::Intersect { .. } => 26,
                VecOp::Parabola { .. } => 27,
                VecOp::IntoDomain => 44,
                VecOp::DomainRange => 45,
                VecOp::DomainHull { .. } => 46,
                // After the symbolic operators 47 to 50.
                VecOp::SequenceParams { .. } => 51,
                VecOp::SequenceCount { .. } => 52,
                VecOp::SequenceEntry { .. } => 53,
                VecOp::SequenceWritten => 141,
                // After the symbolic operators 54 and 55.
                VecOp::Moments { .. } => 57,
                // After the symbolic operators to 66.
                VecOp::Turn => 67,
                VecOp::Attract => 68,
                VecOp::HeldIn => 194,
                VecOp::SegmentPolar { .. } => 69,
                VecOp::SegmentMirror => 70,
                VecOp::SegmentMeasures => 71,
                VecOp::BinCounts { .. } => 74,
                VecOp::Constrain { .. } => 76,
                VecOp::Span => 79,
                // After the symbolic operators to 85 (ADR 0091).
                VecOp::RegularVertex => 86,
                VecOp::RegularSizes => 87,
                VecOp::RegularRadius { .. } => 88,
                VecOp::BezierControl { .. } => 89,
                VecOp::BezierCoordinate { .. } => 211,
                VecOp::PolygonMeasures { .. } => 137,
            },
            OpSpec::Sym(k) => {
                28 + match k {
                    SymKind::Instantiate { .. } => 0,
                    SymKind::Evaluate => 1,
                    SymKind::EvalAt => 2,
                    SymKind::Derivative => 3,
                    SymKind::Equals => 4,
                    SymKind::EqualsSyntax => 5,
                    SymKind::Sample => 6,
                    SymKind::SampleTape { .. } => 7,
                    SymKind::ClampFunction => 8,
                    SymKind::WrapFunctionPeriodic => 9,
                    SymKind::SampleQuadratic => 10,
                    SymKind::InstantiateBlank { .. } => 11,
                    SymKind::EvalFunction => 12,
                    SymKind::EvalIterate => 184,
                    SymKind::SampleFunction => 13,
                    SymKind::DerivativeBy => 14,
                    SymKind::SampleBezier { .. } => 15,
                    // After the vector operators 44 to 46.
                    SymKind::Join { .. } => 19,
                    SymKind::Order { .. } => 20,
                    SymKind::Subset { .. } => 21,
                    SymKind::Compare { .. } => 22,
                    // After the vector operators 51 to 53.
                    SymKind::Entry => 26,
                    SymKind::Count => 27,
                    SymKind::JoinWith { .. } => 28,
                    // 29 would be vector tag 57 (Moments).
                    SymKind::Extrema { .. } => 30,
                    SymKind::MergeExtrema => 31,
                    SymKind::Interpolate { .. } => 32,
                    SymKind::Grid => 33,
                    SymKind::MatrixSize { .. } => 34,
                    SymKind::ListItem => 35,
                    SymKind::PointInSpace => 155,
                    SymKind::ListCount => 36,
                    SymKind::TextEquals { .. } => 37,
                    SymKind::TextNumber => 38,
                    // 41 to 43 would be vector tags 69 to 71 (the segment
                    // and attract operators).
                    SymKind::Letters => 44,
                    SymKind::LetterNumber => 45,
                    // 46 would be vector tag 74 (BinCounts).
                    SymKind::Tally { .. } => 47,
                    // 48 would be vector tag 76 (Constrain).
                    SymKind::SubstituteFunction { .. } => 49,
                    SymKind::Pack { .. } => 50,
                    SymKind::Domains { .. } => 124,
                    // 51 would be vector tag 79 (Span).
                    SymKind::TallyDistinct { .. } => 52,
                    SymKind::LineCoeffs => 53,
                    SymKind::Tuple { .. } => 54,
                    SymKind::FractionPart { .. } => 55,
                    SymKind::FractionOf => 172,
                    SymKind::DelimitedText => 173,
                    SymKind::RowAnchor => 169,
                    SymKind::TextAsNumber { .. } => 56,
                    SymKind::TextAsMath => 57,
                    SymKind::TextAsMathIn(_) => 160,
                    SymKind::ListOf { .. } => 58,
                    SymKind::ListAtMost { .. } => 59,
                    // 60 and 61 would be vector tags 88 and 89.
                    SymKind::PiecewiseCases => 62,
                    SymKind::PiecewiseDrawn => 186,
                    SymKind::LettersLowercase => 63,
                    SymKind::ExtractMath { .. } => 64,
                    SymKind::MathOperator => 65,
                    SymKind::SimplifyAssuming { .. } => 66,
                    SymKind::TextChoice { .. } => 67,
                    SymKind::LineEquation { .. } => 68,
                    SymKind::NumberAsMath { .. } => 69,
                    SymKind::SetRelation { .. } => 70,
                    SymKind::IsBlank { .. } => 71,
                    SymKind::TextOnBlank => 72,
                    SymKind::MathOnBlank => 73,
                    SymKind::TextFind { .. } => 74,
                    SymKind::Lorem => 75,
                    // chemistry group
                    SymKind::Chem { .. } => 76,
                    // math-operators group
                    SymKind::SolveEquations => 77,
                    SymKind::Substitute { .. } => 78,
                    SymKind::SubstituteText => 79,
                    SymKind::SetToList => 80,
                    SymKind::Eigen => 81,
                    SymKind::MatchPattern => 82,
                    SymKind::SameFactoring { .. } => 83,
                    SymKind::SplitCount { .. } => 84,
                    SymKind::SplitPiece => 85,
                    SymKind::OdeSolution { .. } => 86,
                    SymKind::OdeLatex { .. } => 87,
                    SymKind::PeriodicSet { .. } => 88,
                    SymKind::ListOfMath => 89,
                    SymKind::ListOfShown => 187,
                    SymKind::ListJoin { .. } => 90,
                    SymKind::MaskList => 91,
                    SymKind::LatexAsMath => 92,
                    SymKind::TextLength => 93,
                    SymKind::MathText { .. } => 94,
                    SymKind::MathNumber => 95,
                    SymKind::MathIs { .. } => 96,
                    SymKind::IsTrue => 177,
                    SymKind::LiveList { .. } => 97,
                    SymKind::EmptyText => 98,
                    SymKind::TextPlace { .. } => 99,
                    SymKind::MathPlace { .. } => 100,
                    SymKind::NumberPlace { .. } => 101,
                    SymKind::NotationText { .. } => 102,
                    SymKind::EntriesList => 103,
                    SymKind::EntriesVector => 118,
                    SymKind::AsMatrix => 104,
                    SymKind::MatrixSizeList => 105,
                    SymKind::TextListEquals { .. } => 106,
                    SymKind::SizeText { .. } => 107,
                    SymKind::SequenceTerm => 108,
                    SymKind::SequenceTermsLeft { .. } => 116,
                    SymKind::MatrixLines { .. } => 110,
                    SymKind::MatrixFit { .. } => 178,
                    SymKind::StyleText { .. } => 111,
                    SymKind::TextItemsNamed { .. } => 112,
                    SymKind::TextsRanked { .. } => 181,
                    SymKind::SheetEvaluated => 115,
                    SymKind::ListAmong { .. } => 114,
                    SymKind::EmptyIfMissing { .. } => 137,
                    SymKind::ListOfProducts { .. } => 117,
                    SymKind::Normalize { .. } => 119,
                    SymKind::NormalizeBy { .. } => 165,
                    SymKind::HasLatex => 120,
                    SymKind::Coordinate => 121,
                    SymKind::EntryNumber => 164,
                    SymKind::AsWritten => 123,
                    SymKind::NumberAsWritten { .. } => 148,
                    SymKind::BezierPoints { .. } => 125,
                    SymKind::BezierEnds { .. } => 131,
                    SymKind::Column { .. } => 126,
                    SymKind::SlopeIntercept => 127,
                    SymKind::LineMath { .. } => 159,
                    SymKind::GroupedText => 128,
                    SymKind::SplitJoined => 129,
                    SymKind::Pluralized { .. } => 163,
                    SymKind::DelimitedLatex => 130,
                    SymKind::QuotedText { .. } => 174,
                    SymKind::ShownTextAsMath => 132,
                    SymKind::TextListAsMath => 149,
                    SymKind::PiecewisePieces => 133,
                    SymKind::PiecesIn => 175,
                    SymKind::Applied => 152,
                    SymKind::Within { .. } => 185,
                    SymKind::Unapplied => 154,
                    SymKind::OnFunction { .. } => 156,
                    SymKind::IntervalEnds { .. } => 157,
                    SymKind::IterateFunction { .. } => 158,
                    SymKind::PlaceText { .. } => 134,
                    SymKind::PanelLayout { .. } => 138,
                    SymKind::ParseLength => 139,
                    SymKind::PlaceMath { .. } => 136,
                    SymKind::Bracketed { .. } => 140,
                    SymKind::FitPoints => 141,
                    SymKind::BooleanWord { .. } => 142,
                    SymKind::DirectionWord => 146,
                    SymKind::DirectionCode => 147,
                    SymKind::SubstitutePostOf { .. } => 176,
                    SymKind::EntryAsMath { .. } => 145,
                    SymKind::EntryInside { .. } => 144,
                    SymKind::CoordEntry { .. } => 161,
                    SymKind::CoordCount => 162,
                    SymKind::NearestAlong { .. } => 150,
                    SymKind::NearestOnCurve => 167,
                    SymKind::NearestOnSpline { .. } => 168,
                    SymKind::PackLists { .. } => 151,
                    SymKind::TextListJoin { .. } => 153,
                    SymKind::ChartData { .. } => 170,
                    SymKind::ChartBound { .. } => 171,
                    SymKind::ChartSeriesSeen { .. } => 180,
                    SymKind::TableSetting(_) => 179,
                }
            }
            _ => return None,
        })
    }
    /// One more than the highest tag (`tag`).
    const N_TAGS: usize = 216;

    /// The operator's variant, as its `Debug` names it: `Vec(Shape`,
    /// `Sym(Join`.
    fn variant(op: &OpSpec) -> String {
        let debug = format!("{op:?}");
        let end = debug
            .char_indices()
            .skip_while(|&(_, c)| c != '(')
            .skip(1)
            .find(|&(_, c)| !(c.is_alphanumeric() || c == '_'))
            .map_or(debug.len(), |(i, _)| i);
        debug[..end].to_string()
    }

    // Each operator has a tag of its own, and the tags run from 0 to
    // N_TAGS - 1 with none missing: a tag two branches each took, or an
    // N_TAGS out of step, is named here.
    #[test]
    fn every_operator_has_its_own_tag() {
        let mut by_tag: std::collections::BTreeMap<usize, std::collections::BTreeSet<String>> =
            Default::default();
        for op in every() {
            if let Some(t) = tag(&op) {
                by_tag.entry(t).or_default().insert(variant(&op));
            }
        }
        let shared: Vec<String> = by_tag
            .iter()
            .filter(|(_, v)| v.len() > 1)
            .map(|(t, v)| format!("{t}: {v:?}"))
            .collect();
        let next = by_tag.keys().next_back().map_or(0, |t| t + 1);
        assert!(
            shared.is_empty(),
            "a tag taken by more than one operator: {shared:?}. Give each \
             but one the next free tag, from {next} on, and raise N_TAGS"
        );
        let missing: Vec<usize> = (0..N_TAGS).filter(|t| !by_tag.contains_key(t)).collect();
        assert!(
            missing.is_empty() && next == N_TAGS,
            "N_TAGS is {N_TAGS} and the highest tag is {}; tags with no \
             operator in `every`: {missing:?}",
            next as isize - 1
        );
    }

    // Each operator binds, evaluates and inverts at the arity it declares,
    // so an arity group that disagrees with the operator's arms (an input
    // read past the declared count) fails here, not in a document.
    #[test]
    fn every_operator_works_at_its_arity() {
        let ops = every();
        let mut tags: Vec<usize> = ops.iter().filter_map(tag).collect();
        tags.sort();
        tags.dedup();
        assert_eq!(
            tags,
            (0..N_TAGS).collect::<Vec<_>>(),
            "`every` misses an operator"
        );
        for spec in ops {
            let n = match spec {
                OpSpec::Sym(SymKind::EvalFunction | SymKind::EvalIterate) => {
                    1 + DOMAIN_CELLS + PIECE_CELLS
                }
                OpSpec::Sym(SymKind::Applied) => 3 + DOMAIN_CELLS + PIECE_CELLS,
                OpSpec::Sym(SymKind::NearestAlong { .. } | SymKind::OnFunction { .. }) => {
                    6 + DOMAIN_CELLS + PIECE_CELLS
                }
                OpSpec::Sym(SymKind::NearestOnCurve) => 6 + 2 * (DOMAIN_CELLS + PIECE_CELLS),
                OpSpec::Sym(SymKind::NearestOnSpline { .. }) => 13 + 2 * BEZIER_POINT_CELLS,
                OpSpec::Sym(SymKind::SampleFunction) => 2 + DOMAIN_CELLS + PIECE_CELLS,
                OpSpec::Sym(
                    SymKind::SampleBezier { ends: false, .. } | SymKind::BezierPoints { .. },
                ) => 1 + 2 * BEZIER_POINT_CELLS,
                OpSpec::Sym(SymKind::SampleBezier { .. } | SymKind::BezierEnds { .. }) => {
                    7 + 2 * BEZIER_POINT_CELLS
                }
                OpSpec::Sym(SymKind::Extrema {
                    of: crate::sym::extrema::Pieces::Nested,
                    ..
                }) => 1 + DOMAIN_CELLS + PIECE_CELLS + 1,
                OpSpec::Sym(SymKind::Extrema { .. }) => 1 + DOMAIN_CELLS + PIECE_CELLS,
                OpSpec::Sym(SymKind::PiecewiseCases | SymKind::PiecewiseDrawn) => 1 + PIECE_CELLS,
                OpSpec::Sym(SymKind::PiecewisePieces) => 1 + PIECE_CELLS + 1,
                OpSpec::Sym(SymKind::MathText { .. }) => 9,
                // The bounds and the bins, and one series.
                OpSpec::Sym(SymKind::ChartBound { .. } | SymKind::ChartSeriesSeen { .. }) => 7,
                OpSpec::Sym(
                    SymKind::EntriesList
                    | SymKind::EntriesVector
                    | SymKind::AsMatrix
                    | SymKind::MatrixLines { .. }
                    | SymKind::Coordinate,
                ) => 2,
                _ if spec.arity() == usize::MAX => 2,
                _ => spec.arity(),
            };
            assert!(spec.accepts(n));
            let inputs: Vec<CellIdx> = CellIdx::below(n).collect();
            let mut operands = Operands::default();
            let op = spec.bind(&inputs, &mut operands);
            let cells: Vec<f64> = (0..n).map(|i| 1.0 + i as f64).collect();
            match spec {
                OpSpec::Vec(v) => {
                    let mut out = vec![0.0; v.n_out()];
                    v.eval(&cells, &mut out);
                }
                // Evaluated through the engine (`tests/symbolic.rs`).
                OpSpec::Sym(_) => {}
                _ => {
                    op.eval(&cells);
                    op.invert(&cells, 1.5);
                }
            }
            if spec.arity() != usize::MAX {
                assert!(!spec.accepts(n + 1), "{spec:?}");
            }
        }
    }
}
