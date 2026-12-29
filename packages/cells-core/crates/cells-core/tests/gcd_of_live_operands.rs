//! A `<gcd>` or an `<lcm>` of items the document gives as it runs (an
//! input's, an `<m>`'s) is their number (gcd.value), as a `<max>`'s is.

use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

#[test]
fn a_gcd_of_an_input_is_a_number() {
    let src = r#"<mathInput name="i" prefill="4"/><m name="m">4</m>
        <p name="p"><gcd>$i 6</gcd>|<lcm>$i 6</lcm>|<gcd>$m 6</gcd>|<gcd><m>4</m><m>6</m></gcd>|<gcd>$i 6.5</gcd></p>
        <p name="q"><gcd>$i 6 x</gcd>|<gcd><math>2+2</math> 6</gcd>|<gcd simplify><math>2+2</math> 6</gcd></p>"#;
    for mut doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(text(&doc, "p"), "2|12|2|2|NaN");
        assert_eq!(text(&doc, "q"), "gcd(4, 6, x)|gcd(2 + 2, 6)|gcd(4, 6)");
        let i = doc.resolve_path("i").unwrap();
        let h = doc.parse_math_for(i, "9").unwrap();
        doc.act(i, "updateImmediateValue", &[h]);
        doc.act(i, "updateValue", &[]);
        assert_eq!(text(&doc, "p"), "3|18|2|2|NaN");
    }
}
