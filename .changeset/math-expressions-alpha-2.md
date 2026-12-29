---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Math engine: update `math-expressions` to 3.0.0-alpha.2, which fixes several numerical evaluations.

- A number plus a very small exponential is no longer wrong: `1+exp(-150)` was 2 and is now 1.
- Some products, and some large powers, no longer have wrong digits. For example,
  `exp(-60)*sin(sqrt(2))` was wrong from the second digit, and `pi^100` from the tenth.
- Some very small values, such as `exp(-700)`, are no longer 0.

If you install `@doenet/doenetml` in your own application, update `math-expressions` with it:
`npm install math-expressions@^3.0.0-alpha.2`.
