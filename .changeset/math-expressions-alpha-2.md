---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Math engine: update `math-expressions` to 3.0.0-alpha.2, which fixes several numerical evaluations.

- A very small exponential beside another number, such as `1+exp(-560)`, no longer hangs or runs out
  of memory.
- Some values with large powers, nested products or several complex factors, such as
  `pi*e*(3+i)^60`, no longer have wrong digits.
- Very small values, such as `exp(-700)`, are no longer 0.

If you install `@doenet/doenetml` in your own application, update `math-expressions` with it:
`npm install math-expressions@^3.0.0-alpha.2`.
