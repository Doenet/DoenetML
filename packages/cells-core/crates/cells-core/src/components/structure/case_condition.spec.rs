//! `_caseCondition`: whether a named case's condition holds.

use crate::spec;

spec! {
    case_condition;

    case "a case tells whether its condition holds, shown or not" {
        doenet r#"<mathInput name="n" prefill="1"/>
                  <conditionalContent><case name="c1" condition="$n > 0">a</case><case name="c2" condition="$n > 1">b</case></conditionalContent>
                  <text name="t">$c1.conditionSatisfied $c2.conditionSatisfied</text>"#;
        expect { "t.value" = "true false" }
        request { "n.value" = 2.0 }
        expect { "t.value" = "true true" }
    }

    case "a case's condition is told in each iteration, and in a copy of what holds it" {
        doenet r#"<repeatForSequence name="r" from="1" to="2" valueName="v"><conditionalContent><case name="c" condition="$v > 1">a</case></conditionalContent></repeatForSequence>
                  <mathInput name="n" prefill="1"/>
                  <section name="s"><conditionalContent><case name="d" condition="$n > 0">a</case></conditionalContent></section>
                  <section name="s2" copy="$s"/>
                  <text name="t">$r[1].c.conditionSatisfied $r[2].c.conditionSatisfied $s.d.conditionSatisfied $s2.d.conditionSatisfied</text>"#;
        expect { "t.value" = "false true true true" }
        request { "n.value" = 0.0 }
        expect { "t.value" = "false true false false" }
    }

    case "a case's name alone is still an unknown reference" {
        doenet r#"<mathInput name="n" prefill="1"/>
                  <conditionalContent><case name="c" condition="$n > 0">a</case></conditionalContent>
                  <p>$c.conditionSatisfied $c</p>"#;
        diagnostics["doenet-e0104"]
    }

    case "an else has no condition to tell" {
        doenet r#"<conditionalContent><case condition="false">a</case><else name="e">b</else></conditionalContent>
                  <p>$e.conditionSatisfied</p>"#;
        diagnostics["doenet-e0104"]
    }

    case "a name two branches share is neither's" {
        doenet r#"<conditionalContent><case name="c" condition="true">a</case><else name="c">b</else></conditionalContent>
                  <p>$c.conditionSatisfied</p>"#;
        diagnostics["doenet-e0104"]
    }
}
