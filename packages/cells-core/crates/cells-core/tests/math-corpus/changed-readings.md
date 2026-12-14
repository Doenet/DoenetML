# Math text whose reading changed with ADR 0115

Every corpus text (`core-tests.txt`, `js-tests.txt`) that the compile's own
parser read differently from the engine, before and after the compile
parsed with the engine, beside what the JavaScript core's parser makes of it
(`textToMathFactory` in `doenetml-worker-javascript/src/utils/math.ts`, on
math-expressions 3.0.0-alpha.1, run 2026-12-11; a refusal is its error).
`$k` is the text's `k`th reference; "numeric" lowers to operators,
"symbolic" is a math cell. Generated once for review; the readings
themselves are snapshotted in `*.readings`.

| text | before (compile's parser) | after (engine, lowered) | JS core's parser |
|---|---|---|---|
| `( ( ( ( ( ( ( ( ( ( ( ( ( ( ( ( ( ( ( ( ( ( ( ( ( ( ( ( (…` | symbolic | refused: Expression too deeply nested (at 25): deeper than math is re | `ERROR: Expression too deeply nested (at 25)` |
| `( 4 , 6 ) ^ c or( 5 , 7 ) ^ c` | symbolic | symbolic | `((4, 6)^c) or ((5, 7)^c)` |
| `- - - - - - - - - - - - - - - - - - - - - - - - - - - - -…` | numeric | refused: Expression too deeply nested (at 63): deeper than math is re | `ERROR: Expression too deeply nested (at 125)` |
| `- - - - - - - - - - - - - - - - - - - - - - - - - - - - -…` | symbolic | refused: Expression too deeply nested (at 63): deeper than math is re | `ERROR: Expression too deeply nested (at 125)` |
| `1 +` | refused | symbolic | `1+` |
| `1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1…` | refused | refused: it chains more than 512 terms (of one sum or product) or nes | `1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 +…` |
| `2 +` | refused | symbolic | `2+` |
| `3 +` | refused | symbolic | `3+` |
| `$0 x ^ ( )` | refused | refused: a missing operand | `$0 x^＿` |
| `clamp( 3 $6 , - 2 * 3 , 6 )` | numeric | numeric | `c l a m p (3 $6, -2 * 3, 6)` |
| `clamp( $0 , - 1 , 1 )` | numeric | numeric | `c l a m p ($0, -1, 1)` |
| `clamp( $0 , 0 )` | refused | refused: clamp does not take 2 arguments | `c l a m p ($0, 0)` |
| `clamp( $0 , 0 , 1 )` | numeric | numeric | `c l a m p ($0, 0, 1)` |
| `clamp( $1 , $2 , 1 )` | refused | refused: clamp's bounds must be numbers | `c l a m p ($1, $2, 1)` |
| `clamp( $10 , - 9 , 9 )` | numeric | numeric | `c l a m p ($10, -9, 9)` |
| `clamp( $2 , - 9 , 9 )` | numeric | numeric | `c l a m p ($2, -9, 9)` |
| `clamp( $2 , 1 , 1000000 )` | numeric | numeric | `c l a m p ($2, 1, 1000000)` |
| `clamp( $3 , - 1 , 1 )` | numeric | numeric | `c l a m p ($3, -1, 1)` |
| `clamp( $3 , 2 , 1 )` | refused | refused: clamp's lower bound is above its upper | `c l a m p ($3, 2, 1)` |
| `clamp( $4 , 0 , 100 )` | numeric | numeric | `c l a m p ($4, 0, 100)` |
| `clamp( $5 , - 9 , 9 )` | numeric | numeric | `c l a m p ($5, -9, 9)` |
| `clamp( $5 , 0 , 50 )` | numeric | numeric | `c l a m p ($5, 0, 50)` |
| `clamp( $7 , - 9 , 9 )` | numeric | numeric | `c l a m p ($7, -9, 9)` |
| `clamp( $8 , - 9 , 10 )` | numeric | numeric | `c l a m p ($8, -9, 10)` |
| `clamp( $8 , - 9 , 9 )` | numeric | numeric | `c l a m p ($8, -9, 9)` |
| `clamp( $8 , - 9 , 9 )$5 + 1` | numeric | numeric | `c l a m p ($8, -9, 9) $5 + 1` |
| `clamp( min( $0 , $1 ) , - 9 , 9 )` | numeric | numeric | `c l a m p (min($0, $1), -9, 9)` |
| `min( $0 )` | refused | refused: min does not take 1 arguments | `min($0)` |
| `round( $1 , 1 )` | refused | refused: round does not take 2 arguments | `round($1, 1)` |
| `sin ^ ( - 1 ) ( 1 )` | symbolic | symbolic | `sin^(-1)(1)` |
| `sin ^ ( - 1 ) ( x )` | symbolic | symbolic | `sin^(-1)(x)` |
| `sin( sin( sin( sin( sin( sin( sin( sin( sin( sin( sin( si…` | symbolic | refused: Expression too deeply nested (at 63): deeper than math is re | `ERROR: Expression too deeply nested (at 63)` |
| `x ^ ( ) + / 2` | refused | refused: a missing operand | `x^＿ + ＿/2` |
| `x ^ x ^ x ^ x ^ x ^ x ^ x ^ x ^ x ^ x ^ x ^ x ^ x ^ x ^ x…` | symbolic | refused: Expression too deeply nested (at 38): deeper than math is re | `ERROR: Expression too deeply nested (at 243)` |
| `x elementof R` | symbolic | symbolic | `x ∈ R` |
| `x elementof( 4 , 5 ) union( 5 , 6 ]` | symbolic | symbolic | `x ∈ (4, 5) ∪ (5, 6]` |
| `x_3 / x_2 + x_1 x_4` | symbolic | symbolic | `x_3/x_2 + x_1 x_4` |
| `{ 1 , 3 } or( 4 , 5 )` | symbolic | symbolic | `({1, 3}) or (4, 5)` |
| `＿` | refused | refused: unexpected '＿' | `＿` |
| `＿4` | refused | refused: unexpected '＿' | `＿ * 4` |
| `( $0 and true) + 1` | symbolic | symbolic | `($0 and (t r u e)) + 1` |
| `( $0 $1 = 1) + 1` | refused | symbolic | `($0 $1 = 1) + 1` |
| `( $0 elementof {1,2}) + 1` | symbolic | symbolic | `($0 ∈ {1, 2}) + 1` |
| `( $0 ∉ {1,2}) + 1` | symbolic | symbolic | `($0 ∉ {1, 2}) + 1` |
| `() $0 ^2+()` | refused | refused: a missing operand | `＿ $0^2 + ＿` |
| `() $0 ^2+() $1 +()` | refused | refused: a missing operand | `＿ $0^2 + ＿ $1 + ＿` |
| `()x+()` | refused | refused: a missing operand | `＿ x + ＿` |
| `()x^2+()` | refused | refused: a missing operand | `＿ x^2 + ＿` |
| `()x^2+()x+()` | refused | refused: a missing operand | `＿ x^2 + ＿ x + ＿` |
| `(,-1)` | refused | refused: a missing operand | `(＿, -1)` |
| `(,]` | refused | refused: a missing operand | `(＿, ＿]` |
| `(1, 2, 3, 4]` | symbolic | refused: Expecting ) (at 17) | `ERROR: Expecting ) (at 12)` |
| `(a_2 b_2.1,b^2/c^2.1)` | symbolic | symbolic | `(a_2 b_2.1, b^2/c^2.1)` |
| `(f^3(a)-g^2(b))(x)` | symbolic | symbolic | `(f^3(a) - g^2(b)) x` |
| `(f_3(a)-g_2(b))(x)` | symbolic | symbolic | `(f_3(a) - g_2(b)) x` |
| `(g^2(b)-f^3(a))(-x)` | symbolic | symbolic | `(g^2(b) - f^3(a)) (-x)` |
| `(g^3(b)-f^2(a))(-x)` | symbolic | symbolic | `(g^3(b) - f^2(a)) (-x)` |
| `(g_2(b)-f_3(a))(-x)` | symbolic | symbolic | `(g_2(b) - f_3(a)) (-x)` |
| `(g_3(b)-f_2(a))(-x)` | symbolic | symbolic | `(g_3(b) - f_2(a)) (-x)` |
| `+++` | refused | symbolic | `+++` |
| `-` | refused | symbolic | `-` |
| `/` | refused | refused: a missing operand | `＿/＿` |
| `/a` | refused | refused: a missing operand | `＿/a` |
| `2+` | refused | symbolic | `2+` |
| `2+()` | refused | refused: a missing operand | `2 + ＿` |
| `2+()+5` | refused | refused: a missing operand | `2 + ＿ + 5` |
| `2+2+` | refused | refused: a missing operand | `2 + 2 + ＿` |
| `2x_x2` | symbolic | symbolic | `2 x_x2` |
| `60 deg` | symbolic | symbolic | `60 deg` |
| `8/` | refused | refused: a missing operand | `8/＿` |
| `[1, 2, 7)` | symbolic | refused: Expecting ] (at 13) | `ERROR: Expecting ] (at 9)` |
| `[{}, 2)` | refused | refused: a missing operand | `[{＿}, 2)` |
| `a iff b` | symbolic | symbolic | `a ⟺ b` |
| `a impliedby b` | symbolic | symbolic | `a ⟸ b` |
| `a implies b` | symbolic | symbolic | `a ⟹ b` |
| `a leftarrow b` | symbolic | symbolic | `a ← b` |
| `a leftrightarrow b` | symbolic | symbolic | `a ↔ b` |
| `a rightarrow b` | symbolic | symbolic | `a → b` |
| `a^2 - b_2` | symbolic | symbolic | `a^2 - b_2` |
| `angle ABC` | symbolic | symbolic | `∠(A, B, C)` |
| `angle(A,B,C)` | symbolic | symbolic | `∠(A, B, C)` |
| `ceil -6999.999999999999` | symbolic | numeric | `ceil(-6999.999999999999)` |
| `$0 **3/27 + $1 **2/4` | refused | numeric | `$0^3/27 + $1^2/4` |
| `$0 + 1 = 2` | refused | symbolic | `$0 + 1 = 2` |
| `$0 /(3*( $1 /2 + sqrt( $2 ))**(1/3)) - ( $3 /2 + sqrt( $4…` | refused | numeric | `$0/(3 ($1/2 + sqrt($2))^(1/3)) - ($3/2 + sqrt($…` |
| `$0 = 0` | refused | symbolic | `$0 = 0` |
| `$0 = 1` | refused | symbolic | `$0 = 1` |
| `$0 = 5` | refused | symbolic | `$0 = 5` |
| `$0 = true` | refused | symbolic | `$0 = t r u e` |
| `$0 and not $1` | symbolic | symbolic | `$0 and ¬$1` |
| `$0 $1 = 1` | refused | symbolic | `$0 $1 = 1` |
| `$0 elementof {1,2}` | symbolic | symbolic | `$0 ∈ {1, 2}` |
| `$0 notelementof {1,2}` | symbolic | symbolic | `$0 ∉ {1, 2}` |
| `$0 ()` | refused | refused: a missing operand | `$0 ＿` |
| `$0 +` | refused | symbolic | `$0+` |
| `exists x elementof A union B` | symbolic | symbolic | `∃ x ∈ A ∪ B` |
| `exists x elementof B union A` | symbolic | symbolic | `∃ x ∈ B ∪ A` |
| `floor 3.999999999999999` | symbolic | numeric | `floor(3.999999999999999)` |
| `forall x elementof A intersect B` | symbolic | symbolic | `∀ x ∈ A ∩ B` |
| `forall x elementof B intersect A` | symbolic | symbolic | `∀ x ∈ B ∩ A` |
| `int dx f(x)` | symbolic | symbolic | `∫ f(x) dx` |
| `int dxdy f(x,y)` | symbolic | symbolic | `∫ f(x, y) dx dy` |
| `int f(x) dx` | symbolic | symbolic | `∫ f(x) dx` |
| `int f(x,y) dxdy` | symbolic | symbolic | `∫ f(x, y) dx dy` |
| `int_a dx f(x)` | symbolic | symbolic | `∫_a f(x) dx` |
| `int_a f(x) dx` | symbolic | symbolic | `∫_a f(x) dx` |
| `int_a^b dx f(x)` | symbolic | symbolic | `∫_a^b f(x) dx` |
| `int_a^b f(x) dx` | symbolic | symbolic | `∫_a^b f(x) dx` |
| `linesegment(A,B)` | symbolic | symbolic | `linesegment(A, B)` |
| `max( $0 $1 $2 )` | refused | refused: max does not take 1 arguments | `max($0 $1 $2)` |
| `max( $0 )` | refused | refused: max does not take 1 arguments | `max($0)` |
| `max(3 17 5-4)` | refused | refused: max does not take 1 arguments | `max(3 * 17 * 5 - 4)` |
| `min( $0 $1 $2 )` | refused | refused: min does not take 1 arguments | `min($0 $1 $2)` |
| `min( $0 )` | refused | refused: min does not take 1 arguments | `min($0)` |
| `min(3 17 5-4)` | refused | refused: min does not take 1 arguments | `min(3 * 17 * 5 - 4)` |
| `not $0 $1` | symbolic | symbolic | `¬($0 $1)` |
| `not a` | symbolic | symbolic | `¬a` |
| `sin(90 deg)` | symbolic | symbolic | `sin(90 deg)` |
| `sin(x_1+x_2^2)x_3` | symbolic | symbolic | `sin(x_1 + x_2^2) x_3` |
| `v parallel u` | symbolic | symbolic | `v ∥ u` |
| `v perp u` | symbolic | symbolic | `v ⟂ u` |
| `vec a` | symbolic | symbolic | `vec(a)` |
| `x + ＿` | refused | refused: unexpected '＿' | `x + ＿` |
| `x2_2x` | symbolic | symbolic | `x2_2 x` |
| `x^() + /2` | refused | refused: a missing operand | `x^＿ + ＿/2` |
| `xy_uv` | symbolic | symbolic | `x y_u v` |
| `{ }` | refused | refused: a missing operand | `{＿}` |
| `{35203423.02352343201, {}}` | refused | refused: a missing operand | `{35203423.02352343201, {＿}}` |
| `{x, {}}` | refused | refused: a missing operand | `{x, {＿}}` |
| `{}` | refused | refused: a missing operand | `{＿}` |
| `⟨ $0 ⟩` | symbolic | numeric | `$0` |
| `＿` | refused | refused: unexpected '＿' | `＿` |
