/**
 * The cases of the spec files, the principle files (`docs/principles/*.md`)
 * and the tag specs (`docs/tags/*.md`): fenced `yaml case` blocks under the
 * statement they check, read by `./specCases.ts`. They run on every core
 * through the core-neutral `HeadlessCore` interface (`@doenet/utils`): the
 * JavaScript core (`createJavascriptHeadlessCoreFactory`) and the cells core
 * (`createCellsHeadlessCoreFactory`, `packages/doenetml-worker/src/cells/
 * headless.ts`). One test per case and core, tagged with the case's
 * principles.
 *
 * The format, and what `shows` is, are in `docs/principles/README.md`
 * ("Cases"); the tag specs' use of it is in `docs/tags/README.md`.
 *
 * - A case passes when every check after the load and after each step holds.
 * - A case listed under its core in `expectedFailures` (`js`, `cells`) must
 *   fail: if it passes, the test fails, so the lists stay true.
 *
 * What a check reads is what the interface gives any caller: the flat DAST
 * a renderer would hold (`getFlatDast`, turned into `shows` by `./shows.ts`,
 * the same function for both cores), the diagnostics (`getDiagnostics`,
 * each marked by its source position), what one drawn component shows
 * (`showsOf`: its element's part of the flat DAST, by `./shows.ts`), what
 * one component drawn in a graph renders (`renders`: its element's props,
 * described the same way for every core by `./graphics.ts`), and
 * what a reference is, written where the document doesn't have it: before
 * the load, each reference check is written into the source in a
 * `<setup>` (`./referenceChecks.ts`), and a check reads the values of what
 * its span holds (`getChildren`, `readProperties`), compared by
 * `./values.ts`. The diagnostics the injected text causes are left out,
 * and the others are marked in the case's own source. A step is the action a core's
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
import type { HeadlessAction, HeadlessCore } from "@doenet/utils";
import { headlessFactory, type CoreName } from "../utils/headless-cores";
import { principle } from "./principle";
import type { PrincipleId } from "./registry";
import { lezerToDast } from "@doenet/parser";
import { shows, showsMatch, showsOf } from "./shows";
import {
    describe as describeDrawn,
    elementInGraph,
    rendersDifferences,
} from "./graphics";
import {
    diagnosticsInSource,
    readReference,
    siteKey,
    writeReferenceChecks,
    type InjectedSource,
    type ReferenceSite,
} from "./referenceChecks";
import { describeMade, describeValue, valueMatches } from "./values";
import {
    readCaseFiles,
    type Case,
    type ExpectedDiagnostic,
    type Expectation,
} from "./specCases";

// The cases, and the files they come from: `./specCases.ts`.
const caseFiles = readCaseFiles();

// ---- The cores ---------------------------------------------------------------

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
 * its commit. The cells core keeps no separate immediate value, so it takes
 * the text as entered at once and the commit as nothing: a known gap,
 * #3277, which `editText` cases list as expected failures on it. */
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

/** What fails of `expectation` now, as sentences; none when it holds. */
async function check(
    core: HeadlessCore,
    doenetML: string,
    injected: InjectedSource,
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
    // What one drawn component shows.
    if (expectation.showsOf !== undefined) {
        const flatDast = await core.getFlatDast();
        for (const s of expectation.showsOf) {
            const path = s.name.startsWith("$") ? s.name.slice(1) : s.name;
            const resolved = await core.resolvePath(path);
            if (resolved.status !== "resolved") {
                failures.push(
                    `${when}: showsOf ${s.name}: it does not resolve (${resolved.status})`,
                );
                continue;
            }
            const got = showsOf(flatDast, resolved.component.componentIdx);
            if (got === null) {
                failures.push(
                    `${when}: showsOf ${s.name}: no element is drawn for it (it is in a <setup>, hidden or inside something hidden, or it draws only its children, as a <group> does), so it shows nothing to check`,
                );
            } else if (!showsMatch(s.shows, got, bound)) {
                failures.push(
                    `${when}: ${s.name} shows ${JSON.stringify(got)}, expected ${JSON.stringify(s.shows)}`,
                );
            }
        }
    }
    // What one component drawn in a graph renders: the fields of its
    // description (`./graphics.ts`) the case names.
    if (expectation.renders !== undefined) {
        const flatDast = await core.getFlatDast();
        for (const [name, want] of Object.entries(expectation.renders)) {
            const path = name.startsWith("$") ? name.slice(1) : name;
            const resolved = await core.resolvePath(path);
            if (resolved.status !== "resolved") {
                failures.push(
                    `${when}: renders ${name}: it does not resolve (${resolved.status})`,
                );
                continue;
            }
            const element = elementInGraph(
                flatDast,
                resolved.component.componentIdx,
            );
            if (element === null) {
                failures.push(
                    `${when}: renders ${name}: it is not drawn in a graph (it is hidden, or not in a graph)`,
                );
                continue;
            }
            for (const difference of rendersDifferences(
                want,
                describeDrawn(element),
            )) {
                failures.push(`${when}: renders ${name}: ${difference}`);
            }
        }
    }
    // What a reference is, written in a `<setup>` where the document
    // doesn't have it (`./referenceChecks.ts`): its exact value.
    for (const r of expectation.references ?? []) {
        const what = `${when}: ${r.ref}${r.at ? ` at ${r.at}` : ""}`;
        const made = await readReference(core, injected.paths.get(siteKey(r))!);
        if (!valueMatches(r.value, made)) {
            failures.push(
                `${what} is ${describeMade(made)}, expected ${describeValue(r.value)}`,
            );
        }
    }
    const unmatched = await diagnosticsInSource(core, doenetML, injected);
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

/** The reference checks made while each DoenetML is loaded: the case's
 * from the start, then a new one at each `load` step. */
function referenceSites(c: Case): ReferenceSite[][] {
    const segments: ReferenceSite[][] = [[...(c.expect.references ?? [])]];
    for (const step of c.steps ?? []) {
        if (step.do === "load") segments.push([]);
        segments[segments.length - 1].push(...(step.expect.references ?? []));
    }
    return segments;
}

/** `doenetML` with `sites` written in (`./referenceChecks.ts`). */
function inject(doenetML: string, sites: ReferenceSite[]): InjectedSource {
    return writeReferenceChecks({
        doenetML,
        dast: lezerToDast(doenetML),
        sites,
    });
}

/** Every failure of `c` on `coreName`, in order; none when it passes. */
async function run(c: Case, coreName: CoreName): Promise<string[]> {
    const made = await headlessFactory(coreName);
    const driver = DRIVERS[coreName];
    const failures: string[] = [];
    for (const variant of c.variants ?? [undefined]) {
        const v = variant === undefined ? "" : ` (variant ${variant})`;
        // The values each `«name»` stands for, in this variant.
        const bound = new Map<string, string>();
        // The DoenetML loaded now: the case's, or a `load` step's; and that
        // DoenetML with the reference checks made while it is loaded
        // written in, which is what the core loads.
        const sites = referenceSites(c);
        let segment = 0;
        let doenetML = c.doenetML;
        let injected: InjectedSource;
        // The variant loaded now: the case's, or a `load` step's.
        let current = variant;
        let core: HeadlessCore;
        try {
            injected = inject(doenetML, sites[segment]);
            core = await made.create({
                doenetML: injected.doenetML,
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
                        injected,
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
                            doenetML: injected.doenetML,
                            variantIndex: current,
                            savedState,
                        });
                    } else if (step.do === "load") {
                        await core.terminate();
                        doenetML = step.doenetML ?? c.doenetML;
                        injected = inject(doenetML, sites[++segment]);
                        core = await made.create({
                            doenetML: injected.doenetML,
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
                    ...(await check(
                        core,
                        doenetML,
                        injected,
                        step.expect,
                        when,
                        bound,
                    )),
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
                for (const { file, cases } of caseFiles) {
                    describe(file, () => {
                        for (const c of cases) {
                            const ids = c.principle as [
                                PrincipleId,
                                ...PrincipleId[],
                            ];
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
