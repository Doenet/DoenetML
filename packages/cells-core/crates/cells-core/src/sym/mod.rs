//! The symbolic side of math cells. A math cell is an `f64` cell holding a
//! [`Handle`] into the document's one [`Engine`]; the core never looks
//! inside an expression, it only calls the engine's operations. A builder
//! [`Tree`] enters the engine through [`Engine::import`]. What a formula is
//! worth is the math crate's to say ([`formula`]); a curve of a constant shape
//! is compiled once, and sampled without the engine.

pub(crate) mod applied;
pub(crate) mod brent;
pub(crate) mod compare;
pub(crate) mod display;
pub(crate) mod engine;
pub(crate) mod extract;
pub(crate) mod extrema;
pub(crate) mod formula;
pub(crate) mod interpolate;
pub(crate) mod latex_input;
pub(crate) mod linear;
pub(crate) mod matrices;
pub(crate) mod ode;
pub(crate) mod parse_opts;
pub(crate) mod piecewise;
pub(crate) mod subset;
pub(crate) mod tree;
pub(crate) mod workarounds;
// chemistry group
pub(crate) mod chemistry;
// math-operators group
pub(crate) mod eigen;
pub(crate) mod factoring;
pub(crate) mod math_ops;
pub(crate) mod pattern;
pub(crate) mod solve;

/// A blank to write on in math notation, as `@doenet/utils`'
/// `MATH_BLANK_LATEX`: what an empty input written inside it shows.
pub(crate) const MATH_BLANK_LATEX: &str = "\\underline{\\hspace{2em}}";

pub use compare::{CompareOpts, SetRel, error_bits};
pub use display::Display;
pub use engine::{Engine, LineMath};
pub use extract::Extract;
pub use parse_opts::{InputLatex, ParseOpts};
pub use subset::SubsetPart;
pub use tree::{Bracketed, Brackets, Connective, Leaf, Relations, Shape, Tree};
// chemistry group
pub use chemistry::{Chem, Column, CompoundPart, IonPart};
// math-operators group
pub use factoring::FactoringOpts;
pub use pattern::PatternOpts;

crate::index::index_type! {
    /// An expression in the [`Engine`]: a position in its store. A math
    /// cell holds one as its `f64` value.
    pub struct Handle;
}

impl Handle {
    /// As a math cell's value.
    pub fn to_value(self) -> f64 {
        self.get() as f64
    }

    /// A math cell's value as the handle it holds. The caller has checked
    /// that it is one (not NaN, in the engine).
    pub fn from_value(v: f64) -> Handle {
        Handle::new(v as u32)
    }
}
