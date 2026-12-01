---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A `{…}` written after a reference is now ordinary text (breaking). `$x{z}` is the reference `$x` followed by the text `{z}`, so `<p>$x{link="false"}</p>` shows `7{link="false"}` for `<number name="x">7</number>`. Before, the braces and what was in them disappeared without a word: they were a way to give a reference attributes in DoenetML 0.6, and since 0.7 they did nothing. Where text is read as a value, the braces are now part of it: `<math>$m{simplify}</math>` reads `{simplify}` as a set multiplying `$m`, and `<number>$x{displayDigits="3"}</number>` is `NaN`. To change a referenced value's attributes, write the element form, as in `<number extend="$x" displayDigits="3" />` or `<number copy="$x" />`. A `{…}` inside `$(…)`, as in `$(x{z})`, makes the whole thing text, as any other character a name can't hold does. The warning for an element in brackets that can't be an index (`doenet-w0162`) no longer has a case for a `{…}` before the brackets: in `$x{z}[<number>1</number>]` the brackets don't follow the reference, and the braces and brackets show on the page. The VS Code extension and the documentation's code blocks no longer color a `{…}` after a reference as part of it. DoenetML 0.6 documents still upgrade as before: the upgrade turns `$x{displayDigits="3"}` into `<number displayDigits="3" extend="$x" />`. The reference pages for `<curve>` and `<bestFitLine>` draw their highlighted points with the style numbers they meant to, using `<pointList extend="…" styleNumber="…"/>`.
