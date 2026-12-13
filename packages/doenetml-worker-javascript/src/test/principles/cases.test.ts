/**
 * The principle cases (`docs/principles/cases/*.json`), run on every core
 * through the core-neutral `HeadlessCore` interface (`@doenet/utils`): the
 * JavaScript core (`createJavascriptHeadlessCoreFactory`) and the cells core
 * (`createCellsHeadlessCoreFactory`, `packages/doenetml-worker/src/cells/
 * headless.ts`). One test per case and core, tagged with the case's
 * principles.
 *
 * The format, and what `shows` is, are in `docs/principles/cases/README.md`.
 *
 * - A case passes when every check after the load and after each step holds.
 * - A case listed under its core in `expectedFailures` (`js`, `cells`) must
 *   fail: if it passes, the test fails, so the lists stay true.
 *
 * What a check reads is what the interface gives any caller: the flat DAST
 * a renderer would hold (`getFlatDast`, turned into `shows` by `./shows.ts`,
 * the same function for both cores) and the diagnostics (`getDiagnostics`,
 * each marked by its source position). A step is the action a core's
 * renderer sends (`DRIVERS`); a reload saves the state (`serializeState`)
 * and creates a new core from it; a load creates a new core with no saved
 * state, from the case's DoenetML or the one the step gives. A case states
 * only public behavior, so its tests are not `internal`.
 *
 * A `shows` may name a value the case doesn't fix, such as a random draw, as
 * `«a»`: it stands for any text, the same text wherever `«a»` appears in the
 * case's checks for one variant.
 *
 * `PRINCIPLE_CASES_REPORT=<path>` appends each case's result on each core,
 * with its failures, to that file.
 */
import { describe, expect, it } from "vitest";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import type {
    HeadlessAction,
    HeadlessCore,
    HeadlessCoreFactory,
} from "@doenet/utils";
import { createJavascriptHeadlessCoreFactory } from "../../headless";
import { createCellsHeadlessCoreFactory } from "../../../../doenetml-worker/src/cells/headless";
import { principle } from "./principle";
import type { PrincipleId } from "./registry";
import { shows, showsMatch } from "./shows";

type Level = "error" | "warning" | "info";

type ExpectedDiagnostic = {
    /** Today's code, a note for the reader: not compared. */
    code?: string;
    level: Level;
    marks: string;
    /** Text the message must quote: what the author wrote. */
    quotes?: string[];
};

type Expectation = {
    shows?: string;
    diagnostics?: ExpectedDiagnostic[];
};

type Step = (
    | { do: "typeMath"; name: string; value: string }
    | { do: "typeText"; name: string; value: string }
    | { do: "editText"; name: string; value: string }
    | { do: "setBoolean"; name: string; value: boolean }
    | { do: "click"; name: string }
    | { do: "submit"; name: string }
    | { do: "drag"; name: string; to: number[] | number[][] }
    | { do: "reload" }
    | { do: "load"; doenetML?: string; variant?: number }
) & { expect: Expectation };

type ExpectedFailure = { ref: string; reason: string };

type CoreName = "js" | "cells";

type Case = {
    principle: PrincipleId | PrincipleId[];
    name: string;
    doenetML: string;
    variants?: number[];
    expect: Expectation;
    steps?: Step[];
    expectedFailures?: Partial<Record<CoreName, ExpectedFailure>>;
};

const here = path.dirname(fileURLToPath(import.meta.url));
const casesDir = path.resolve(here, "../../../../../docs/principles/cases");
const packages = path.resolve(here, "../../../..");

const caseFiles = fs
    .readdirSync(casesDir)
    .filter((f) => f.endsWith(".json"))
    .sort();

// ---- The cores ---------------------------------------------------------------

/** Each core's factory, made once. */
const FACTORIES: Record<CoreName, () => Promise<HeadlessCoreFactory>> = {
    js: async () =>
        createJavascriptHeadlessCoreFactory({
            wasm: fs.readFileSync(
                path.join(
                    packages,
                    "doenetml-worker-rust/lib-js-wasm-binding/pkg/lib_doenetml_worker_bg.wasm",
                ),
            ),
        }),
    cells: () =>
        createCellsHeadlessCoreFactory({
            wasm: fs.readFileSync(
                path.join(packages, "cells-core/pkg/cells_wasm_bg.wasm"),
            ),
        }),
};

const factories = new Map<CoreName, Promise<HeadlessCoreFactory>>();
function factory(core: CoreName) {
    if (!factories.has(core)) factories.set(core, FACTORIES[core]());
    return factories.get(core)!;
}

/** The action a button sends when clicked, the same on both cores: an
 * `<updateValue>`'s `updateValue`, a `<callAction>`'s `callAction`, a
 * `<triggerSet>`'s `triggerActions`; a point's `pointClicked`. */
function clickAction(componentType: string): string {
    switch (componentType) {
        case "updateValue":
            return "updateValue";
        case "callAction":
            return "callAction";
        case "triggerSet":
            return "triggerActions";
        case "point":
            return "pointClicked";
        default:
            throw Error(`no click for a <${componentType}>`);
    }
}

/** What a text input's renderer sends on both cores: the text typed, then
 * its commit (which the cells core, keeping no separate immediate value,
 * takes as nothing). */
function typeText(componentIdx: number, value: string): HeadlessAction[] {
    return [
        {
            componentIdx,
            actionName: "updateImmediateValue",
            args: { text: value },
        },
        { componentIdx, actionName: "updateValue" },
    ];
}

/** A text typed into a text input and not entered (no blur, no Enter), the
 * same on both cores. */
function editText(componentIdx: number, value: string): HeadlessAction[] {
    return [
        {
            componentIdx,
            actionName: "updateImmediateValue",
            args: { text: value },
        },
    ];
}

/** A drag of a graphical object, released where it ends: the action each
 * core's renderer sends at the end of the drag, the same on both cores but
 * for a point's (`movePoint` in the JavaScript core, `move` in the cells
 * core). `to` is where it ends: a point's coordinates, a vector's head, a
 * circle's center, a line's or a segment's two points, or a polygon's
 * vertices, every one. */
function drag(
    pointAction: string,
): (
    componentIdx: number,
    componentType: string,
    to: number[] | number[][],
) => HeadlessAction[] {
    return (componentIdx, componentType, to) => {
        const [first, second] = to as number[][];
        const args: Record<string, unknown> =
            componentType === "point"
                ? { x: to[0], y: to[1] }
                : componentType === "vector"
                  ? { headcoords: to }
                  : componentType === "circle"
                    ? { center: to }
                    : componentType === "line" ||
                        componentType === "lineSegment"
                      ? { point1coords: first, point2coords: second }
                      : componentType === "polygon"
                        ? { pointCoords: { ...(to as number[][]) } }
                        : {};
        const actionName =
            componentType === "point"
                ? pointAction
                : componentType === "line"
                  ? "moveLine"
                  : componentType === "lineSegment"
                    ? "moveLineSegment"
                    : componentType === "vector"
                      ? "moveVector"
                      : componentType === "circle"
                        ? "moveCircle"
                        : componentType === "polygon"
                          ? "movePolygon"
                          : undefined;
        if (!actionName) throw Error(`no drag for a <${componentType}>`);
        return [{ componentIdx, actionName, args }];
    };
}

/** An answer's check-work button, the same on both cores. */
function submitAnswer(componentIdx: number): HeadlessAction[] {
    return [{ componentIdx, actionName: "submitAnswer", args: {} }];
}

/** What each core's renderer sends for a step: the actions of the inputs
 * the cases drive. The JavaScript core's math input takes LaTeX, then
 * commits it; the cells core's takes the text and parses it. */
const DRIVERS: Record<
    CoreName,
    {
        typeMath(componentIdx: number, value: string): HeadlessAction[];
        typeText(componentIdx: number, value: string): HeadlessAction[];
        editText(componentIdx: number, value: string): HeadlessAction[];
        setBoolean(componentIdx: number, value: boolean): HeadlessAction[];
        click(componentIdx: number, componentType: string): HeadlessAction[];
        submit(componentIdx: number): HeadlessAction[];
        drag(
            componentIdx: number,
            componentType: string,
            to: number[] | number[][],
        ): HeadlessAction[];
    }
> = {
    js: {
        typeMath: (componentIdx, value) => [
            {
                componentIdx,
                actionName: "updateRawValue",
                args: { rawRendererValue: value },
            },
            { componentIdx, actionName: "updateValue" },
        ],
        typeText: typeText,
        editText: editText,
        setBoolean: (componentIdx, value) => [
            {
                componentIdx,
                actionName: "updateBoolean",
                args: { boolean: value },
            },
        ],
        click: (componentIdx, componentType) => [
            {
                componentIdx,
                actionName: clickAction(componentType),
                // A point's click names the point clicked.
                args: componentType === "point" ? { componentIdx } : {},
            },
        ],
        submit: submitAnswer,
        drag: drag("movePoint"),
    },
    cells: {
        typeMath: (componentIdx, value) => [
            { componentIdx, actionName: "updateValue", args: { text: value } },
        ],
        typeText: typeText,
        editText: editText,
        setBoolean: (componentIdx, value) => [
            {
                componentIdx,
                actionName: "updateBoolean",
                args: { boolean: value },
            },
        ],
        click: (componentIdx, componentType) => [
            {
                componentIdx,
                actionName: clickAction(componentType),
                // A point's click names the point clicked.
                args: componentType === "point" ? { componentIdx } : {},
            },
        ],
        submit: submitAnswer,
        drag: drag("move"),
    },
};

// ---- Checks -----------------------------------------------------------------

type ActualDiagnostic = {
    code: string;
    level: string;
    marks: string;
    message: string;
};

async function diagnostics(
    core: HeadlessCore,
    doenetML: string,
): Promise<ActualDiagnostic[]> {
    // Accessibility diagnostics are left out: no case says anything about
    // them.
    return (await core.getDiagnostics())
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
                      d.position.start.offset ?? 0,
                      d.position.end.offset ?? 0,
                  )
                : "",
            message: d.message ?? "",
        }));
}

/** What fails of `expectation` now, as sentences; none when it holds. */
async function check(
    core: HeadlessCore,
    doenetML: string,
    expectation: Expectation,
    when: string,
    bound: Map<string, string>,
): Promise<string[]> {
    const failures: string[] = [];
    if (expectation.shows !== undefined) {
        const got = shows(await core.getFlatDast());
        if (!showsMatch(expectation.shows, got, bound)) {
            failures.push(
                `${when}: shows ${JSON.stringify(got)}, expected ${JSON.stringify(expectation.shows)}`,
            );
        }
    }
    const unmatched = await diagnostics(core, doenetML);
    const missing: ExpectedDiagnostic[] = [];
    for (const want of expectation.diagnostics ?? []) {
        // A diagnostic's `code` is a note of today's code: not compared.
        const i = unmatched.findIndex(
            (got) =>
                got.level === want.level &&
                got.marks === want.marks &&
                (want.quotes ?? []).every((q) => got.message.includes(q)),
        );
        if (i === -1) missing.push(want);
        else unmatched.splice(i, 1);
    }
    for (const want of missing) {
        failures.push(
            `${when}: no ${want.level} at ${JSON.stringify(want.marks)}${want.quotes ? ` quoting ${JSON.stringify(want.quotes)}` : ""}`,
        );
    }
    for (const got of unmatched) {
        failures.push(
            `${when}: unexpected ${got.level} ${got.code} at ${JSON.stringify(got.marks)}: ${got.message}`,
        );
    }
    return failures;
}

/** The component a step names, from the document's root. */
async function resolve(
    core: HeadlessCore,
    name: string,
): Promise<{ componentIdx: number; componentType: string }> {
    const resolved = await core.resolvePath(name);
    if (resolved.status !== "resolved") {
        throw Error(`"${name}" does not resolve: ${resolved.status}`);
    }
    return resolved.component;
}

/** Every failure of `c` on `coreName`, in order; none when it passes. */
async function run(c: Case, coreName: CoreName): Promise<string[]> {
    const made = await factory(coreName);
    const driver = DRIVERS[coreName];
    const failures: string[] = [];
    for (const variant of c.variants ?? [undefined]) {
        const v = variant === undefined ? "" : ` (variant ${variant})`;
        // The values each `«name»` stands for, in this variant.
        const bound = new Map<string, string>();
        // The DoenetML loaded now: the case's, or a `load` step's.
        let doenetML = c.doenetML;
        // The variant loaded now: the case's, or a `load` step's.
        let current = variant;
        let core: HeadlessCore;
        try {
            core = await made.create({
                doenetML: c.doenetML,
                variantIndex: variant,
            });
        } catch (e) {
            failures.push(`does not load${v}: ${e}`);
            continue;
        }
        try {
            // A core that throws while it is read is a failure of the case,
            // as a step that throws is.
            try {
                failures.push(
                    ...(await check(
                        core,
                        doenetML,
                        c.expect,
                        `after the load${v}`,
                        bound,
                    )),
                );
            } catch (e) {
                failures.push(`after the load${v}: ${e}`);
                continue;
            }
            for (const [i, step] of (c.steps ?? []).entries()) {
                const when = `after step ${i + 1} (${step.do})${v}`;
                try {
                    if (step.do === "reload") {
                        const savedState = await core.serializeState();
                        await core.terminate();
                        core = await made.create({
                            doenetML,
                            variantIndex: current,
                            savedState,
                        });
                    } else if (step.do === "load") {
                        await core.terminate();
                        doenetML = step.doenetML ?? c.doenetML;
                        core = await made.create({
                            doenetML,
                            variantIndex: (current = step.variant ?? current),
                        });
                    } else {
                        const { componentIdx: idx, componentType } =
                            await resolve(core, step.name);
                        const actions =
                            step.do === "typeMath"
                                ? driver.typeMath(idx, step.value)
                                : step.do === "typeText"
                                  ? driver.typeText(idx, step.value)
                                  : step.do === "editText"
                                    ? driver.editText(idx, step.value)
                                    : step.do === "setBoolean"
                                      ? driver.setBoolean(idx, step.value)
                                      : step.do === "submit"
                                        ? driver.submit(idx)
                                        : step.do === "drag"
                                          ? driver.drag(
                                                idx,
                                                componentType,
                                                step.to,
                                            )
                                          : driver.click(idx, componentType);
                        for (const action of actions) {
                            await core.dispatchAction(action);
                        }
                    }
                } catch (e) {
                    failures.push(`${when}: ${e}`);
                    break;
                }
                failures.push(
                    ...(await check(core, doenetML, step.expect, when, bound)),
                );
            }
        } finally {
            await core.terminate();
        }
    }
    return failures;
}

/** Each case's result, appended to `PRINCIPLE_CASES_REPORT` when it is set. */
function report(coreName: CoreName, c: Case, failures: string[]) {
    const file = process.env.PRINCIPLE_CASES_REPORT;
    if (!file) return;
    const expected = c.expectedFailures?.[coreName];
    const result =
        failures.length === 0
            ? expected
                ? "UNEXPECTED PASS"
                : "pass"
            : expected
              ? `expected fail (${expected.ref})`
              : "FAIL";
    fs.appendFileSync(
        file,
        [
            `[${coreName}] ${result}: ${c.name}`,
            ...failures.map((f) => `    ${f}`),
        ]
            .map((line) => `${line}\n`)
            .join(""),
    );
}

// The older Rust core (`DOENET_TEST_CORE=rust`) is not a core these cases
// judge.
describe.skipIf(process.env.DOENET_TEST_CORE === "rust")(
    "Principle cases",
    () => {
        for (const coreName of ["js", "cells"] as CoreName[]) {
            describe(`${coreName} core`, () => {
                for (const file of caseFiles) {
                    const { cases } = JSON.parse(
                        fs.readFileSync(path.join(casesDir, file), "utf8"),
                    ) as { cases: Case[] };
                    describe(file, () => {
                        for (const c of cases) {
                            const ids = (
                                Array.isArray(c.principle)
                                    ? c.principle
                                    : [c.principle]
                            ) as [PrincipleId, ...PrincipleId[]];
                            const expected = c.expectedFailures?.[coreName];
                            it(
                                `${ids.join(", ")}: ${c.name}`,
                                { tags: principle(...ids) },
                                async () => {
                                    const failures = await run(c, coreName);
                                    report(coreName, c, failures);
                                    if (expected) {
                                        expect(
                                            failures.length,
                                            `expected to fail (${expected.ref}: ${expected.reason}), but it passes: remove it from expectedFailures.${coreName}`,
                                        ).toBeGreaterThan(0);
                                    } else {
                                        expect(failures.join("\n")).toBe("");
                                    }
                                },
                            );
                        }
                    });
                }
            });
        }
    },
);
