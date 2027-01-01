//! How a `<math>` asks its text to be read (ADR 0083): as LaTeX
//! (`format="latex"`), without splitting multi-letter symbols
//! (`splitSymbols="false"`), with other function symbols
//! (`functionSymbols`), with numbers in scientific notation
//! (`parseScientificNotation`, ADR 0104: `1E-15` a number, where text reads
//! `1 E - 15`). Each is a literal attribute; the engine parses the math's
//! text with them wherever it parses that text.

use math_expressions as me;
use me::Expr;

use super::engine::Engine;
use super::{Handle, Leaf, Tree};

/// How math text is parsed, where it is not as the engine parses text by
/// default.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct ParseOpts {
    /// LaTeX, not text.
    pub latex: bool,
    /// Multi-letter symbols kept whole (`xyz` one symbol), where text
    /// splits them by default (`x y z`).
    pub no_split: bool,
    /// The symbols read as functions when applied (`f(x)`), in place of
    /// the default `f` and `g`.
    pub function_symbols: Option<Vec<String>>,
    /// Numbers in scientific notation (`1E-15`), where the engine reads
    /// them as products by default.
    pub scientific: bool,
    /// The references in the text, by their place among them (0 the
    /// first), whose values are function symbols there
    /// (`referencesAreFunctionSymbols`, #2986): the text names them by
    /// their leaves only once the references are planned
    /// ([`ParseOpts::with_function_leaves`]).
    pub ref_functions: Vec<u32>,
    /// LaTeX read as a math input reads what is typed into it
    /// (`Document::parse_math_latex_for`): these strings taken out, then
    /// normalized as the current core's `normalizeLatexString`
    /// (`y_{_{3}}` is `y_{3}`), `U` a union with `union_from_u`. A
    /// `prefillLatex` read at load is read so (CORE-REQUESTS row 137).
    pub input_latex: Option<InputLatex>,
}

/// How a math input reads LaTeX before parsing it: its `removeStrings`
/// and `unionFromU` ([`ParseOpts::input_latex`]).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct InputLatex {
    /// The strings taken out of the LaTeX first.
    pub remove_strings: Vec<String>,
    /// A `U` standing apart is a union.
    pub union_from_u: bool,
}

impl ParseOpts {
    /// These options with the leaves `leaves` (the text's references'
    /// leaf names, in order) of the references [`Self::ref_functions`]
    /// names read as function symbols, beside the others.
    pub(crate) fn with_function_leaves(&self, leaves: &[String]) -> ParseOpts {
        let mut opts = self.clone();
        if opts.ref_functions.is_empty() {
            return opts;
        }
        let mut symbols = opts.function_symbols.take().unwrap_or_else(|| {
            if opts.latex {
                super::engine::latex_options().function_symbols
            } else {
                super::engine::text_options().function_symbols
            }
        });
        for &i in &std::mem::take(&mut opts.ref_functions) {
            if let Some(leaf) = leaves.get(i as usize) {
                symbols.push(leaf.clone());
            }
        }
        opts.function_symbols = Some(symbols);
        opts
    }

    /// Whether these are the default: no options at all.
    pub fn is_default(&self) -> bool {
        *self == ParseOpts::default()
    }

    /// `text` parsed with these options.
    pub(crate) fn convert(&self, text: &str) -> Result<Expr, String> {
        if self.latex {
            let mut opts = super::engine::latex_options();
            opts.parse_scientific_notation = self.scientific;
            if let Some(f) = &self.function_symbols {
                opts.function_symbols = f.clone();
            }
            // Its words kept whole as the current core's
            // `latexToMathFactory` keeps them (`x2y` one symbol; every word
            // without splitting).
            let text = &as_read(text);
            let entered;
            let text = match &self.input_latex {
                Some(input) => {
                    let removed = super::latex_input::remove_strings(text, &input.remove_strings);
                    entered = super::latex_input::normalize(&removed, input.union_from_u);
                    entered.as_str()
                }
                None => text.as_ref(),
            };
            let wrapped = super::latex_input::wrap_words(text, !self.no_split, self.scientific);
            return me::LatexToAst::new(opts)
                .convert(&wrapped)
                .map(|e| super::workarounds::signs_apart(e, text))
                .map(|e| with_empty_sets_written(e, text))
                .map_err(|e| e.to_string());
        }
        let mut opts = super::engine::text_options();
        opts.parse_scientific_notation = self.scientific;
        if self.no_split {
            opts.split_symbols = false;
        }
        if let Some(f) = &self.function_symbols {
            opts.function_symbols = f.clone();
        }
        let text = &as_read(text);
        me::TextToAst::new(opts)
            .convert(&super::workarounds::regroup_powers(text))
            .map(|e| super::workarounds::signs_apart(e, text))
            .map(|e| with_empty_sets_written(e, text))
            .map_err(|e| e.to_string())
    }
}

/// Parsing with options: as [`Engine::parse_tree`], [`Engine::parse_constant`]
/// and [`Engine::is_written`] parse text, with `opts` when given.
impl Engine {
    /// [`Engine::parse`], the text read with `opts` (ADR 0098: what a
    /// student types into an input that keeps multi-letter symbols whole).
    pub fn parse_as(&mut self, text: &str, opts: Option<&ParseOpts>) -> Result<Handle, String> {
        match opts {
            None => self.parse(text),
            Some(o) => {
                let e = o.convert_blank(text)?;
                Ok(self.push(e))
            }
        }
    }

    /// [`Engine::math_of_text`], the text read with `opts`: the blank
    /// where it is no math.
    pub fn math_of_text_as(&mut self, text: &str, opts: &ParseOpts) -> Handle {
        // A blank to write on is the blank, as in its text (#4267).
        let text = match opts.latex {
            true => text.replace(super::MATH_BLANK_LATEX, "\u{ff3f}"),
            false => text.to_string(),
        };
        let several = !opts.latex && crate::components::one_value::comma_outside_brackets(&text);
        let e = match several {
            true => Expr::Blank,
            false => opts.convert_blank(&text).unwrap_or(Expr::Blank),
        };
        self.push(e)
    }

    /// Whether `text` is one math read with `a` or with `b`.
    pub fn reads_alike(
        &mut self,
        text: &str,
        a: Option<&ParseOpts>,
        b: Option<&ParseOpts>,
    ) -> bool {
        let mut read = |opts: Option<&ParseOpts>| match opts {
            None => self.convert_text(text).ok(),
            Some(o) => o.convert_blank(text).ok(),
        };
        a == b || read(a).is_some_and(|x| read(b) == Some(x))
    }

    /// [`Engine::parse_tree`], the text read with `opts`.
    pub fn parse_tree_as<L: Leaf>(
        &mut self,
        text: &str,
        opts: Option<&ParseOpts>,
    ) -> Result<Tree<L>, String> {
        match opts {
            None => self.parse_tree(text),
            Some(o) => self.tree_of(o.convert_blank(text)?, text),
        }
    }

    /// [`Engine::parse_constant`], the text read with `opts`.
    pub fn parse_constant_as(
        &mut self,
        text: &str,
        opts: Option<&ParseOpts>,
    ) -> Result<Handle, String> {
        match opts {
            None => self.parse_constant(text),
            Some(o) => {
                let e = o.convert_blank(text)?;
                self.constant_of(e, text)
            }
        }
    }

    /// Whether the engine reads `text` (with `opts`) whole as a math
    /// cell's expression: as a tree, or as constant text a tree cannot say
    /// (a relation) when `constant`. What the compile does not lower
    /// (`\frac{x}{z}` as LaTeX, `x^()`) the engine may read (ADR 0083,
    /// ADR 0115); a missing operand reads as the blank, as the current core
    /// shows it.
    pub fn reads(&mut self, text: &str, opts: Option<&ParseOpts>, constant: bool) -> bool {
        if self.parse_tree_as::<u32>(text, opts).is_ok() {
            return true;
        }
        constant && self.parse_constant_as(text, opts).is_ok()
    }
}

impl ParseOpts {
    /// [`ParseOpts::convert`], empty text the blank expression.
    fn convert_blank(&self, text: &str) -> Result<Expr, String> {
        if text.trim().is_empty() {
            return Ok(Expr::Blank);
        }
        self.convert(text)
    }
}

/// `text` as math reads it: a `$` the parser wrote with a zero-width space
/// after it (`&#36;x`, so that it is no reference) read as the `$` alone,
/// as the current core's `decodeXMLEntities` reads it (`$ x`).
pub(crate) fn as_read(text: &str) -> std::borrow::Cow<'_, str> {
    if text.contains("$\u{200B}") {
        std::borrow::Cow::Owned(text.replace("$\u{200B}", "$"))
    } else {
        std::borrow::Cow::Borrowed(text)
    }
}

/// `e`, read from `text`, with each set written with nothing in it
/// (`{}`, `\{\}`), which the parser reads as a set holding a blank, the
/// empty set, as the current core's `withEmptySetsWritten` (LISTS-2.9):
/// `{x, {}}` is a set holding `x` and the empty set. With no `{` in the
/// text it writes no set, and `e` is not walked.
pub(crate) fn with_empty_sets_written(e: Expr, text: &str) -> Expr {
    if !text.contains('{') {
        return e;
    }
    empty_sets_written(&e)
}

fn empty_sets_written(e: &Expr) -> Expr {
    use me::expr::SeqKind;
    match e {
        Expr::Seq(SeqKind::Set, xs) if matches!(xs.as_slice(), [Expr::Blank]) => {
            Expr::Seq(SeqKind::Set, Vec::new())
        }
        _ => with_parts(e, &empty_sets_written),
    }
}

/// `e` with each of its parts (an operand, an entry, an exponent) what `f`
/// makes of it; `e` itself where it has none.
pub(super) fn with_parts(e: &Expr, f: &dyn Fn(&Expr) -> Expr) -> Expr {
    match e {
        Expr::Num(_)
        | Expr::Sym(_)
        | Expr::Const(_)
        | Expr::Bool(_)
        | Expr::RootOf { .. }
        | Expr::Blank
        | Expr::Ldots => e.clone(),
        Expr::Add(xs) => Expr::Add(xs.iter().map(f).collect()),
        Expr::Mul(xs) => Expr::Mul(xs.iter().map(f).collect()),
        Expr::And(xs) => Expr::And(xs.iter().map(f).collect()),
        Expr::Or(xs) => Expr::Or(xs.iter().map(f).collect()),
        Expr::Union(xs) => Expr::Union(xs.iter().map(f).collect()),
        Expr::Intersect(xs) => Expr::Intersect(xs.iter().map(f).collect()),
        Expr::Div(a, b) => Expr::Div(Box::new(f(a)), Box::new(f(b))),
        Expr::Pow(a, b) => Expr::Pow(Box::new(f(a)), Box::new(f(b))),
        Expr::Index(a, b) => Expr::Index(Box::new(f(a)), Box::new(f(b))),
        Expr::Neg(x) => Expr::Neg(Box::new(f(x))),
        Expr::Not(x) => Expr::Not(Box::new(f(x))),
        Expr::Prime(x) => Expr::Prime(Box::new(f(x))),
        Expr::Apply(h, xs) => Expr::Apply(Box::new(f(h)), xs.iter().map(f).collect()),
        Expr::Seq(k, xs) => Expr::Seq(*k, xs.iter().map(f).collect()),
        Expr::Interval { endpoints, closed } => Expr::Interval {
            endpoints: Box::new((f(&endpoints.0), f(&endpoints.1))),
            closed: *closed,
        },
        Expr::Relation { operands, ops } => Expr::Relation {
            operands: operands.iter().map(f).collect(),
            ops: ops.clone(),
        },
        Expr::Matrix(m) => Expr::Matrix(m.map(f)),
        Expr::OtherOp(name, xs) => Expr::OtherOp(*name, xs.iter().map(f).collect()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A `<math format="latex">`'s LaTeX read as the current core's
    /// `latexToMathFactory` reads it: a word holding a digit one symbol,
    /// and without splitting every word (`xy`), its text as that core
    /// writes it.
    #[test]
    fn latex_keeps_words_whole_as_the_current_core_does() {
        let text = |latex: &str, no_split: bool| {
            let opts = ParseOpts {
                latex: true,
                no_split,
                ..ParseOpts::default()
            };
            let e = me::expr::flatten(opts.convert(latex).unwrap());
            super::super::Display::default().text(&e)
        };
        assert_eq!(text("xy x2y 2x", false), "x y x2y * 2 x");
        assert_eq!(text("xy x2y 2x", true), "xy x2y * 2 x");
        assert_eq!(text("xy+uv", true), "xy + uv");
        assert_eq!(text("xy+uv", false), "x y + u v");
    }

    /// A set written with nothing in it is the empty set, in text and in
    /// LaTeX, as the current core reads it; a blank written is a blank.
    #[test]
    fn a_set_written_empty_is_the_empty_set() {
        let shown = |text: &str, latex: bool| {
            let opts = ParseOpts {
                latex,
                ..ParseOpts::default()
            };
            super::super::Display::default().text(&opts.convert(text).unwrap())
        };
        assert_eq!(shown("{}", false), "{}");
        assert_eq!(shown("{ }", false), "{}");
        assert_eq!(shown("{x, {}}", false), "{x, {}}");
        assert_eq!(shown("[{}, 2)", false), "[{}, 2)");
        assert_eq!(shown(r"\{\}", true), "{}");
        assert_eq!(shown(r"\left\{ \right\}", true), "{}");
        assert_eq!(shown("(x, )", false), "(x, ＿)");
    }

    /// A `$` the parser wrote with a zero-width space after it (`&#36;x`)
    /// reads as the `$` alone, in text and in LaTeX, as the current core
    /// reads it.
    #[test]
    fn a_dollar_written_as_text_is_read_as_one() {
        assert_eq!(as_read("$\u{200B}x"), "$x");
        assert_eq!(as_read("a$b"), "a$b");
        let text = |t: &str| {
            let e = ParseOpts::default().convert(t).unwrap();
            super::super::Display::default().text(&e)
        };
        assert_eq!(text("$\u{200B}x"), "$ x");
    }

    /// LaTeX read as a math input reads an entry: its strings taken out
    /// and normalized first, a script of a script written once.
    #[test]
    fn latex_read_as_an_entry_is_normalized_first() {
        let text = |latex: &str, input_latex: Option<InputLatex>| {
            let opts = ParseOpts {
                latex: true,
                input_latex,
                ..ParseOpts::default()
            };
            let e = me::expr::flatten(opts.convert(latex).unwrap());
            super::super::display::super_subscripts_to_unicode(
                &super::super::Display::default().text(&e),
            )
        };
        let entry = |remove: &[&str], union_from_u| {
            Some(InputLatex {
                remove_strings: remove.iter().map(|s| s.to_string()).collect(),
                union_from_u,
            })
        };
        assert_eq!(text("y_{_{3}}", entry(&[], false)), "y₃");
        assert_eq!(text("y_{_{3}}", None), "y_＿₃");
        assert_eq!(text("A U B", entry(&[], true)), "A ∪ B");
        assert_eq!(text("3 cm", entry(&["cm"], false)), "3");
    }
}
