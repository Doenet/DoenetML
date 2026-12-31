//! Values of maths, equations, lines, subsets and patterns the spec states
//! and the core had wrong: each test names its issue.

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn p(doc: &Document) -> String {
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

fn codes(doc: &Document) -> Vec<&str> {
    doc.diagnostics().iter().map(|d| d.code).collect()
}

fn shows(src: &str, text: &str) {
    let doc = load(src).unwrap();
    assert_eq!(p(&doc), text, "{src}");
    assert!(codes(&doc).is_empty(), "{src}: {:?}", doc.diagnostics());
}

/// An amount of dollars isn't a number, but two amounts compare, and an
/// order reads the number (`boolean.compare`, #5576).
#[test]
fn an_amount_of_dollars_is_not_its_number() {
    shows(
        r#"<p name="p"><boolean>$5 = 5</boolean> <boolean>5 = $5</boolean> <boolean>$5 != 5</boolean> <boolean>$5 = $3+$2</boolean> <boolean>$3 = $12/4</boolean> <boolean>$5 > 3</boolean> <boolean>50% = 0.5</boolean></p>"#,
        "false false true true true true true",
    );
}

/// A parabola that is a line has a blank vertex (VALUES-2.3, #5871).
#[test]
fn a_parabola_of_three_points_on_a_line_has_a_blank_vertex() {
    let doc = load(
        r#"<setup><parabola name="q" through="(1,1) (2,2) (3,3)"/></setup><p name="p">$q.a|$q.vertex</p>"#,
    )
    .unwrap();
    assert_eq!(p(&doc), "0|(\u{ff3f}, \u{ff3f})");
}

/// A `variable` that names none is an error, and is `x` (DIAGNOSTICS-2.8,
/// #5478), in a subset and in its input.
#[test]
fn a_subset_variable_that_is_no_symbol_is_read_as_not_written() {
    let doc =
        load(r#"<p name="p"><subsetOfReals variable="3">x &gt; 1</subsetOfReals></p>"#).unwrap();
    assert_eq!(p(&doc), "(1, ∞)");
    assert_eq!(codes(&doc), ["doenet-w0017"]);
    let doc =
        load(r#"<subsetOfRealsInput name="i" variable="3" prefill="x &gt; 1"/><p name="p">$i</p>"#)
            .unwrap();
    assert_eq!(p(&doc), "(1, ∞)");
    assert_eq!(codes(&doc), ["doenet-w0017"]);
    // One with a subscript names one.
    let doc = load(r#"<p name="p"><subsetOfReals variable="x_1">x_1 &gt; 1</subsetOfReals></p>"#)
        .unwrap();
    assert_eq!(p(&doc), "(1, ∞)");
    assert!(codes(&doc).is_empty(), "{:?}", doc.diagnostics());
}

/// A solution that doesn't depend on a letter without a value is one
/// (solveEquations.solutions, #5509).
#[test]
fn a_solution_whatever_a_letter_is() {
    shows(
        r#"<setup><solveEquations name="a">x^2-a=0</solveEquations><solveEquations name="b">a^2=4</solveEquations><solveEquations name="c" variables="b">ab=0</solveEquations><solveEquations name="d">a(x-2)(x+3)=0</solveEquations><solveEquations name="e">(x-1)(x-a)=0</solveEquations></setup><p name="p">$a.numSolutions|$b.numSolutions|$c.solutions|$d.numSolutions|$e.numSolutions</p>"#,
        "0|0|0|2|1",
    );
}

/// An equation with no value whatever its letters are is a warning at the
/// tag (solveEquations.not-solvable, #5510).
#[test]
fn an_equation_that_cannot_be_evaluated_is_a_warning() {
    let doc = load(
        r#"<solveEquations name="s">x_(2t)=1</solveEquations><p name="p">$s.numSolutions</p>"#,
    )
    .unwrap();
    assert_eq!(p(&doc), "0");
    assert_eq!(codes(&doc), ["doenet-w0057"]);
    for equation in ["x=t", "x_1=2", "log_2(x)=3", "sin^2(x)=1"] {
        let src = format!("<solveEquations>{equation}</solveEquations>");
        let doc = load(&src).unwrap();
        assert!(codes(&doc).is_empty(), "{src}: {:?}", doc.diagnostics());
    }
}

/// A math made from a line the graph draws by another tag is its equation
/// (REFERENCES-2.2, #5565).
#[test]
fn a_math_made_from_an_equilibrium_or_best_fit_line_is_its_equation() {
    shows(
        r#"<graph decorative><equilibriumLine name="e">y=x</equilibriumLine></graph><p name="p"><math>$e</math> <math extend="$e"/></p>"#,
        "y = x y = x",
    );
}

/// A `<latex>` in a `<math>` is the math it writes, named or not
/// (VALUES-2.7, #5505).
#[test]
fn a_latex_with_no_name_in_a_math_is_its_math() {
    shows(
        r#"<p name="p"><math><latex>\frac{1}{x}</latex></math>|<math><latex>x^2</latex>+1</math>|<number><latex>\frac{1}{2}</latex></number></p>"#,
        "1/x|x² + 1|0.5",
    );
}

/// The name made for a match is read, with the warning that suggests the
/// index (PROPERTIES-1.5, #5872); names of no entry stay errors.
#[test]
fn a_pattern_match_by_its_entry_name() {
    let doc = load(
        r#"<setup><matchesPattern name="a" pattern="()x+()">3x+2</matchesPattern></setup><p name="p">$a.patternMatch2 $a.patternMatches[2]</p>"#,
    )
    .unwrap();
    assert_eq!(p(&doc), "2 2");
    assert_eq!(codes(&doc), ["cells-entry-name"]);
    for name in ["patternMatch0", "patternMatch"] {
        let src = format!(
            r#"<setup><matchesPattern name="a" pattern="()x+()">3x+2</matchesPattern></setup><p name="p">$a.{name}</p>"#
        );
        let doc = load(&src).unwrap();
        assert_eq!(codes(&doc), ["doenet-e0106"], "{src}");
    }
}
