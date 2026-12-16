# Coverage: 2026-12-11-claude-cloud-1e8b656

Machine **claude-cloud** (Intel(R) Xeon(R) Processor @ 2.30GHz, 4 cores, 16087 MB, Linux 6.18.44-fc-v1523 x64, Node v22.23.5); commit `1e8b656`; 2026-12-11.

Builds: JS: source, bundled by src/bundle-driver.mjs; Rust: wasm-pack --release, without logging features; cells: wasm-pack --release (npm run build -w packages/cells-core).

Notes: Run in a Claude Code cloud container (4 vCPUs of a shared Intel Xeon host, 16 GB), not a dedicated machine. The Node layer only, on the real documents: the four of #3019's run and the seven of Doenet/DoenetML#3031 (the JS core's slow documents and textbook). Each measurement is one process on one thread.

What each core can run: every fixture of the run, synthetic and real. ✓ means it loaded, ticked and left the values the fixture expects; a real document has no value check. ✗ gives the values that were wrong. A timeout is 120 s for the load, 15 s for a tick.

| Fixture | JS | Rust | cells |
|---|---|---|---|
| discrete-sir | ✓ (no value check) | unsupported at tick: typing into a mathInput (the Rust core has no mathInput) | ✓ (no value check) |
| dot-plot-4 | ✓ unchecked (the check ran out of time) | ✓ unchecked (the check ran out of time) | ✓ unchecked (the check ran out of time) |
| dot-plot-drag-50 | unsupported at tick: target Ps[1].P did not resolve | unsupported at tick: target Ps[1].P did not resolve | ✓ unchecked (the check ran out of time) |
| hardware-assignment-2 | ✓ unchecked (the check ran out of time) | ✓ unchecked (the check ran out of time) | ✓ unchecked (the check ran out of time) |
| homework | ✓ (no value check) | unsupported at tick: typing into a mathInput (the Rust core has no mathInput) | ✓ (no value check) |
| lesson | ✓ (no value check) | ✓ (no value check) | ✓ (no value check) |
| measures-of-spread | ✓ (no value check) | ✓ (no value check) | ✓ (no value check) |
| sir | ✓ (no value check) | ✓ (no value check) | ✓ (no value check) |
| textbook | ✓ (no value check) | unsupported at tick: typing into a mathInput (the Rust core has no mathInput) | ✓ (no value check) |
| unit-circle-labeling | ✓ (no value check) | ✓ (no value check) | unsupported at load: [cells core gap] load: Error: a build after the load found an error the load did not report, which the core must never let happen: '_boolean1' has no default prop, so a bare reference to it cannot supply a value |
| venn | ✓ (no value check) | unsupported at tick: action triggerActions in the Rust core | ✓ (no value check) |
