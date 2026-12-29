//! A copy of a `<considerAsResponses>` considers its source's references
//! and components first, then its own (COPIES-1.10, #4965).

mod common;

use cells_core::testing::test_utils::load;
use common::*;

#[test]
fn a_copy_considers_the_sources_then_its_own() {
    let doc = load(
        r#"<mathInput name="x" prefill="7"/> <mathInput name="y" prefill="8"/>
<answer name="a"><mathInput name="mi"/><award><when>$mi=1</when></award><considerAsResponses name="car"><math>$x</math></considerAsResponses></answer>
<answer name="b"><mathInput name="mi2"/><award><when>$mi2=1</when></award><considerAsResponses copy="$car"><math>$y</math></considerAsResponses></answer>
<answer name="c"><mathInput name="mi3"/><award><when>$mi3=1</when></award><considerAsResponses name="car2">$x</considerAsResponses></answer>
<answer name="d"><mathInput name="mi4"/><award><when>$mi4=1</when></award><considerAsResponses name="cc" copy="$car2">$y</considerAsResponses></answer>
<answer name="f"><mathInput name="mi5"/><award><when>$mi5=1</when></award><considerAsResponses copy="$car">$y</considerAsResponses></answer>
<answer name="g"><mathInput name="mi6"/><award><when>$mi6=1</when></award><considerAsResponses copy="$car2"/></answer>
<p name="nn">$cc.numResponses $car2.numResponses</p>
<p name="p">$b.numResponses: $b.currentResponses</p><p name="q">$d.numResponses: $d.currentResponses</p>
<p name="r">$f.numResponses: $f.currentResponses</p><p name="s">$g.numResponses: $g.currentResponses</p>
<p name="o">$a.numResponses: $a.currentResponses</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "nn"), "2 1");
    for p in ["p", "q", "r"] {
        assert_eq!(text(&doc, p), "3: ＿, 7, 8", "{p}");
    }
    assert_eq!(text(&doc, "s"), "2: ＿, 7");
    // The source's answer is as it was.
    assert_eq!(text(&doc, "o"), "2: ＿, 7");
}
