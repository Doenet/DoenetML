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

/// Types `v` in input `name`.
fn typed(doc: &mut Document, name: &str, v: &str) {
    let c = doc.resolve_path(name).unwrap();
    let h = doc.parse_math(v).unwrap();
    doc.act(c, "updateImmediateValue", &[h]);
    doc.act(c, "updateValue", &[]);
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

/// `pointsClosed` lists booleans, shown as such (subsetOfReals.properties,
/// #5470), each a boolean wherever one is read.
#[test]
fn whether_a_subsets_points_are_in_it_is_a_list_of_booleans() {
    shows(
        r#"<setup><subsetOfReals name="i">[-1,2)</subsetOfReals></setup><p name="p">$i.pointsClosed|$i.pointsClosed[2]|<boolean>not $i.pointsClosed[2]</boolean>|<boolean extend="$i.pointsClosed[1]"/>|<conditionalContent><case condition="$i.pointsClosed[1]">yes</case><else>no</else></conditionalContent></p>"#,
        "true, false|false|true|true|yes",
    );
    let doc = load(
        r#"<subsetOfRealsInput name="S" prefill="(0,1) union {4}"/><p name="p">$S.pointsClosed|$S.pointsClosed[3]</p>"#,
    )
    .unwrap();
    assert_eq!(p(&doc), "false, false, true|true");
}

/// A text and whether it is a number, of one value, are two cells.
#[test]
fn a_value_read_two_ways_is_two_values() {
    shows(
        r#"<setup><point name="P" x="3" y="2"/></setup><p name="p">$P.x.text $P.x.isNumber $P.x.text</p>"#,
        "3 true 3",
    );
}

/// Text beside `<math>`s makes one math of them all, in a matrix too
/// (#5384); with none, the last is used.
#[test]
fn text_and_maths_in_a_matrix_are_one_math() {
    shows(
        r#"<setup><matrix name="M"><math>x</math></matrix></setup><p name="p"><matrix>1+<math>2</math>+<math>3</math></matrix>|<matrix>2<math>x</math></matrix>|<matrix numRows="2">2<math>x</math>+1</matrix>|<matrix copy="$M">1+<math>y</math></matrix></p>"#,
        "[[1 + 2 + 3]]|[[2 x]]|[[2 x + 1], [0]]|[[1 + y]]",
    );
    let doc = load(r#"<p name="p"><matrix><math>1</math> <math>2</math></matrix></p>"#).unwrap();
    assert_eq!(p(&doc), "[[2]]");
}

/// The settings of a matrix, and of a row, reach the `<math>`s and the
/// references in them, and its text (INHERITANCE-1.8, #5364).
#[test]
fn a_matrix_gives_its_entries_its_settings() {
    shows(
        r#"<p name="p"><matrix functionSymbols="h"><row><math>h(x)</math> h(x)</row></matrix>|<matrix><column functionSymbols="h"><math>h(x)</math> <math functionSymbols="f">h(x)</math></column></matrix>|<matrix parseScientificNotation><row>1E2 <math>1E2</math></row></matrix>|<matrix splitSymbols="false"><row>xy <math splitSymbols>yz</math> <math>zx</math></row></matrix></p>"#,
        "[[h(x), h(x)]]|[[h(x)], [h x]]|[[100, 100]]|[[xy, y z, zx]]",
    );
    shows(
        r#"<setup><math name="f">f</math><math name="g">g</math></setup><p name="p"><matrix referencesAreFunctionSymbols="$f"><row>$f(x) $g(x)</row><row referencesAreFunctionSymbols="$g">$f(x) $g(x)</row></matrix></p>"#,
        "[[f(x), g x], [f x, g(x)]]",
    );
    shows(
        r#"<setup><matrix name="B" displayBlanks="false"><row>2+() 3+()</row></matrix></setup><p name="p">$B.text $B.displayBlanks</p>"#,
        "[[2 + , 3 + ]] false",
    );
}

/// A text substitute puts its replacement in as written (#5370), and an
/// accented letter is a letter (#5371).
#[test]
fn a_text_substitute_takes_its_replacement_as_written() {
    shows(
        r#"<p name="p"><substitute type="text" match="x" replacement="$$">axb</substitute>|<substitute type="text" match="x" replacement="[$&amp;]">axb</substitute>|<substitute matchWholeWord type="text" match="caf" replacement="Z">café caf</substitute></p>"#,
        "a$$b|a[$&]b|café Z",
    );
}

/// The name of a function counts as a symbol where a change to a
/// substitute is refused (substitute.change, #5372).
#[test]
fn a_change_to_a_substitute_counts_a_functions_name() {
    let mut doc = load(
        r#"<setup><math name="o">f(x)+f</math><substitute name="s" match="f" replacement="g">$o</substitute><math name="q">g(x)+f</math><substitute name="t" match="f" replacement="g">$q</substitute></setup><mathInput name="i" bindValueTo="$s"/><mathInput name="j" bindValueTo="$t"/><p name="p">$o|$q</p>"#,
    )
    .unwrap();
    let mut typed = |name: &str, v: &str| {
        let c = doc.resolve_path(name).unwrap();
        let h = doc.parse_math(v).unwrap();
        doc.act(c, "updateImmediateValue", &[h]);
        doc.act(c, "updateValue", &[]);
        p(&doc)
    };
    assert_eq!(typed("i", "g(x)+f(2)"), "f(x) + f|g(x) + f");
    assert_eq!(typed("j", "g(x)+2g"), "f(x) + f|g(x) + f");
    assert_eq!(typed("i", "g(x)+2"), "f(x) + 2|g(x) + f");
}

/// What a matrix writes as text is a math of its own, which a change
/// reaches (#5374).
#[test]
fn a_matrix_of_text_takes_a_change() {
    let mut doc = load(
        r#"<setup><matrix name="B">2x</matrix><matrix name="C" numRows="2">3</matrix></setup><mathInput name="i" bindValueTo="$B[1][1]"/><mathInput name="j" bindValueTo="$C[1][1]"/><p name="p">$B|$C</p>"#,
    )
    .unwrap();
    assert_eq!(p(&doc), "[[2 x]]|[[3], [0]]");
    typed(&mut doc, "i", "8");
    typed(&mut doc, "j", "y");
    assert_eq!(p(&doc), "[[8]]|[[y], [0]]");
}

/// A size written cuts or fills out a matrix of one math, and a change
/// reaches its entries, those filled in included (#5373).
#[test]
fn a_matrix_of_one_math_has_the_size_written() {
    let mut doc = load(
        r#"<setup><matrix name="A"><row>1 2 3</row></matrix><matrix name="C" numRows="2" numColumns="2">$A</matrix></setup><mathInput name="i" bindValueTo="$C[1][2]"/><mathInput name="j" bindValueTo="$C[2][2]"/><p name="p">$C|$A</p>"#,
    )
    .unwrap();
    assert_eq!(p(&doc), "[[1, 2], [0, 0]]|[[1, 2, 3]]");
    typed(&mut doc, "i", "9");
    typed(&mut doc, "j", "8");
    assert_eq!(p(&doc), "[[1, 9], [0, 8]]|[[1, 9, 3]]");
}

/// Rows and columns are placed through what isn't seen: a group, a select
/// and a conditional (PLACEMENT-1.1, #5381).
#[test]
fn rows_in_a_group_a_select_or_a_conditional_are_the_matrixs() {
    shows(
        r#"<p name="p"><matrix><group><row>1 2</row><row>3 4</row></group></matrix>|<matrix><group><column>1 2</column></group><column>3</column></matrix></p>"#,
        "[[1, 2], [3, 4]]|[[1, 3], [2, 0]]",
    );
    shows(
        r#"<p name="p"><matrix><select numToSelect="2" withReplacement="true"><option><row>1 2</row></option><option><row>1 2</row></option></select><row>5</row></matrix></p>"#,
        "[[1, 2], [1, 2], [5, 0]]",
    );
    let mut doc = load(
        r#"<booleanInput name="b"/><setup><matrix name="M"><conditionalContent><case condition="$b"><row>3 4 z</row></case><else><row>7</row></else></conditionalContent><row>1 2</row></matrix></setup><mathInput name="i" bindValueTo="$M[1][3]"/><p name="p">$M|$M.numRows $M.numColumns</p>"#,
    )
    .unwrap();
    assert_eq!(p(&doc), "[[7, 0], [1, 2]]|2 2");
    cells_core::testing::request_prop(&mut doc, "b.value", 1.0);
    assert_eq!(p(&doc), "[[3, 4, z], [1, 2, 0]]|2 3");
    typed(&mut doc, "i", "w");
    assert_eq!(p(&doc), "[[3, 4, w], [1, 2, 0]]|2 3");
    cells_core::testing::request_prop(&mut doc, "b.value", 0.0);
    assert_eq!(p(&doc), "[[7, 0], [1, 2]]|2 2");
}

/// A column shorter than the ones after it is filled out (matrix.md).
#[test]
fn a_shorter_column_is_filled_out() {
    shows(
        r#"<p name="p"><matrix><column>1 2</column><column>3</column><column>4 5</column></matrix></p>"#,
        "[[1, 3, 4], [2, 0, 5]]",
    );
}

/// The text and the LaTeX of a math's `value` are the math's, not its
/// number's, rounded as it is; an input's are its math's, not what was
/// typed.
#[test]
fn the_text_of_a_maths_value_is_the_maths() {
    shows(
        r#"<setup><math name="m" displayDigits="2">3.14159x</math><math name="k" displayDigits="2">3.14159</math><math name="v">(x,2)</math><matrix name="M"><row>x</row></matrix></setup><p name="p">$m.value.text|$m.value.latex|$k.value.text|$v.value.text|$M.value.text|$m.value.isNumber</p>"#,
        "3.1 x|3.1 x|3.1|(x, 2)|[[x]]|false",
    );
    let doc = load(
        r#"<mathInput name="i" prefill="y^2"/><p name="p">$i.value.text|$i.value.latex|<repeat for="x y" valueName="v" name="r"><math name="q">$v+1</math></repeat>|$r[1].q.value.text</p>"#,
    )
    .unwrap();
    assert_eq!(p(&doc), "y²|y^{2}|x + 1, y + 1|x + 1");
}

/// What a copy holds of its own is read by its source's settings, where it
/// writes none (COPIES-1.3).
#[test]
fn a_copys_own_content_is_read_by_its_sources_settings() {
    shows(
        r#"<setup><math name="k" functionSymbols="h" splitSymbols="false">h(xy)</math><matrix name="M" functionSymbols="h"><row>h(x)</row></matrix><list name="l" type="math" functionSymbols="h" splitSymbols="false">h(x) ab</list><math name="n" functionSymbols="h">h(u)</math></setup><p name="p"><math copy="$k">h(zz)</math>|<math copy="$k" functionSymbols="g">h(y)+g(yy)</math>|<math copy="$n">$n h(v)</math>|<matrix copy="$M"><row>h(y)</row></matrix>|<list copy="$l"/>|<list copy="$l">h(cd)</list></p>"#,
        "h(zz)|h y + g(yy)|h(u) h(v)|[[h(y)]]|h(x), ab|h(x), ab, h(cd)",
    );
}

/// The text and LaTeX of a prop that stands for a symbol (`radians="a"`)
/// are the symbol's, not its number's, which it has none of
/// (PROPERTIES-1.3).
#[test]
fn the_text_of_a_measure_that_is_a_symbol_is_its_maths() {
    let shown = |angle: &str| {
        let doc = load(&format!(
            r#"<graph>{angle}</graph><p name="p">$t.radians.text|$t.radians.latex|$t.radians.isNumber|$t.degrees.text|$t.radius.text</p>"#
        ))
        .unwrap();
        doc.rendered_text(doc.resolve_path("p").unwrap())
    };
    assert_eq!(
        shown(r#"<angle name="t" radians="a" radius="k"/>"#),
        "a|a|false|180 a/\u{3c0}|k"
    );
    assert_eq!(
        shown(r#"<angle name="t" radians="2"/>"#),
        "2|2|true|114.59|1"
    );
}

/// A coordinate's name after a math's `value` is the value's entry
/// (PROPERTIES-1.3), and an error where it has none.
#[test]
fn a_coordinate_after_a_maths_value_is_its_entry() {
    let mut doc = load(
        r#"<setup><math name="m">(a,4)</math><mathInput name="i" prefill="(b,7)"/><list name="l" type="math">a (b,2)</list></setup><mathInput name="j" bindValueTo="$m.value.x"/><p name="p">$m.value.x|$m.value.y.text|$i.value.x|$i.immediateValue.y|$l[2].x.text</p>"#,
    )
    .unwrap();
    let shown = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    assert_eq!(shown(&doc), "a|4|b|7|b");
    let (j, c) = (doc.resolve_path("j").unwrap(), doc.parse_math("c").unwrap());
    doc.act(j, "updateImmediateValue", &[c]);
    doc.act(j, "updateValue", &[]);
    assert_eq!(shown(&doc), "c|4|b|7|b");
    let doc = load(r#"<setup><math name="k">5</math></setup><p>$k.value.x</p>"#).unwrap();
    let codes: Vec<_> = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .collect();
    assert_eq!(codes, ["cells-no-entry"]);
}

/// What a copy writes of how text is read holds for all the text it is a
/// copy of: a matrix's rows, and the maths and operators written in it,
/// one with a setting of its own aside (INHERITANCE-1.8, COPIES-1.5).
#[test]
fn a_copys_reading_of_text_reaches_what_it_copies() {
    let shown = |setup: &str, content: &str| {
        let doc = load(&format!(
            r#"<setup>{setup}</setup><p name="p">{content}</p>"#
        ))
        .unwrap();
        doc.rendered_text(doc.resolve_path("p").unwrap())
    };
    let (m, copy) = (
        r#"<matrix name="M" functionSymbols="h"><row>h(x) f(x)</row></matrix>"#,
        r#"<matrix copy="$M"/>|<matrix copy="$M" functionSymbols="f"/>|$M"#,
    );
    assert_eq!(shown(m, copy), "[[h(x), f x]]|[[h x, f(x)]]|[[h(x), f x]]");
    assert_eq!(
        shown(
            r#"<math name="m">1+<math>h(x)</math>+<math functionSymbols="f">h(x)</math>+<abs>h(x)</abs></math>"#,
            r#"<math copy="$m" functionSymbols="h"/>|<math copy="$m"/>"#
        ),
        "1 + h(x) + h x + |h(x)||1 + h x + h x + |h x|"
    );
    assert_eq!(
        shown(
            r#"<list name="l" type="math"><math>xy</math></list>"#,
            r#"<list copy="$l" splitSymbols="false"/>|$l"#
        ),
        "xy|x y"
    );
}

/// An extend of a matrix written as text reads the text with its own
/// settings (REFERENCES-2.4).
#[test]
fn an_extend_of_a_matrix_reads_its_text_its_own_way() {
    let doc = load(
        r#"<setup><matrix name="M">(xy,2)</matrix></setup><p name="p"><matrix extend="$M" splitSymbols="false"/>|<matrix extend="$M"/></p>"#,
    )
    .unwrap();
    assert_eq!(p(&doc), "[[xy], [2]]|[[x y], [2]]");
}

/// A circle whose radius is a symbol, written or typed, has it as its
/// radius, and what is computed from it in it, not NaN (PROPERTIES-1.3); a
/// number typed in its place draws the circle.
#[test]
fn a_radius_that_is_a_symbol_is_shown_as_it() {
    let mut doc = load(
        r#"<setup><mathInput name="i" prefill="a"/></setup><graph><circle name="C" radius="$i"/><circle name="D" radius="b" through="(c,1)"/></graph><p name="p">$C.radius|$C.diameter|$C.radius.text|$D.radius|$D.center</p>"#,
    )
    .unwrap();
    assert_eq!(p(&doc), "a|2 a|a|b|(c, -b + 1)");
    let mut entered = |text: &str| {
        let (i, value) = (
            doc.resolve_path("i").unwrap(),
            doc.parse_math(text).unwrap(),
        );
        doc.act(i, "updateImmediateValue", &[value]);
        doc.act(i, "updateValue", &[]);
        p(&doc)
    };
    assert_eq!(entered("4"), "4|8|4|b|(c, -b + 1)");
    // One below 0 is read as not written (circle.definition).
    assert_eq!(entered("-2"), "1|2|1|b|(c, -b + 1)");
    assert_eq!(entered("k"), "k|2 k|k|b|(c, -b + 1)");
}

/// A line whose equation has symbols beside its variables, written or typed,
/// has its slope, intercepts and coefficients as math, as the current core
/// has (#4066), and is no malformed equation; one that isn't linear in its
/// variables has none.
#[test]
fn a_line_of_an_equation_with_symbols_has_its_slope_as_math() {
    let mut doc = load(
        r#"<setup><mathInput name="i" prefill="2"/><mathInput name="e" prefill="y=c x+d"/></setup><graph><line name="l">y=a x+b</line><line name="m" equation="a x+b y=c"/><line name="n">y=$i x+3</line><line name="o" equation="$e"/></graph><p name="p">$l.slope|$l.xIntercept|$l.yIntercept|$l.points[1]|$m.slope|$m.coeff0|$m.coeffVar1|$m.coeffVar2</p><p name="q">$n.slope|$n.xIntercept|$n.coeffVar1|$o.slope|$o.yIntercept</p>"#,
    )
    .unwrap();
    assert_eq!(
        p(&doc),
        "a|-b/a|b|((-a b + 2)/(a² + 1), (2 a + b)/(a² + 1))|-a/b|-c|a|b"
    );
    assert!(
        !(doc.diagnostics().iter()).any(|d| d.code == "doenet-w0004"),
        "{:?}",
        doc.diagnostics()
    );
    let mut entered = |name: &str, text: &str| {
        let (i, value) = (
            doc.resolve_path(name).unwrap(),
            doc.parse_math(text).unwrap(),
        );
        doc.act(i, "updateImmediateValue", &[value]);
        doc.act(i, "updateValue", &[]);
        doc.rendered_text(doc.resolve_path("q").unwrap())
    };
    assert_eq!(entered("i", "4"), "4|-0.75|-4|c|d");
    assert_eq!(entered("i", "k"), "k|-3/k|-k|c|d");
    // Its variable typed as a coefficient: no line (line.not-a-line).
    assert_eq!(entered("i", "x"), "＿|＿|＿|c|d");
    assert_eq!(entered("e", "y=2x+1"), "＿|＿|＿|2|1");
    assert_eq!(entered("e", "y=c x^2"), "＿|＿|＿|＿|＿");
}

/// The text of a value of an input or a component shows by the display
/// settings its value brings, a math input's 10 digits among them
/// (INHERITANCE-1.8).
#[test]
fn the_text_of_a_value_shows_by_its_settings() {
    let mut doc = load(
        r#"<setup><mathInput name="i" prefill="0.1234"/><mathInput name="j" prefill="0.1234567" displayDigits="$d"/><number name="d">2</number></setup><graph><line name="l" through="(0,0.123456) (1,1)" displayDecimals="1"/></graph><p name="p">$i.value.text|$i.value.latex|$i.immediateValue.text|$j.value.text|$l.yIntercept.text</p>"#,
    )
    .unwrap();
    assert_eq!(p(&doc), "0.1234|0.1234|0.1234|0.12|0.1");
    let (i, value) = (
        doc.resolve_path("i").unwrap(),
        doc.parse_math("1.00002").unwrap(),
    );
    doc.act(i, "updateImmediateValue", &[value]);
    doc.act(i, "updateValue", &[]);
    assert_eq!(p(&doc), "1.00002|1.00002|1.00002|0.12|0.1");
}

/// The `value` of an entry of a list is the entry, whose coordinate a name
/// after it is; one it doesn't have is an error (PROPERTIES-1.3).
#[test]
fn a_coordinate_of_the_value_of_an_entry() {
    let doc = load(
        r#"<setup><list name="l" type="math">a (b,c) 3</list></setup><p name="p">$l[2].value.x|$l[2].value.y.text|$l[2].x</p>"#,
    )
    .unwrap();
    assert_eq!(p(&doc), "b|c|b");
    let doc = load(
        r#"<setup><list name="l" type="math">a (b,c)</list></setup><p name="p">$l[2].value.z</p>"#,
    )
    .unwrap();
    assert!(
        (doc.diagnostics().iter()).any(|d| d.code == "cells-no-entry"),
        "{:?}",
        doc.diagnostics()
    );
}

/// The constant a drag gives a line written with none is saved, though its
/// intercept is named, which may be math (line.drag).
#[test]
fn the_constant_a_drag_gives_a_line_is_saved() {
    let doenetml = r#"<mathInput name="a" prefill="2"/><graph><line name="l">y = $a x</line></graph><p name="p">$l.slope|$l.yIntercept</p>"#;
    let mut doc = load(doenetml).unwrap();
    assert_eq!(p(&doc), "2|0");
    let l = doc.resolve_path("l").unwrap();
    let ty = doc.component_type(l);
    let to = [("x1", 0.6), ("y1", -0.8), ("x2", 0.8), ("y2", -0.4)];
    let requests = to.map(|(prop, value)| cells_core::Request {
        cell: doc.comp_cells(l)[ty.prop_index(prop).unwrap()],
        value,
    });
    cells_core::testing::request_unchecked(&mut doc, &requests);
    assert_eq!(p(&doc), "2|-2");
    let state = doc.save_state();
    let mut again = load(doenetml).unwrap();
    again.restore_state(&state).unwrap();
    assert_eq!(p(&again), "2|-2");
}

/// The text of a point's coordinate, or of a circle's center, shows by the
/// digits written on the point or the circle, as they change
/// (INHERITANCE-1.8).
#[test]
fn the_text_of_a_property_shows_by_its_owners_settings() {
    let mut doc = load(
        r#"<mathInput name="dd" prefill="5"/><graph><point name="P" displayDigits="$dd">(1.23456789,2)</point><point name="Q" extend="$P"/><circle name="c" displayDigits="6" center="(1.23456789,2)"/><point name="T" displayDecimals="1">(1.23456789,2)</point><point name="U">(1.23456789,2)</point></graph><p name="p">$P.x.text|$Q.x.latex|$c.center.text|$T.x.text|$U.x.text</p>"#,
    )
    .unwrap();
    assert_eq!(p(&doc), "1.2346|1.2346|(1.23457, 2)|1.2|1.23");
    typed(&mut doc, "dd", "2");
    assert_eq!(p(&doc), "1.2|1.2|(1.23457, 2)|1.2|1.23");
}

/// The points of a line whose coefficients are math are math, as they
/// change, and numbers again once every symbol is one (#4066).
#[test]
fn the_points_of_a_line_with_symbols_are_math() {
    let doc = load(
        r#"<graph><line name="l">y=a x+3</line></graph><p name="p">$l.points[1]|$l.points[2]</p>"#,
    )
    .unwrap();
    assert_eq!(
        p(&doc),
        "((-3 a + 2)/(a² + 1), (2 a + 3)/(a² + 1))|((-3 a + 1)/(a² + 1), (a + 3)/(a² + 1))"
    );
    let mut doc = load(
        r#"<mathInput name="m" prefill="a"/><graph><line name="l">y=$m x</line></graph><p name="p">$l.points</p>"#,
    )
    .unwrap();
    assert_eq!(
        p(&doc),
        "(2/(a² + 1), 2 a/(a² + 1)), (1/(a² + 1), a/(a² + 1))"
    );
    typed(&mut doc, "m", "1");
    assert_eq!(p(&doc), "(-1, -1), (-0.5, -0.5)");
}
