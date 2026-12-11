/**
 * The principle cases (`docs/principles/cases/*.json`), run on the
 * JavaScript core: one test per case, tagged with its principles.
 *
 * The format, and what `shows` is, are in `docs/principles/cases/README.md`.
 * The cells core runs the same files (`packages/cells-core/crates/cells-core/
 * tests/principle_cases.rs`), with the same pass and fail rules:
 *
 * - a case passes when every check after the load and after each step holds;
 * - a case listed under `expectedFailures.js` must fail: if it passes, the
 *   test fails, so the list stays true.
 *
 * This runner is the driver layer a case leaves to each core: it reads what
 * the document shows from the renderer instructions the core keeps for the
 * viewer (`core.core.rendererInstructionBuilder`) and the state
 * `returnAllStateVariables` gives, and the diagnostics from
 * `core.core.diagnostics`, so its tests are `internal`.
 */
import { describe, expect, it } from "vitest";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { createTestCore } from "../utils/test-core";
import {
    updateBooleanInputValue,
    updateMathInputValue,
} from "../utils/actions";
import { principle } from "./principle";
import type { PrincipleId } from "./registry";

type Level = "error" | "warning" | "info";

type ExpectedDiagnostic = {
    code: string;
    level: Level;
    marks: string;
    message?: string;
};

type Expectation = {
    shows?: string;
    diagnostics?: ExpectedDiagnostic[];
};

type Step = (
    | { do: "typeMath"; name: string; value: string }
    | { do: "setBoolean"; name: string; value: boolean }
    | { do: "reload" }
) & { expect: Expectation };

type ExpectedFailure = { ref: string; reason: string };

type Case = {
    principle: PrincipleId | PrincipleId[];
    name: string;
    doenetML: string;
    variants?: number[];
    expect: Expectation;
    steps?: Step[];
    expectedFailures?: { js?: ExpectedFailure; cells?: ExpectedFailure };
};

const casesDir = path.resolve(
    path.dirname(fileURLToPath(import.meta.url)),
    "../../../../../docs/principles/cases",
);

const caseFiles = fs
    .readdirSync(casesDir)
    .filter((f) => f.endsWith(".json"))
    .sort();

// ---- What the document shows ----------------------------------------------

/** Components whose children show in their place. Any other component
 * shows as one piece of text, followed by the boxes of the errors inside
 * it (README, "shows"). */
const CONTAINERS = new Set([
    "document",
    "p",
    "div",
    "span",
    "section",
    "subsection",
    "subsubsection",
    "aside",
    "module",
]);

/** Components a reader works with rather than reads: an input shows its
 * value in brackets, a graph or an answer its name in brackets. */
const OPAQUE = new Set(["graph", "answer"]);

const BLANK = "＿";

function boxMarker(code: string | null | undefined): string {
    return `⟦${code ? code.replace(/^doenet-/, "") : "?"}⟧`;
}

/** The text form of a math the core gives only as LaTeX. */
function latexToPlain(latex: string): string {
    return latex
        .replace(/\\left|\\right/g, "")
        .replace(/\\[,;: ]/g, " ")
        .replace(/\s+/g, " ")
        .trim();
}

async function shows(core: any): Promise<string> {
    const sv: Record<string, any> = await core.returnAllStateVariables(
        false,
        true,
    );
    // What the viewer is told to draw: per component, its renderer's
    // state values and its children to render.
    const rendered: Record<string, any> =
        core.core.rendererInstructionBuilder.rendererState;

    const childrenOf = (idx: number): any[] =>
        rendered[idx]?.childrenInstructions ?? [];

    // The boxes inside a component that shows as one piece.
    const errorsInside = (idx: number): string[] =>
        childrenOf(idx).flatMap((c: any) => {
            if (!c || typeof c !== "object") return [];
            if (rendered[c.componentIdx]?.stateValues?.hidden) return [];
            if (c.componentType === "_error")
                return [render(c)].filter((b) => b.includes("⟦"));
            return errorsInside(c.componentIdx);
        });

    const textOf = (c: any): string => {
        const t: string = c.componentType;
        const own = sv[c.componentIdx]?.stateValues ?? {};
        const drawn = rendered[c.componentIdx]?.stateValues ?? {};
        if (OPAQUE.has(t)) return `[${t}]`;
        if (t.endsWith("Input")) {
            const v =
                t === "booleanInput"
                    ? String(own.value ?? drawn.value)
                    : typeof own.text === "string"
                      ? own.text
                      : latexToPlain(drawn.rawRendererValue ?? "");
            return `[${v === BLANK ? "" : v}]`;
        }
        if (typeof own.text === "string") return own.text;
        if (typeof drawn.text === "string") return drawn.text;
        if (typeof drawn.latex === "string") return latexToPlain(drawn.latex);
        return childrenOf(c.componentIdx).map(render).join("");
    };

    const render = (c: any): string => {
        if (typeof c === "string") return c;
        if (!c || typeof c !== "object") return "";
        const drawn = rendered[c.componentIdx]?.stateValues ?? {};
        if (drawn.hidden) return "";
        const t: string = c.componentType;
        if (t === "_error") {
            // An error that only repeats one of its children's shows no
            // box of its own.
            const own =
                drawn.showMessage === false
                    ? ""
                    : boxMarker(
                          drawn.code ?? sv[c.componentIdx]?.stateValues?.code,
                      );
            return own + childrenOf(c.componentIdx).map(render).join("");
        }
        if (t === "setup") return "";
        if (CONTAINERS.has(t))
            return childrenOf(c.componentIdx).map(render).join("");
        return textOf(c) + errorsInside(c.componentIdx).join("");
    };

    const doc = Object.values(sv).find(
        (c: any) => c.componentType === "document",
    );
    return render({
        componentIdx: (doc as any).componentIdx,
        componentType: "document",
    });
}

// ---- Checks -----------------------------------------------------------------

type ActualDiagnostic = {
    code: string;
    level: string;
    marks: string;
    message: string;
};

function diagnostics(core: any, doenetML: string): ActualDiagnostic[] {
    return (core.core.diagnostics as any[])
        .filter(
            (d) =>
                d.type !== "accessibility" &&
                !String(d.code ?? "").startsWith("doenet-a"),
        )
        .map((d) => ({
            code: d.code ?? "",
            level: d.type,
            marks: d.position
                ? doenetML.substring(
                      d.position.start.offset,
                      d.position.end.offset,
                  )
                : "",
            message: d.message ?? "",
        }));
}

function codeMatches(want: string, got: string) {
    return want.endsWith("*")
        ? got.startsWith(want.slice(0, -1))
        : want === got;
}

function showsMatches(want: string, got: string) {
    const strip = (s: string) => s.replace(/[\s,]+/g, "");
    const pattern = strip(want)
        .split(/(⟦[^⟧]*\*⟧)/)
        .map((part) =>
            /^⟦[^⟧]*\*⟧$/.test(part)
                ? `⟦${part.slice(1, -2).replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}[^⟧]*⟧`
                : part.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"),
        )
        .join("");
    return new RegExp(`^${pattern}$`).test(strip(got));
}

/** What fails of `expectation` now, as sentences; none when it holds. */
async function check(
    core: any,
    doenetML: string,
    expectation: Expectation,
    when: string,
): Promise<string[]> {
    const failures: string[] = [];
    if (expectation.shows !== undefined) {
        const got = await shows(core);
        if (!showsMatches(expectation.shows, got)) {
            failures.push(
                `${when}: shows ${JSON.stringify(got)}, expected ${JSON.stringify(expectation.shows)}`,
            );
        }
    }
    const unmatched = diagnostics(core, doenetML);
    const missing: ExpectedDiagnostic[] = [];
    for (const want of expectation.diagnostics ?? []) {
        const i = unmatched.findIndex(
            (got) =>
                codeMatches(want.code, got.code) &&
                got.level === want.level &&
                got.marks === want.marks &&
                (want.message === undefined ||
                    got.message.includes(want.message)),
        );
        if (i === -1) missing.push(want);
        else unmatched.splice(i, 1);
    }
    for (const want of missing) {
        failures.push(
            `${when}: no ${want.level} ${want.code} at ${JSON.stringify(want.marks)}${want.message === undefined ? "" : ` saying ${JSON.stringify(want.message)}`}`,
        );
    }
    for (const got of unmatched) {
        failures.push(
            `${when}: unexpected ${got.level} ${got.code} at ${JSON.stringify(got.marks)}: ${got.message}`,
        );
    }
    return failures;
}

/** Every failure of `c`, in order; none when it passes. */
async function run(c: Case): Promise<string[]> {
    const failures: string[] = [];
    for (const variant of c.variants ?? [undefined]) {
        const v = variant === undefined ? "" : ` (variant ${variant})`;
        const load = (initialState?: string) =>
            createTestCore({
                doenetML: c.doenetML,
                requestedVariantIndex: variant,
                initialState,
                // As a reader's document reports one: a warning (DIAGNOSTICS-1.1).
                errorsAfterLoad: "warn",
            });
        let loaded;
        try {
            loaded = await load();
        } catch (e) {
            failures.push(`does not load${v}: ${e}`);
            continue;
        }
        failures.push(
            ...(await check(
                loaded.core,
                c.doenetML,
                c.expect,
                `after the load${v}`,
            )),
        );
        for (const [i, step] of (c.steps ?? []).entries()) {
            const { core, resolvePathToNodeIdx } = loaded;
            if (step.do === "typeMath") {
                await updateMathInputValue({
                    latex: step.value,
                    componentIdx: await resolvePathToNodeIdx(step.name),
                    core,
                });
            } else if (step.do === "setBoolean") {
                await updateBooleanInputValue({
                    boolean: step.value,
                    componentIdx: await resolvePathToNodeIdx(step.name),
                    core,
                });
            } else if (step.do === "reload") {
                await core.saveImmediately();
                loaded = await load(loaded.scoreState.state);
            } else {
                throw Error(`unknown step ${JSON.stringify(step)}`);
            }
            failures.push(
                ...(await check(
                    loaded.core,
                    c.doenetML,
                    step.expect,
                    `after step ${i + 1} (${step.do})${v}`,
                )),
            );
        }
    }
    return failures;
}

// The older Rust core (`DOENET_TEST_CORE=rust`) is not a core these cases
// judge, and their expected failures are the JavaScript core's.
describe.skipIf(process.env.DOENET_TEST_CORE === "rust")(
    "Principle cases",
    () => {
        for (const file of caseFiles) {
            const { cases } = JSON.parse(
                fs.readFileSync(path.join(casesDir, file), "utf8"),
            ) as { cases: Case[] };
            describe(file, () => {
                for (const c of cases) {
                    const ids = (
                        Array.isArray(c.principle) ? c.principle : [c.principle]
                    ) as [PrincipleId, ...PrincipleId[]];
                    const expected = c.expectedFailures?.js;
                    it(
                        `${ids.join(", ")}: ${c.name}`,
                        { tags: [...principle(...ids), "internal"] },
                        async () => {
                            const failures = await run(c);
                            if (expected) {
                                expect(
                                    failures.length,
                                    `expected to fail (${expected.ref}: ${expected.reason}), but it passes: remove it from expectedFailures.js`,
                                ).toBeGreaterThan(0);
                            } else {
                                expect(failures.join("\n")).toBe("");
                            }
                        },
                    );
                }
            });
        }
    },
);
