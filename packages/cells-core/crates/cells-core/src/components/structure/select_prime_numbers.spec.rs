//! `<selectPrimeNumbers>`: primes drawn at load from the document seed
//! (`selectprimenumbers.test.ts`), and the ranges the check refuses (ADR
//! 0037).

use crate::spec;

spec! {
    select_prime_numbers;

    case "one prime from 2 to 6" {
        doenet r#"<selectPrimeNumbers name="s" from="2" to="6"/>"#;
        expect { "s.numItems" = 1, "s.number1" = 5 }
    }

    case "every prime up to 5, sorted" {
        doenet r#"<selectPrimeNumbers name="s" to="5" numToSelect="3" sort/>"#;
        expect { "s.numbers" = [2, 3, 5] }
    }

    case "the first ten primes, without replacement, decreasing" {
        doenet r#"<selectPrimeNumbers name="s" to="29" numToSelect="10" sort="decreasing"/>"#;
        expect { "s.numbers" = [29, 23, 19, 17, 13, 11, 7, 5, 3, 2] }
    }

    case "excluded primes are never drawn" {
        doenet r#"<selectPrimeNumbers name="s" from="1020" to="1050" exclude="1031 1049" numToSelect="3" sort/>"#;
        expect { "s.numbers" = [1021, 1033, 1039] }
    }

    case "with replacement, in the order drawn" {
        doenet r#"<selectPrimeNumbers name="s" from="2" to="3" numToSelect="5" withReplacement/>"#;
        expect { "s.numbers" = [3, 3, 2, 3, 3] }
    }

    case "more primes than the range holds is refused" {
        doenet r#"<selectPrimeNumbers name="s" from="8" to="12" numToSelect="2"/>"#;
        diagnostics["cells-choice-domain"]
    }

    case "a range from a constant" {
        doenet r#"<number name="n">7</number>
                  <selectPrimeNumbers name="s" from="$n" to="$n" />"#;
        // Its variants may repeat (CHOICES-2.10).
        diagnostics["doenet-i0027"]
        expect { "s.numbers" = 7 }
    }

    case "excluded combinations are avoided (ADR 0079)" {
        doenet r#"<selectPrimeNumbers name="s" numToSelect="2" to="3" excludeCombinations="(2, 3)"/>"#;
        // Its variants may repeat (CHOICES-2.10).
        diagnostics["doenet-i0032"]
        expect { "s.numbers" = [3, 2] }
    }

    case "combinations excluding over 70% of the draws are refused (ADR 0079)" {
        doenet r#"<selectPrimeNumbers name="s" numToSelect="2" to="3" excludeCombinations="(2 _) (3 _)"/>"#;
        diagnostics["cells-choice-domain"]
    }

    case "a numToSelect from a chain of numbers and maths written after it" {
        doenet r#"<selectPrimeNumbers numToSelect="$n" withReplacement name="s" from="1020" to="1050"/><setup><number extend="$n3" name="n2"/><math extend="$num1" name="n"/><math name="num1">$n2+$num2+2</math><math name="num2">$n3+$num3</math><number extend="$num3" name="n3"/><number name="num3">1</number></setup>"#;
        // Its variants may repeat (CHOICES-2.10).
        diagnostics["doenet-i0023"]
        expect { "s.numItems" = 5, "s.number6" = crate::program::MISSING }
    }
}
