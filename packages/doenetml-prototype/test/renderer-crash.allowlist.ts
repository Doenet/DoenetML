/**
 * The known findings of `renderer-crash.audit.tsx`, by signature, each with
 * why it is no renderer fault, or its issue or CORE-REQUESTS row.
 *
 * `seen` says when a run finds it: `always` on the corpus (the spec
 * cases, the docs examples, every tag alone); `fuzz` only with
 * `CRASH_FUZZ`; `sometimes`, a leftover of an earlier case that a run may
 * or may not catch. An `always` entry a run no longer finds, or a `fuzz`
 * one a fuzz run doesn't, fails the audit until it is removed.
 */
export type Known = { seen: "always" | "fuzz" | "sometimes"; reason: string };

/** jsdom and no network: no renderer fault. */
const environment = (reason: string, seen: Known["seen"] = "always") => ({
    seen,
    reason: `environment: ${reason}`,
});

export const CRASH_KNOWN: Record<string, Known> = {
    "console: [prefigure] warmup failed Error: Only URLs with a scheme in: file and data are supported by the default ESM loader. Received protocol '…'":
        environment(
            "prefigure loads its compiler from an https URL, which Node's ESM loader refuses (a browser loads it)",
        ),
    "console: Error: Only URLs with a scheme in: file and data are supported by the default ESM loader. Received protocol '…'":
        environment("the same https import of prefigure, when a chart draws"),
    "console: TypeError: fetch failed": environment(
        "the test has no network: prefigure's and a chart's fetches fail, logged when they time out, so a run may not catch it",
        "sometimes",
    ),
    "console: TypeError: textRange(...).getClientRects is not a function":
        environment(
            "jsdom has no layout: CodeMirror measures text with Range.getClientRects",
        ),
    "console: Failed to initialize diagnostics handler TypeError: URL.createObjectURL is not a function":
        environment(
            "jsdom has no blob URLs: the code editor's language worker is made from one",
        ),
    "console: Failed to initialize diagnostics handler (unprintable)":
        environment(
            "the code editor's language worker failing to start in jsdom, logged with a value that has no text",
            "sometimes",
        ),
    "console: (unprintable)": environment(
        "the code editor's language worker, after an earlier case, logging a value that has no text",
        "sometimes",
    ),
    "core: Error: The cells core stopped: panicked at /rustc/NdNbNbNeNdNdfdNaNaNefaeNfNdN/library/alloc/src/raw_vec/mod.rs:N:N:":
        {
            seen: "fuzz",
            reason: 'core: a capacity overflow on a huge count, `<matrix numRows="1e308"/>`, `<derivative numInputs="1e308"/>`: CORE-REQUESTS row 241, criterion 5',
        },
    "core: Error: The cells core stopped: panicked at crates/cells-core/src/compile/ir/wiring.rs:N:N:":
        {
            seen: "fuzz",
            reason: 'core: `<list maxNumber="NaN"/>` panics in wiring.rs: CORE-REQUESTS row 242, criterion 5',
        },
};
