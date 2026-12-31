//! `<sampleRandomNumbers>`: `numSamples` numbers drawn at load from the
//! document seed (`selectsamplerandomnumbers.test.ts`).

use crate::fmath;
use crate::spec;

spec! {
    sample_random_numbers;

    case "samples of a discrete uniform" {
        doenet r#"<sampleRandomNumbers name="s" type="discreteUniform" from="10" step="10" to="30" numSamples="5"/>"#;
        expect { "s.numItems" = 5, "s.numbers" = [30, 30, 20, 30, 30] }
    }

    case "one sample by default" {
        doenet r#"<sampleRandomNumbers name="s" from="-1" to="1"/>
                  <isBetween name="in" limits="-1 1">$s</isBetween>"#;
        expect { "s.numItems" = 1, "in.value" = 1 }
    }

    case "a sample count that is no whole number is rounded, a half up (#3937)" {
        doenet r#"<sampleRandomNumbers name="s" numSamples="2.5"/>"#;
        expect { "s.numItems" = 3 }
    }

    case "the distribution's moments" {
        doenet r#"<sampleRandomNumbers name="s" type="discreteUniform" from="2" to="8" step="2" numSamples="3"/>"#;
        expect { "s.mean" = 5, "s.variance" = 5, "s.numItems" = 3 }
    }

    case "a hypergeometric drawing the whole population (ADR 0079)" {
        doenet r#"<sampleRandomNumbers name="s" type="hypergeometric" numTotal="10" numSuccesses="4" numDraws="10" numSamples="3"/>"#;
        expect { "s.numbers" = [4, 4, 4], "s.mean" = 4, "s.variance" = 0, "s.numTotal" = 10, "s.numSuccesses" = 4, "s.numDraws" = 10 }
    }

    case "a binomial is a fair trial by default (ADR 0079)" {
        doenet r#"<sampleRandomNumbers name="s" type="binomial" numSamples="2"/>
                  <sampleRandomNumbers name="t" type="binomial" numTrials="6" probability="1" numSamples="2"/>"#;
        expect { "s.mean" = 0.5, "s.variance" = 0.25, "t.numbers" = [6, 6] }
    }

    case "a poisson's mean is 1 by default (ADR 0079)" {
        doenet r#"<sampleRandomNumbers name="s" type="poisson" numSamples="2"/>
                  <sampleRandomNumbers name="t" type="poisson" mean="0" numSamples="2"/>"#;
        expect { "s.mean" = 1, "s.variance" = 1, "t.numbers" = [0, 0] }
    }

    case "a log-normal with no spread is one value (ADR 0079)" {
        doenet r#"<sampleRandomNumbers name="s" type="logNormal" logMean="2" logStandardDeviation="0" numSamples="2"/>
                  <sampleRandomNumbers name="t" type="logNormal" logMean="2" logVariance="4"/>"#;
        expect {
            "s.numbers" = [fmath::exp(2f64), fmath::exp(2f64)], "s.mean" = fmath::exp(2f64), "s.variance" = 0,
            "t.logStandardDeviation" = 2, "t.logVariance" = 4, "t.mean" = fmath::exp(4f64)
        }
    }

    case "a normal mixture's moments, a single spread for every component (ADR 0079)" {
        doenet r#"<sampleRandomNumbers name="s" type="normalMixture" means="-4 6" standardDeviations="1 2" weights="1 3" numSamples="2"/>
                  <sampleRandomNumbers name="t" type="normalMixture" means="5 5" standardDeviations="0" numSamples="2"/>"#;
        expect { "s.mean" = 3.5, "s.variance" = 22, "t.numbers" = [5, 5], "t.variance" = 0 }
    }

    case "parameters that describe no distribution are the current core's warning (ADR 0079)" {
        doenet r#"<sampleRandomNumbers name="s" type="hypergeometric" numTotal="10" numSuccesses="11" numDraws="4"/>"#;
        diagnostics["doenet-w0127"]
    }

    case "a normal mixture's lists of other lengths are its warning (ADR 0079)" {
        doenet r#"<sampleRandomNumbers name="s" type="normalMixture" means="0 5" weights="1 2 3"/>"#;
        diagnostics["doenet-w0166"]
    }

    // A normal mixture's parameters as lists, a deviation from a variance
    // and the reverse (#3915).
    case "a normal mixture's parameters read back" {
        doenet r#"<sampleRandomNumbers name="a" type="normalMixture" means="0 10" standardDeviations="0" numSamples="3"/>
                  <sampleRandomNumbers name="b" type="normalMixture" means="1 2 3" variances="4 9 16" weights="1 2 1"/>
                  <sampleRandomNumbers name="c"/>
                  <text name="t">$a.means|$a.standardDeviations|$a.variances|[$a.weights]|$b.standardDeviations|$b.variances|$b.weights|[$c.means]|$c.standardDeviations|$c.variances</text>"#;
        expect { "t.value" = "0, 10|0|0|[1]|2, 3, 4|4, 9, 16|1, 2, 1|[]|1|1" }
        diagnostics []
    }
}
