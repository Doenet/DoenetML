//! Every size the core caps, in one place. An operator's outputs, and what
//! most count of their inputs, are stored in a byte, and a vector operator's
//! inputs in a fixed array of [`MAX_VEC_IN`] (the heap past
//! [`MAX_WIDE_VEC_IN`]), so each cap that feeds one is asserted at compile
//! time to fit.

/// The deepest DAST the binary loader reads: the levels from the root to
/// the deepest node, an attribute's value and a reference's index each a
/// level below their owner. The compile's walks of the source recurse as
/// it is deep, so a deeper tree is refused as malformed (a
/// [`WireFormat`](crate::Error::WireFormat) error) rather than read until
/// the stack runs out. A document this deep loads on a 1 MB stack,
/// wasm32's, even in a debug build (`tests/wire.rs`). The JSON loader stops
/// nesting before it (serde_json's limit of 128 levels of JSON, two to an
/// element).
pub const MAX_DAST_DEPTH: usize = 100;

/// The most inputs one vector operator reads.
pub const MAX_VEC_IN: usize = 64;

/// The most inputs a point's constraint program reads (ADR 0080): wider
/// than [`MAX_VEC_IN`], so a constraint to many points fits (unit-circle's
/// `<attractTo>` of a repeat of 24 points beside a `<constrainTo>`); its
/// count is still a byte. A vector operator reading more than
/// [`MAX_VEC_IN`] is gathered into a buffer of this size.
pub(crate) const MAX_WIDE_VEC_IN: usize = u8::MAX as usize;

/// The most vertices of a polygon, a polyline, or either's copy (#3016):
/// each is two ports of the element's [`MAX_PORTS`], and its measures and
/// center one operator each over all of them.
pub const MAX_VERTICES: usize = 1000;

/// The most vertices of a regular polygon or of a cobweb, whose places are
/// planned whether they show or not, about a dozen ports each.
pub(crate) const MAX_PLACED_VERTICES: usize = 100;

/// The most vertices of a rigid polygon: one operator writes them all, its
/// outputs counted in a byte.
pub const MAX_RIGID_VERTICES: usize = (MAX_WIDE_VEC_IN - 3) / 2;

/// The most items a value list (a `<list>`) has of a collection whose count
/// only the run knows (#5983): no operator reads them all, and each is a
/// port or a few of the element's [`MAX_PORTS`].
pub(crate) const MAX_LISTED_ITEMS: usize = 1000;

/// The most entries of a tuple.
pub const MAX_TUPLE: usize = 8;

/// The most coordinates of a point or a vector (#2989, #4315): `x`, `y`,
/// `z` and `x4`, a capped list of ADR 0041 whose cap is four coordinates.
pub(crate) const MAX_POINT_DIMS: usize = 4;

/// The most inputs a function takes: its domains, four ports for each,
/// are packed by an operator whose input count is a byte.
pub(crate) const MAX_FUNCTION_INPUTS: usize = u8::MAX as usize / 4;

/// The most outputs a function is written with (`numOutputs`).
pub(crate) const MAX_FUNCTION_OUTPUTS: usize = 1000;

/// The most entries a `<matrix>` holds, as its `numRows` and `numColumns`
/// make it.
pub(crate) const MAX_MATRIX_ENTRIES: usize = 100_000;

/// The most boxes a `<matrixInput>` reads its value from: an operator's
/// inputs, less the two its size is.
pub(crate) const MAX_MATRIX_BOXES: usize = u8::MAX as usize - 2;

/// A `<matrixInput>` of `boxes` boxes, over [`MAX_MATRIX_BOXES`].
pub(crate) fn too_many_boxes(boxes: usize) -> crate::Error {
    crate::Error::TooLarge(format!(
        "a <matrixInput> of {boxes} boxes is larger than the core builds: more than \
         {MAX_MATRIX_BOXES} boxes"
    ))
}

/// The most options a `<select>` picks: a pick's place in its option is
/// held in 16 bits (`pick_position`).
pub(crate) const MAX_PICKS: usize = u16::MAX as usize;

/// A `<select>` of `picks` picks, over [`MAX_PICKS`].
pub(crate) fn too_many_picks(picks: f64) -> crate::Error {
    crate::Error::TooLarge(format!(
        "a <select> of {picks} picks is larger than the core builds: more than {MAX_PICKS} picks"
    ))
}

/// Most values a `<periodicSet>`'s `asList` lists (`minIndexAsList` to
/// `maxIndexAsList` over every offset): no period starts past it.
pub(crate) const MAX_PERIODIC_LIST: usize = 1000;

/// The most nodes an expression a function is evaluated at has, in a
/// `<functionIterates>`: `x(1-x)` doubles them each time, so past it an
/// iterate is its number, or a blank where it holds a symbol
/// (`cells-limit-reached`, at load).
pub(crate) const MAX_INPUT_NODES: usize = 1 << 15;

/// The deepest such an expression may be: a function that nests what it
/// is evaluated at in itself (`(0 = x)`, a fraction of a fraction) adds a
/// level each time, and simplifying it costs more each level than the
/// last. Past it an iterate is its number, or a blank where it holds a
/// symbol, as past [`MAX_INPUT_NODES`] (the 12-29 nightly fuzz timeout).
pub(crate) const MAX_INPUT_DEPTH: usize = 64;

/// The most choices of a `<choiceInput>` an answer chooses among.
pub(crate) const MAX_CHOICES: usize = MAX_VEC_IN - 1;

/// The most cases of a `<conditionalContent>`.
pub(crate) const MAX_CASES: usize = MAX_VEC_IN - 1;

/// How many (credit, weight) pairs one weighted-mean operator averages; a
/// longer list is averaged in chunks.
pub(crate) const SCORE_CHUNK: usize = MAX_VEC_IN / 2;

/// The most components one build makes, repeat iterations counted as
/// components (an iteration of an empty body makes none). A build peaks
/// at about 2 KB a component, so this keeps one under about 600 MB of
/// wasm32's 4 GB. A build that would make more is refused with
/// `cells-too-large`: at load when the counts are the source's
/// constants, which the compile's check bounds and boxes the repeat for;
/// else when a count a student asks for would pass it, which the rebuild
/// refuses, leaving the document as it was.
///
/// Under the fuzzer (`cfg(fuzzing)`) it is 20,000, four times the largest
/// seed (`sir`). A rebuild costs as many components as it makes, and a
/// count a student types into a repeat's `for` asks for up to this many
/// (#3576): at 250,000 one act of a fuzz input can run past the nightly's
/// time limit, which reports it as a hang. At 20,000 a larger count is
/// refused with `cells-too-large`, a path the fuzzer then reaches far more
/// often, and what it looks for (a panic, a stack overflow, an allocation
/// trap) doesn't need the larger documents.
pub(crate) const MAX_COMPONENTS: usize = if cfg!(fuzzing) { 20_000 } else { 250_000 };

/// The most slots one build makes, a bound on its cells (two props that
/// share a cell are two slots): checked with [`MAX_COMPONENTS`].
pub(crate) const MAX_CELLS: usize = 5_000_000;

/// The longest string, in bytes, a running program makes (a join, a
/// value's text): a longer one is cut at a character boundary. Each
/// distinct string a tick makes stays in the document's table.
pub(crate) const MAX_TEXT_LEN: usize = 1 << 20;

/// The most bytes the document's string table holds, the source's
/// strings and those the program made: past it a new string is the
/// missing value. Far below `u32::MAX`, which its offsets are.
pub(crate) const MAX_TEXT_TABLE: usize = 256 << 20;

/// The most follow-up ticks one tick runs (ADR 0042): buttons pressed by a
/// condition's rise or by what they wait on, which may press others.
pub(crate) const MAX_FOLLOW_UPS: u32 = 64;

/// The most presses one press of a `<triggerSet>` or of a call of one makes,
/// those of the sets in it and of what is chained to them included: one that
/// calls itself twice would double them at each of its `MAX_FOLLOW_UPS`
/// levels.
pub(crate) const MAX_PRESSES: u32 = 4096;

/// The most levels of exponent `sym::workarounds::regroup_powers`
/// rewrites, a signed exponent or a chain of powers each a level, before it
/// leaves the rest to the engine: it recurses once a level. math-expressions
/// bounds the nesting it parses itself (its `MAX_PARSE_DEPTH`, 11 brackets;
/// ADR 0115).
pub(crate) const MAX_MATH_NESTING: usize = 128;

/// The longest chain of terms math text may hold, and the deepest tree it
/// lowers to (ADR 0115): a sum or a product of many terms is a chain as deep
/// as its terms, constants among them, which math-expressions' parser
/// (`flatten`, a juxtaposition) and every walk of the parse arena recurse
/// through. Longer text is refused with `cells-bad-math` before the engine
/// reads it (`sym::workarounds::longest_chain`). A math holds up to
/// [`MAX_REFERENCES`] references, so a sum of them must be read. On a 1 MB
/// stack, wasm32's, a release build reads a chain of 1000 terms
/// (`tests/math_depth.rs`).
pub(crate) const MAX_MATH_DEPTH: usize = 512;

/// The deepest tree, and the most nodes, of the text as written a lowered
/// math gives math that reads it (`SymKind::NumberAsWritten`): past either
/// it gives its number, as right a value. Each math that reads another adds
/// a level (`<math>$m1+1</math>`, a chain or a running sum of hundreds), and
/// one that reads it twice doubles it, where the numbers cost nothing.
pub(crate) const MAX_WRITTEN_DEPTH: usize = 64;
pub(crate) const MAX_WRITTEN_NODES: usize = 2048;

/// The most ports one element is planned with, its props and the hidden
/// ports its planner adds (a `<conditionalContent>`'s conditions, an
/// answer's comparisons, a choice input's ports per choice). A port is
/// two bytes; the bound keeps an element's slots few. An element planned
/// with more is refused with `cells-too-large`, naming what to split, at
/// whichever stage planned it (`refuse_past_max_ports`).
pub(crate) const MAX_PORTS: usize = 4096;

/// The most distinct references in one math template (its leaves).
pub(crate) const MAX_REFERENCES: usize = u8::MAX as usize;

const _: () = {
    let byte = u8::MAX as usize;
    assert!(MAX_VEC_IN <= byte);
    assert!(MAX_VEC_IN <= MAX_WIDE_VEC_IN && MAX_WIDE_VEC_IN <= byte);
    assert!(2 * MAX_RIGID_VERTICES + 3 <= byte, "a polygon's shape");
    assert!(3 * MAX_VERTICES <= MAX_PORTS, "a polygon's ports");
    assert!(4 * MAX_LISTED_ITEMS <= MAX_PORTS, "a list's ports");
    // `Choose` reads one cell more than it chooses among.
    assert!(MAX_CHOICES < MAX_VEC_IN, "an answer's choices");
    assert!(MAX_CASES < MAX_VEC_IN, "a conditionalContent's cases");
    assert!(2 * SCORE_CHUNK <= MAX_VEC_IN, "a chunk of scores");
    assert!(MAX_REFERENCES <= byte);
};

/// `n` as the byte the core stores a count in. Panics if `n` exceeds a
/// byte, which is a core bug.
#[track_caller]
pub(crate) fn byte(n: usize) -> u8 {
    u8::try_from(n).unwrap_or_else(|_| panic!("a count of {n} where the core holds at most 255"))
}

/// `n` as the two bytes the core stores the count of a list's entries in.
/// Panics if `n` exceeds them, which is a core bug.
#[track_caller]
pub(crate) fn two_bytes(n: usize) -> u16 {
    u16::try_from(n).unwrap_or_else(|_| panic!("a count of {n} where the core holds at most 65535"))
}
