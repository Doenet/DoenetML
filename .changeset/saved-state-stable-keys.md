---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
---

Saved reader state is keyed by an identifier a rebuild reproduces, so a reload no longer restores values into the wrong components.

Saved state is keyed by each component's `stateId`, which for most components was simply its position in the build. Two things made that position move between builds of the same document:

- An element's attributes were walked in the iteration order of a Rust `HashMap`. That order is arbitrary and depends on what the page's worker had already done, so two builds of the same document could walk the same attributes in different orders. The indices minted along that walk went to the components built from the attributes, so `<point x="0" y="1" />` could hand `x` and `y` different identifiers on different builds, and a point the reader had dragged came back with its coordinates swapped — silently, with no error. Attributes are now walked in the order they were written.
- `<sort>`, `<shuffle>` and `<collect>` were the only composites that did not give their replacements an identifier of their own, so those also fell back to a build position. They now mint one the way every other composite already does.

Any element with two or more attributes that become components could have its saved values swapped this way. The values can simply appear in the wrong place, as with the point, but a value can also land on a component of a different type, and then the activity fails to load with an error: a dragged `<rectangle filled vertices="...">` in a `<repeat>` could have a vertex coordinate restored onto the list that holds that vertex's coordinates.

Reader state already saved under the old identifiers is not migrated. For many readers the old order happened to be the same on every visit, and it is often not the order the attributes were written in, so state saved before this release can come back on the wrong components after upgrading, which, as above, can also keep an activity from loading. From this release on, these identifiers no longer move.

Closes #1944.
