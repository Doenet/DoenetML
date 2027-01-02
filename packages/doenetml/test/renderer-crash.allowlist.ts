/**
 * The known findings of `renderer-crash.audit.tsx`, by signature, each with
 * why it is no renderer fault, or its issue or CORE-REQUESTS row.
 *
 * `seen` says when a run finds it: `always` on the corpus (the spec
 * cases, the docs examples, every tag alone); `fuzz` only with
 * `CRASH_FUZZ`; `sometimes`, a leftover of an earlier case that a run may
 * or may not catch. An `always` entry a run no longer finds, or a `fuzz`
 * one a fuzz run doesn't, fails the audit until it is removed.
 *
 * `only` names the cases (by their place, as the audit prints it) that may
 * give it: for a fault known in those alone, so the same signature in any
 * other case still fails. Unless `seen` is `sometimes`, each of them must
 * give it: one that no longer does, or is no longer there (renamed, say),
 * fails the audit until it is taken out.
 */
export type Known = {
    seen: "always" | "fuzz" | "sometimes";
    reason: string;
    only?: string[];
};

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
    "console: Failed to initialize diagnostics handler TypeError: Cannot read properties of undefined (reading '…')":
        environment(
            "jsdom has no blob URLs, and the URL.createObjectURL that Vitest 4 gives it can't read jsdom's Blob (no `_buffer` in it): the code editor's language worker is made from one",
        ),
};
