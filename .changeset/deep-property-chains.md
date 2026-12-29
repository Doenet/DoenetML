---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Deep property chains work: each step after a property is a property of the value so far. `$Q.x.latex`, `$l.points[1].coords`, `$l.points[1].xs[1]`, `$pg.vertices[3].x.latex`, `$v.head.coords`, `$P.xs[1].text`, `$v.xs[1].text` and, after an entry of a list, `$pl[2].coords.latex` and `$c[2].x.latex` give their values (they were a blank), in text, in a math, in an attribute and written as a tag, follow an index from a value, and a write through one whose last step can be inverted reaches the source. A step that names nothing (`$Q.x.bad`) is the warning a single property gets, naming the reference, in place of an info naming an internal path. A property after a list a property makes (`$l.points.x`) still names nothing.

**Breaking:** a step that names nothing after a property now gives warning `w0104` in place of info `i0018`, and references that were a blank now give values.
