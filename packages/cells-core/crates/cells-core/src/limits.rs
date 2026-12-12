//! Every size the core caps, in one place. Operator input and output counts
//! are stored in a byte and a vector operator's inputs in a fixed array of
//! [`MAX_VEC_IN`], so each cap that feeds one is asserted at compile time
//! to fit.

/// The most inputs one vector operator reads.
pub const MAX_VEC_IN: usize = 64;

/// The most vertices of a polygon.
pub const MAX_VERTICES: usize = 100;

/// The most vertices of a rigid polygon.
pub const MAX_RIGID_VERTICES: usize = (MAX_VEC_IN - 3) / 2;

/// The most entries of a tuple.
pub const MAX_TUPLE: usize = 8;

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
pub(crate) const MAX_COMPONENTS: usize = 250_000;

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

/// The most levels math text nests that the core's parser reads: a
/// bracket, a sign, an exponent, a call's arguments. The parser recurses
/// once per level, and every walk of what it parses as deep, so deeper
/// text is refused with `cells-bad-math` (and not handed to the engine)
/// rather than parsed until the stack runs out. math-expressions refuses
/// brackets past about ten deep itself (its `MAX_PARSE_DEPTH` of 64
/// counts several levels a bracket).
pub(crate) const MAX_MATH_NESTING: usize = 128;

/// The deepest tree math text parses to that the core reads: a sum or a
/// product of many terms is a chain as deep as its terms, constants among
/// them, which every walk of the tree recurses through, the engine's
/// (math-expressions' `flatten`) too. Deeper is refused as
/// [`MAX_MATH_NESTING`] is. A math holds up to [`MAX_REFERENCES`]
/// references, so a sum of them must be read. On a 1 MB stack, wasm32's,
/// a release build reads a chain of 1000 terms (`tests/math_depth.rs`).
pub(crate) const MAX_MATH_DEPTH: usize = 512;

/// The most distinct references in one math template (its leaves).
pub(crate) const MAX_REFERENCES: usize = u8::MAX as usize;

const _: () = {
    let byte = u8::MAX as usize;
    assert!(MAX_VEC_IN <= byte);
    assert!(
        2 * MAX_RIGID_VERTICES + 2 <= MAX_VEC_IN,
        "a polygon's shape"
    );
    assert!(1 + 2 * MAX_VERTICES + 16 <= byte, "a polygon's slots");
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
