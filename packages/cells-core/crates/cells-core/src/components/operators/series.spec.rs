//! `<series>` (`chart-box.test.ts`): a group of data and its five-number
//! summary.

use crate::spec;

spec! {
    series;

    case "its values and their summary" {
        doenet r#"<series name="s">1 2 3 4 100</series>
                  <series name="e"/>
                  <number name="v2">$s.values[2]</number>"#;
        expect {
            "s.numValues" = 5,
            "v2.value" = 2,
            "s.minimum" = 1,
            "s.median" = 3,
            "s.maximum" = 100,
            "s.styleNumber" = 1,
            "e.numValues" = 0
        }
    }

    case "values that follow a value, a style number" {
        doenet r#"<numberInput name="n" value="5"/>
                  <series name="s" styleNumber="3">1 $n 9</series>"#;
        expect { "s.median" = 5, "s.styleNumber" = 3 }
        request { "n.value" = 20 }
        expect { "s.median" = 9, "s.maximum" = 20 }
    }
}
