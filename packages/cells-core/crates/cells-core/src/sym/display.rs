//! How a math value shows: rounded for display, then written as LaTeX, as
//! the current core's `mathDisplayString` writes a math's `latex`
//! (`roundForDisplay`, then `toLatex` with `buildNumberDisplayParameters`).
//! The rounding is the display's only: the value keeps every digit.

use math_expressions as me;
use me::expr::SeqKind;
use me::{Expr, LatexOpts, MathConst, Number, TextOpts};

/// The number-display settings of a math, a point, ...: `displayDigits`,
/// `displayDecimals`, `displaySmallAsZero`, `padZeros`,
/// `avoidScientificNotation` and `displayBlanks`, with the current core's
/// defaults.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Display {
    /// Significant digits; below 1 rounds by decimals only.
    pub digits: f64,
    /// Decimal places kept at least; not finite rounds by digits only.
    pub decimals: f64,
    /// A number smaller than this shows as 0 (when rounding by digits).
    pub small_as_zero: f64,
    /// Pad with zeros to the digits and decimals asked for.
    pub pad_zeros: bool,
    /// Write every number positionally, however large or small.
    pub avoid_scientific_notation: bool,
    /// Show a blank as `＿`, else as nothing.
    pub show_blanks: bool,
}

impl Default for Display {
    fn default() -> Self {
        Display {
            digits: 3.0,
            decimals: 2.0,
            small_as_zero: 1e-14,
            pad_zeros: false,
            avoid_scientific_notation: false,
            show_blanks: true,
        }
    }
}

/// `e` with a `<periodicSet>`'s value, the engine's
/// `discrete_infinite_set`, under the name DoenetML gives it.
fn named(e: Expr) -> Expr {
    match e {
        Expr::OtherOp(name, args) if name.name() == "discrete_infinite_set" => {
            Expr::OtherOp(me::Sym::new("periodic_set"), args)
        }
        e => e,
    }
}

impl Display {
    /// `e` rounded for display: to `digits` significant digits but never
    /// below `decimals` places, then small numbers set to 0.
    pub fn round(&self, e: &Expr) -> Expr {
        let rounded = me::round_numbers_to_precision_plus_decimals(e, self.digits, self.decimals);
        if self.digits > 0.0 && self.small_as_zero > 0.0 {
            me::set_small_zero(&rounded, self.small_as_zero)
        } else {
            rounded
        }
    }

    /// The LaTeX options the settings ask for.
    fn latex_opts(&self) -> LatexOpts {
        let pad = |v: f64, ok: bool| (self.pad_zeros && ok).then_some(v.max(0.0) as u32);
        LatexOpts {
            pad_to_decimals: pad(self.decimals, self.decimals.is_finite()),
            pad_to_digits: pad(self.digits, self.digits >= 1.0),
            avoid_scientific_notation: self.avoid_scientific_notation,
            show_blanks: self.show_blanks,
            ..LatexOpts::default()
        }
    }

    /// `e` as LaTeX, rounded for display.
    pub fn latex(&self, e: &Expr) -> String {
        let e = super::applied::shown(e);
        super::piecewise::to_latex(&named(self.round(e)), &self.latex_opts())
    }

    /// The number `v` as LaTeX, rounded for display: what a math holding
    /// a number shows.
    pub fn number_latex(&self, v: f64) -> String {
        self.latex(&number(v))
    }

    /// The text options the settings ask for, as [`Display::latex_opts`].
    fn text_opts(&self) -> TextOpts {
        let latex = self.latex_opts();
        TextOpts {
            pad_to_decimals: latex.pad_to_decimals,
            pad_to_digits: latex.pad_to_digits,
            avoid_scientific_notation: self.avoid_scientific_notation,
            show_blanks: self.show_blanks,
            ..TextOpts::default()
        }
    }

    /// `e` as text, rounded for display: the current core's `text` of a
    /// math (ADR 0071).
    pub fn text(&self, e: &Expr) -> String {
        let e = super::applied::shown(e);
        me::to_text(&named(self.round(e)), &self.text_opts())
    }

    /// The number `v` as text, rounded for display: the current core's
    /// `text` of a number.
    pub fn number_text(&self, v: f64) -> String {
        self.text(&number(v))
    }

    /// The number `v` rounded for display, as a number: the current core's
    /// `valueForDisplay` of a number. A NaN or an infinity is itself.
    pub fn round_number(&self, v: f64) -> f64 {
        if !v.is_finite() {
            return v;
        }
        match self.round(&number(v)) {
            Expr::Num(n) => n.to_f64(),
            e => super::engine::evaluate_to_constant(&e).map_or(v, |z| z.re),
        }
    }

    /// A point's coordinates `values` as LaTeX, rounded for display: a
    /// vector of two or more, as the current core's `coords`, else the
    /// one number.
    pub fn coords_latex(&self, values: &[f64]) -> String {
        self.coords_latex_with(values, |_| None)
    }

    /// [`Self::coords_latex`], a coordinate that is a symbolic number
    /// written as the expression `symbolic` gives for it (#3441).
    pub(crate) fn coords_latex_with(
        &self,
        values: &[f64],
        symbolic: impl Fn(f64) -> Option<Expr>,
    ) -> String {
        let entry = |v: f64| symbolic(v).unwrap_or_else(|| number(v));
        match values {
            [v] => self.latex(&entry(*v)),
            _ => {
                let entries = values.iter().map(|&v| entry(v)).collect();
                self.latex(&Expr::Seq(SeqKind::Vector, entries))
            }
        }
    }
}

/// `v` as an expression: a number, or the constant an infinity or a NaN
/// is.
fn number(v: f64) -> Expr {
    if v.is_nan() {
        Expr::Const(MathConst::NaN)
    } else if v == f64::INFINITY {
        Expr::Const(MathConst::Inf)
    } else if v == f64::NEG_INFINITY {
        Expr::Const(MathConst::NegInf)
    } else {
        Expr::Num(Number::from_f64(v))
    }
}

/// `text` with each subscript and superscript of digits (and `+`, `-`
/// and spaces in parentheses) written in its Unicode form, as the current
/// core's `superSubscriptsToUnicode`: `x_1` is `x₁`, `x^(2+3)` is
/// `x²⁺³`; a number followed by a decimal point is left as written.
pub(crate) fn super_subscripts_to_unicode(text: &str) -> String {
    const SUB: [char; 10] = ['₀', '₁', '₂', '₃', '₄', '₅', '₆', '₇', '₈', '₉'];
    const SUP: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
    let map = |c: char, sup: bool| -> Option<char> {
        match c {
            '0'..='9' => {
                let d = c as usize - '0' as usize;
                Some(if sup { SUP[d] } else { SUB[d] })
            }
            '+' => Some(if sup { '⁺' } else { '₊' }),
            '-' => Some(if sup { '⁻' } else { '₋' }),
            _ => None,
        }
    };
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '_' || c == '^' {
            let sup = c == '^';
            // Digits not followed by a decimal point.
            let mut j = i + 1;
            while j < chars.len() && chars[j].is_ascii_digit() {
                j += 1;
            }
            if j > i + 1 && chars.get(j) != Some(&'.') {
                out.extend(chars[i + 1..j].iter().filter_map(|&d| map(d, sup)));
                i = j;
                continue;
            }
            // Digits, signs and spaces in parentheses.
            if chars.get(i + 1) == Some(&'(')
                && let Some(len) = chars[i + 2..].iter().position(|&d| d == ')')
            {
                let inner = &chars[i + 2..i + 2 + len];
                if !inner.is_empty()
                    && inner
                        .iter()
                        .all(|&d| d.is_ascii_digit() || matches!(d, ' ' | '+' | '-'))
                {
                    out.extend(inner.iter().filter_map(|&d| map(d, sup)));
                    i += 3 + len;
                    continue;
                }
            }
        }
        out.push(c);
        i += 1;
    }
    out
}

/// [`super_subscripts_to_unicode`] undone: each run of Unicode subscript
/// (superscript) digits and signs written `_(...)` (`^(...)`), so a text
/// a math showed reads back as the math (#2987): `a₇₊₈₋₉₀` is
/// `a_(7+8-90)`, `b²` is `b^(2)`.
pub(crate) fn unicode_to_super_subscripts(text: &str) -> String {
    const SUB: [char; 10] = ['₀', '₁', '₂', '₃', '₄', '₅', '₆', '₇', '₈', '₉'];
    const SUP: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
    let plain = |c: char| -> Option<(bool, char)> {
        if let Some(d) = SUB.iter().position(|&s| s == c) {
            return Some((false, char::from(b'0' + d as u8)));
        }
        if let Some(d) = SUP.iter().position(|&s| s == c) {
            return Some((true, char::from(b'0' + d as u8)));
        }
        match c {
            '₊' => Some((false, '+')),
            '₋' => Some((false, '-')),
            '⁺' => Some((true, '+')),
            '⁻' => Some((true, '-')),
            _ => None,
        }
    };
    let mut out = String::with_capacity(text.len());
    let mut run: Option<(bool, String)> = None;
    let close = |out: &mut String, run: &mut Option<(bool, String)>| {
        if let Some((sup, inner)) = run.take() {
            out.push_str(if sup { "^(" } else { "_(" });
            out.push_str(&inner);
            out.push(')');
        }
    };
    for c in text.chars() {
        match plain(c) {
            Some((sup, p)) => match &mut run {
                Some((s, inner)) if *s == sup => inner.push(p),
                _ => {
                    close(&mut out, &mut run);
                    run = Some((sup, p.to_string()));
                }
            },
            None => {
                close(&mut out, &mut run);
                out.push(c);
            }
        }
    }
    close(&mut out, &mut run);
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn unicode_scripts_read_back_as_written() {
        use super::unicode_to_super_subscripts as back;
        assert_eq!(back("a₂-b²"), "a_(2)-b^(2)");
        assert_eq!(back("a₇₊₈₋₉₀ x²⁺³"), "a_(7+8-90) x^(2+3)");
        assert_eq!(back("x"), "x");
    }

    use super::*;

    fn parse(s: &str) -> Expr {
        me::TextToAst::new(me::TextToAstOptions::default())
            .convert(s)
            .unwrap()
    }

    fn clean(s: String) -> String {
        s.replace(' ', "")
    }

    #[test]
    fn rounds_by_digits_and_decimals_as_the_current_core() {
        // math.test.ts, "display digits and decimals".
        let d = Display::default();
        assert_eq!(clean(d.number_latex(621802.3520303639)), "621802.35");
        let e = parse("31.3835205397397634 x + 4pi");
        assert_eq!(clean(d.latex(&e)), "31.38x+4\\pi");
        let five = Display {
            digits: 5.0,
            decimals: f64::NEG_INFINITY,
            ..d
        };
        assert_eq!(clean(five.number_latex(621802.3520303639)), "621800");
        assert_eq!(clean(five.latex(&e)), "31.384x+4\\pi");
        let dec5 = Display {
            digits: 0.0,
            decimals: 5.0,
            ..d
        };
        assert_eq!(clean(dec5.number_latex(621802.3520303639)), "621802.35203");
    }

    #[test]
    fn pads_zeros_when_asked() {
        let d = Display {
            pad_zeros: true,
            ..Display::default()
        };
        assert_eq!(clean(d.number_latex(2.0)), "2.00");
    }

    #[test]
    fn a_tuple_of_numbers_rounds_each() {
        let d = Display::default();
        assert_eq!(
            clean(d.coords_latex(&[1.23456, -2.0])),
            "\\left(1.23,-2\\right)"
        );
    }

    #[test]
    fn small_numbers_show_as_zero() {
        assert_eq!(clean(Display::default().number_latex(1e-15)), "0");
    }

    #[test]
    fn subscripts_and_superscripts_are_unicode_as_the_current_core_writes_them() {
        assert_eq!(
            super_subscripts_to_unicode("2 x_1 y_23 + z_456 - a_(7 + 8 - 90)"),
            "2 x₁ y₂₃ + z₄₅₆ - a₇₊₈₋₉₀"
        );
        assert_eq!(super_subscripts_to_unicode("u v^2 + x^(-1)"), "u v² + x⁻¹");
        assert_eq!(super_subscripts_to_unicode("x^2.5 + y^a"), "x^2.5 + y^a");
    }
}
