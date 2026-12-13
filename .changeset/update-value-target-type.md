---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
"@doenet/doenetml-headless": patch
---

An `<updateValue>` reads `newValue` as its target's type (ACTIONS-1.3), so `type` is no longer needed.

- **`newValue` is read as the type of the `target`**, decided when the document loads: a bare `$b` is b's tag, an input what it holds, and a property its type. `<updateValue target="$b" newValue="true"/>` now sets a `<boolean>` to true, and `<updateValue target="$t" newValue="bye now"/>` sets a `<text>` (or a `<textInput>`, `<codeEditor>` or `<label>`) to the text `bye now`. Before, `newValue` was a math unless `type` was written, so these left the target unchanged, silently (and `newValue="false"` only seemed to work on a boolean). A target that a `<group>`, a case of a `<conditionalContent>`, an option of a `<select>` or an iteration stands for is read as the component it stands for, and a list as its entries. A number and a math stay as they were.
- **A `newValue` of a related type converts:** a `<math>` written into a `<text>` target is its text. `newValue="true"` (or `false`) on a `<number>` or `<math>` target is a type mix, a blank, with the boolean–number warning (`doenet-w0203`), as a `<boolean>` there already was.
- **A written `type` that disagrees with the target is an error at load,** a new `doenet-e0096`, and is ignored: the target's type is used. One that agrees is allowed, and `math` and `number` agree with each other. A `type` that names no type is reported the same way, except on a target made as the document runs (below).
- **A target that may be of more than one type is an error at load,** a new `doenet-e0097` (a `<conditionalContent>` showing a `<number>` in one case and a `<boolean>` in another): `newValue` is one value, read one way, so the `<updateValue>` changes nothing.
- **A target whose content is made as the document runs,** such as a `<collect>`, is read as before: `newValue` is read as the written `type`, or as a math, and a `type` that names no type is an invalid value (`doenet-i0048`).

A document that wrote a `type` disagreeing with its target (`type="number"` on a text target) now reads `newValue` as the target's type instead.
