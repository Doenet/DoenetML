//! `hide` and `disabled` of what is in an extend or a copy of a container,
//! read from around it (INHERITANCE-1.5, 1.7, 2.4), as a pruned load and an
//! unpruned one.

mod common;

use cells_core::testing::test_utils::{load, load_unpruned};
use common::*;

/// Text of `q` in `doenetml`, before and after `b` is set.
fn before_after(doenetml: &str) -> [String; 2] {
    let mut out = Vec::new();
    for mut doc in [load(doenetml).unwrap(), load_unpruned(doenetml).unwrap()] {
        let before = text(&doc, "q");
        set(&mut doc, "b", "value", 1.0);
        out.push([before, text(&doc, "q")]);
    }
    assert_eq!(out[0], out[1], "pruned and unpruned: {doenetml}");
    out.remove(0)
}

#[test]
fn a_containers_own_flag_reaches_what_is_in_an_extend_or_a_copy_of_it() {
    for how in ["extend", "copy"] {
        for tag in ["group", "section"] {
            let got = before_after(&format!(
                r#"<booleanInput name="b"/><{tag} name="G" hide="$b" disabled="$b"><p><mathInput name="A"/><math name="m">x</math></p></{tag}>
<{tag} {how}="$G" name="H"/><p name="q">$H.hide $H.hidden $H.A.hidden $H.m.hidden $H.disabled $H.A.disabled $H.m.disabled</p>"#
            ));
            assert_eq!(got[0], ["false"; 7].join(" "), "{tag} {how}");
            assert_eq!(got[1], ["true"; 7].join(" "), "{tag} {how}");
        }
    }
}

/// A holder with no name between the copy and the component is on the way.
#[test]
fn an_unnamed_holder_inside_the_container_gives_its_flag() {
    for how in ["extend", "copy"] {
        let got = before_after(&format!(
            r#"<booleanInput name="b"/><group name="G"><section hide="$b" disabled="$b"><p><mathInput name="A"/><math name="m">x</math></p></section></group>
<group {how}="$G" name="H"/><p name="q">$H.A.hidden $H.m.hidden $H.A.disabled $H.m.disabled</p>"#
        ));
        assert_eq!(
            got,
            ["false false false false", "true true true true"],
            "{how}"
        );
    }
}

/// What the component writes comes first; what the source has from around
/// it stays there.
#[test]
fn a_components_own_disabled_and_the_sources_surroundings() {
    let got = before_after(
        r#"<booleanInput name="b"/><section disabled="$b" hide="$b"><group name="G"><p><mathInput name="A"/></p></group></section>
<group name="K" disabled="$b"><p><mathInput name="on" disabled/><mathInput name="off" disabled="false"/></p></group>
<group extend="$G" name="H"/><group extend="$K" name="L"/><p name="q">$H.disabled $H.A.disabled $H.A.hidden $L.on.disabled $L.off.disabled</p>"#,
    );
    assert_eq!(
        got,
        [
            "false false false true false",
            "false false false true false"
        ]
    );
}

/// A copy whose source is fixed stays so in a copy of the group around it,
/// whatever holds it there, named or not (INHERITANCE-1.7).
#[test]
fn a_copy_of_a_fixed_source_is_fixed_in_a_copied_group() {
    for name in ["", " name=\"n\""] {
        let doc = load(&format!(
            r#"<list name="l" type="math" fixed>1 2</list><group name="g"><p fixed="false"{name}><list copy="$l" name="c"/></p></group>
<group extend="$g" name="h"/><group copy="$g" name="k"/><p name="q">$g.c.fixed $h.c.fixed $k.c.fixed</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "q"), "true true true", "{name}");
    }
}

/// The `hide` an extend writes is its own, where a reference names it too.
#[test]
fn the_hide_an_extend_writes_beats_its_sources() {
    for tag in ["math", "text", "number"] {
        let got = before_after(&format!(
            r#"<booleanInput name="b"/><p><{tag} name="A" hide="$b">1</{tag}></p>
<p><{tag} extend="$A" name="Z" hide="false"/><{tag} extend="$A" name="Y" hide/></p><p name="q">$Z.hide $Z.hidden $Y.hide $Y.hidden</p>"#
        ));
        assert_eq!(got, ["false false true true"; 2], "{tag}");
    }
}

/// A select has the `disabled` it gives what it picks.
#[test]
fn a_selects_disabled_is_its_own() {
    let got = before_after(
        r#"<booleanInput name="b"/><select name="s" disabled="$b"><option><mathInput name="i"/></option></select><p name="q">$s.disabled $s.i.disabled</p>"#,
    );
    assert_eq!(got, ["false false", "true true"]);
}

/// Through an extend of an extend, and of a copy.
#[test]
fn a_flag_goes_through_an_extend_of_an_extend() {
    let got = before_after(
        r#"<booleanInput name="b"/><group name="G" disabled="$b"><p><mathInput name="A"/><mathInput name="on" disabled/></p></group>
<group extend="$G" name="H"/><group extend="$H" name="K"/><group extend="$H" disabled="false" name="L"/>
<p name="q">$K.A.disabled $K.on.disabled $L.A.disabled $L.on.disabled</p>"#,
    );
    assert_eq!(got, ["false true false true", "true true false true"]);
}

/// An input in the extend takes nothing while the source is disabled.
#[test]
fn an_input_in_an_extend_of_a_disabled_container_takes_nothing() {
    let mut doc = load(
        r#"<booleanInput name="b"/><group name="G" disabled="$b"><p><mathInput name="A"/></p></group><group extend="$G" name="H"/><p name="q">$H.A</p>"#,
    )
    .unwrap();
    set(&mut doc, "b", "value", 1.0);
    type_into(&mut doc, "H.A", "y");
    assert_eq!(text(&doc, "q"), "\u{ff3f}");
    set(&mut doc, "b", "value", 0.0);
    type_into(&mut doc, "H.A", "y");
    assert_eq!(text(&doc, "q"), "y");
}

/// INHERITANCE-1.6, 1.7 (#4996): an extend inside a copied container is
/// written again as an extend, so it is fixed while its source is,
/// whatever `fixed` the copy writes; what is fixed only by the container
/// follows the copy.
#[test]
fn an_extend_in_a_copied_container_is_fixed_by_its_source() {
    let doc = load(
        r#"<setup><math name="mf" fixed>y</math><math name="m">y</math></setup>
<section name="s" fixed><math extend="$mf" name="i"/><math extend="$m" name="j"/><math name="k">x</math></section>
<section copy="$s" fixed="false" name="s3"/>
<section copy="$s" name="s5"/>
<graph><point name="P" fixed>(1,2)</point></graph>
<section name="g"><point extend="$P" name="Q"/></section>
<section copy="$g" fixed="false" name="g2"/>
<p name="p">$s3.i.fixed $s3.j.fixed $s3.k.fixed|$s5.i.fixed $s5.j.fixed $s5.k.fixed|$g2.Q.fixed</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "true false false|true true true|true");
}

/// INHERITANCE-1.7, COPIES-1.5 (#4994, #4995): a copy of a prop takes no
/// flag from its holder, only where it sits; a copy of an entry of a list
/// of values takes the flag written on the list, else where the copy sits,
/// not where the list sits; a copy as another type still takes its
/// source's; an entry that is a component written in the list is its own
/// source.
#[test]
fn a_copy_of_a_prop_or_an_entry_takes_its_flag_from_where_it_sits() {
    let doc = load(
        r#"<setup><math name="mf" fixed>y</math><math name="mu" fixed="false">y</math><number name="nf" fixed>2</number><point name="Pf" fixed>(1,2)</point><list type="math" name="ml">a b</list><list type="point" name="pl">(1,2) (3,4)</list><list type="boolean" name="bl"><boolean fixed>true</boolean><boolean>false</boolean></list></setup>
<math copy="$mf.value" name="nf0"/><math copy="$Pf.x" name="nf1"/><text copy="$mf.value" name="nf2"/>
<text copy="$mf" name="x1"/><math copy="$nf" name="x2"/><p fixed><text copy="$mu" name="x3"/></p>
<p fixed><math copy="$ml[1]" name="po4"/><point copy="$pl[1]" name="po5"/><text copy="$ml[1]" name="po8"/></p>
<p fixed><list type="math" name="ml2">a b</list> <sequence name="s" length="2"/></p>
<p><math copy="$ml2[1]" name="c"/> <number copy="$s[1]" name="d"/> <boolean copy="$bl[1]" name="e"/></p>
<p name="a">$nf0.fixed $nf1.fixed $nf2.fixed</p>
<p name="b">$po4.fixed $po5.fixed $po8.fixed</p>
<p name="q">$c.fixed $d.fixed $e.fixed</p>
<p name="x">$x1.fixed $x2.fixed $x3.fixed</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "a"), "false false false");
    assert_eq!(text(&doc, "b"), "true true true");
    assert_eq!(text(&doc, "q"), "false false true");
    assert_eq!(text(&doc, "x"), "true true false");
}

/// COPIES-1.4 (#5000): a copy of an extend that writes no fixed takes the
/// fixed its source writes, as written: a reader's change to the source
/// later doesn't reach it, though it reaches the extend.
#[test]
fn a_copy_of_an_extend_takes_the_fixed_its_source_writes() {
    let mut doc = load(
        r#"<booleanInput name="bf" bindValueTo="$m5.fixed"/>
<setup><math name="m5" fixed>x</math><math extend="$m5" name="r5"/><math name="m6">x</math><math extend="$m6" name="r6"/></setup>
<p fixed><math copy="$r6" name="c6"/></p>
<p><math copy="$r5" name="c5"/></p>
<p name="q">$m5.fixed $r5.fixed $c5.fixed $c6.fixed</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "q"), "true true true true");
    set(&mut doc, "bf", "value", 0.0);
    assert_eq!(text(&doc, "q"), "false false true true");
}

/// A copy or an extend of an entry of a list that stands for a list of
/// components written in it (an extend of it, a list of a reference to
/// it, or of references to its entries) takes the flag written on that
/// component, as one of the list itself does (INHERITANCE-1.6, #3844).
#[test]
fn an_entry_through_another_list_takes_the_flag_written_on_its_source() {
    let mut doc = load(
        r#"<booleanInput name="b" />
    <list name="ml"><math fixed="$b">a</math><math>b</math></list>
    <list name="u">$ml</list><list name="u2">$ml[1] $ml[2]</list><list extend="$ml" name="j"/><list copy="$ml" name="k"/>
    <math copy="$u[1]" name="a"/><math extend="$k[1]" name="g"/><math copy="$u2[1]" name="c"/><math extend="$j[1]" name="e"/><math copy="$u[2]" name="f"/>
    <graph>
    <list type="point" name="pl"><point>(1,2)</point><point fixLocation>(3,4)</point></list>
    <list type="point" name="o">$pl</list><list type="point" name="o2">$pl[1] $pl[2]</list>
    <point copy="$o[2]" name="oC2" /><point copy="$o2[2]" name="o2C2" />
    </graph>
    <p name="p">$a.fixed $c.fixed $e.fixed $f.fixed $oC2.fixLocation $o2C2.fixLocation $g.fixed</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "false false false false true true false");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "true true true false true true true");
}

/// A change to the `disabled` of an input whose section writes `false`, or
/// one made through its extend, is the input's own, which its extends take
/// and a reload keeps; a copy has its own (INHERITANCE-1.5, #5548).
#[test]
fn a_changed_disabled_is_the_sources_own_under_a_section_writing_false() {
    let src = r#"<section disabled="false"><textInput name="t"/></section><textInput name="e" extend="$t"/>
<textInput name="f" extend="$e"/><textInput name="c" copy="$t"/>
<booleanInput name="b" bindValueTo="$t.disabled"/><booleanInput name="d" bindValueTo="$f.disabled"/>
<p name="q">$t.disabled $e.disabled $f.disabled $c.disabled</p>"#;
    for by in ["b", "d"] {
        for mut doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
            assert_eq!(text(&doc, "q"), "false false false false");
            set(&mut doc, by, "value", 1.0);
            assert_eq!(text(&doc, "q"), "true true true false", "{by}");
            let mut fresh = load(src).unwrap();
            fresh.restore_state(&doc.save_state()).unwrap();
            assert_eq!(text(&fresh, "q"), "true true true false", "{by}");
            set(&mut doc, "b", "value", 0.0);
            assert_eq!(text(&doc, "q"), "false false false false", "{by}");
        }
    }
}
