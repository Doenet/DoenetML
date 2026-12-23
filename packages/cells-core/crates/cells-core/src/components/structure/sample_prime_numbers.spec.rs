//! `<samplePrimeNumbers>`: `numSamples` primes drawn independently at load
//! from the document seed (`sampleprimenumbers.test.ts`).

use crate::spec;

spec! {
    sample_prime_numbers;

    case "samples may repeat a prime" {
        doenet r#"<samplePrimeNumbers name="s" from="2" to="5" numSamples="6"/>"#;
        expect { "s.numItems" = 6, "s.numbers" = [5, 5, 3, 5, 5, 3] }
    }

    case "one sample from 2 to 100 by default" {
        doenet r#"<samplePrimeNumbers name="s"/>"#;
        expect { "s.numItems" = 1, "s.number1" = 83 }
    }

    // A sampler's parameters may change (CHOICES-1.1, #3011): a range of
    // no primes draws nothing, not an error at load.
    case "an empty range draws nothing: a blank (#3938)" {
        doenet r#"<samplePrimeNumbers name="s" from="24" to="28"/>"#;
        expect { "s.numbers" = crate::program::MISSING }
    }

    // `resample` draws again (#3011), and a reload keeps the draws.
    case "resample draws again" {
        doenet r#"<samplePrimeNumbers name="s" from="2" to="100000" numSamples="2"/>"#;
        act("s", "resample")
        expect { "s.resampleCount" = 1 }
    }
}
