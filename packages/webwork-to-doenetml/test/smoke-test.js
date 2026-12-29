import assert from "node:assert/strict";

import { convert } from "../convert.js";

const sampleProblem = String.raw`DOCUMENT();
BEGIN_TEXT
Solve \{ ans_rule(10) \}
END_TEXT

$a = Compute("x^2");
ANS($a);
ENDDOCUMENT();`;

const output = convert(sampleProblem);

assert.match(output, /<math name="a" simplify="full">x\^2<\/math>/);
assert.match(output, /<mathInput name="mi1" \/>/);
assert.match(
    output,
    /<answer><award><when>\$mi1 = \$a<\/when><\/award><\/answer>/,
);

// a `List` is a `<list>` of maths, whatever its entries are
const listOutput = convert(String.raw`DOCUMENT();
$a = Real(3);
$l = List($a, 2, x^2);
BEGIN_TEXT
\{ $l \}
END_TEXT
ENDDOCUMENT();`);

assert.match(listOutput, /<list name="l" type="math">\$a 2 x\^2<\/list>/);
assert.doesNotMatch(listOutput, /List[ >]|\bnum(Points|Values|Components)\b/);

console.log("webwork-to-doenetml smoke test passed");
