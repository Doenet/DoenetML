/**
 * The cases the case runner (`./cases.test.ts`) runs, and where it reads
 * them: the spec files, Markdown, the principle files `docs/principles/*.md`
 * and the tag specs `docs/tags/*.md`. A case there is a fenced block whose
 * info string is `yaml case`, under the statement it checks:
 *
 * ````markdown
 * ### point.attribute-order: `x`, `y` and `z` come first, then `coords` or `xs`, then the content
 *
 * ```yaml case
 * name: x overrides the content's first coordinate
 * doenetML: <point name="P" x="3">(5,6)</point>
 * expect: { shows: "(3,6)" }
 * ```
 * ````
 *
 * The case checks the statement whose heading is the nearest above it
 * (`### point.attribute-order: …`, `### INTERACTION-1.4: …`): its id is
 * the case's first, so the YAML doesn't repeat it. `principle`, if given,
 * names more ids the case checks too. A case under no statement heading
 * (before the first, or after a heading that isn't one, such as a `##`
 * heading that groups statements and carries no id) is an error.
 *
 * The YAML is read as YAML 1.2 (`yaml`). The format is described in
 * `docs/principles/README.md` ("Cases"), and the tag specs' use of it in
 * `docs/tags/README.md`.
 */
import fs from "node:fs";
import path from "node:path";
import { parse as parseYaml } from "yaml";
import type { CoreName } from "../utils/headless-cores";
import {
    closesFence,
    fenceOpening,
    headingRegex,
    principlesDocsDir,
    tagHeadingRegex,
    tagSpecFiles,
    tagsDocsDir,
} from "./docHeadings";
import type { PrincipleId } from "./registry";
import {
    BOOLEAN_LIST_FIELDS,
    CHECK_WORK_FIELDS,
    COORDINATE_FIELDS,
    CURVE_HANDLES,
    LEGEND_ENTRY_FIELDS,
    LEGEND_STYLE_FIELDS,
    POINT_LIST_FIELDS,
    RENDERS_FIELDS,
    RENDERS_STYLE_FIELDS,
} from "./graphics";
import { isMarkList } from "./fields";
import { CHECK_WORK_STATES, INPUT_CORRECTNESS } from "./correctness";
import { orbitalsProblems } from "./orbitalDiagrams";
import { statisticsProblems } from "./statisticsTables";
import { TABLE_RENDERS_FIELDS, tableFieldProblems } from "./tables";
import { failsProblem, type NamedFailure } from "./namedFailures";
import { chartFieldsProblems, isChartCheck } from "./charts";
import { isPrefigureCheck, prefigureFieldsProblems } from "./prefigureGraphs";
import { isSpreadsheetCheck, spreadsheetFieldsProblems } from "./spreadsheets";
import { drawnFieldsProblems, splitDrawnFields } from "./drawnFields";
import { boxProblem, type InputBox, type Resize } from "./inputBoxes";
import { splitTextStyle, textStyleProblems } from "./textStyles";

type Level = "error" | "warning" | "info";

export type ExpectedDiagnostic = {
    /** Today's code, a note for the reader: not compared. */
    code?: string;
    level: Level;
    marks: string;
    /** Text the message must quote: what the author wrote. */
    quotes?: string[];
};

/** An accessibility diagnostic (`doenet-a…`) the case expects: its level
 * as the cores give it, 1 for a component a reader can't use (one with no
 * name) and 2 for an advisory (math in a short description), and the text
 * it marks. Checked only where a case writes `accessibility`. */
export type ExpectedAccessibility = {
    /** Today's code, a note for the reader: not compared. */
    code?: string;
    level: 1 | 2;
    marks: string;
};

/** A check of what a reference is, written where the case's document
 * doesn't have it: in a `<setup>` the runner writes into the source
 * (`./referenceChecks.ts`). Content in a setup isn't drawn, so a reference
 * check has a `value` and no `shows`. */
export type ReferenceCheck = {
    /** The reference, as an author writes it: `$P.x`, `$m.x[3].y`. */
    ref: string;
    /** Where it is written, as a path from the root (`$sec2`, `$r[2]`);
     * the document's end when left out. */
    at?: string;
    /** Its value, exactly: a number, a math (as text, compared as math),
     * a boolean or a text, or a list of them, entry by entry. */
    value: unknown;
};

/** A check of what one drawn component shows. */
export type ShowsOfCheck = {
    /** The component, as a path from the root (`p`, `$sec.p`, `r[2].m`). */
    name: string;
    /** What it shows, as `shows` is written. */
    shows: string;
};

/** A check of what one component drawn in a graph renders: the fields of
 * its description (`./graphics.ts`) the case names, each compared; the
 * others aren't. */
export type RendersCheck = Record<string, unknown>;

export type Expectation = {
    shows?: string;
    showsOf?: ShowsOfCheck[];
    /** By the component's name, a path from the root. */
    renders?: Record<string, RendersCheck>;
    /** Every diagnostic the document reports now; none when left out after
     * the load. A step that leaves it out has the ones its document was
     * loaded with (`expectedDiagnostics`). */
    diagnostics?: ExpectedDiagnostic[];
    /** Every accessibility diagnostic the document reports now; not
     * checked when left out. */
    accessibility?: ExpectedAccessibility[];
    references?: ReferenceCheck[];
    /** How many variants the document has, as each core tells a host. */
    numVariants?: number;
    /** All of their names, in order. */
    variantNames?: string[];
    /** The variant loaded, whatever was asked for: its number, from 1, or
     * its name when written as text. */
    variant?: number | string;
};

export type Step = (
    | {
          do: "typeMath" | "editMath";
          name: string;
          value: string;
          /** In a matrix input or a fraction input, whose boxes have no
           * names: the box typed into (`./inputBoxes.ts`). */
          box?: InputBox;
      }
    /** A press of one of a matrix input's size controls. */
    | { do: Resize; name: string }
    | {
          do: "typeText";
          name: string;
          value: string;
          /** In a `<pretzel>`, whose boxes have no names: what the statement
           * beside the box typed into shows. */
          beside?: string;
      }
    | { do: "editText"; name: string; value: string }
    | { do: "setBoolean"; name: string; value: boolean }
    /** A reader typing `value` into the cell at `cell` (`B3`) of the
     * spreadsheet `name`, and leaving it; an empty `value` clears it. The
     * cell may be one a `<cell>` is written at or a place none fills. */
    | { do: "typeCell"; name: string; cell: string; value: string }
    | {
          do: "choose";
          name: string;
          /** The choices chosen by their text as shown: one, or a list. */
          text?: string | string[];
          /** The choices chosen by their place as shown, from 1: one, or a
           * list. */
          index?: number | number[];
      }
    /** A slider's handle moved to `to` and let go: a number, or, for a
     * slider of texts, the text. */
    | { do: "slide"; name: string; to: number | string }
    | { do: "click"; name: string }
    /** A reader focusing an object drawn in a graph, by pressing on it or
     * with the keyboard: the focus alone, not the click a press let go is. */
    | { do: "focus"; name: string }
    /** A reader opening, or closing, a solution, a hint or a collapsible
     * division: the action its renderer sends for a click on its
     * heading. */
    | { do: "open"; name: string }
    | { do: "close"; name: string }
    /** A press of the button, among a `<paginator>`'s controls, that leads
     * to page `to`, from 1. */
    | { do: "turnPage"; name: string; to: number }
    | { do: "submit"; name: string }
    | {
          do: "drag";
          name: string;
          to: number[] | number[][];
          /** For a vector, the part dragged: its `head` (the default) or
           * its `tail` alone, to `to`, `[x, y]`, or the `whole` vector,
           * until its tail and head are `to`, `[[x1, y1], [x2, y2]]`. For
           * a polygon (a triangle, a rectangle, a regular polygon), a
           * polyline or a line segment, a number, from 1: that vertex or
           * endpoint alone, to `to`, `[x, y]`; without one, the whole
           * shape. For a curve through points, always needed: a number is
           * the point of that number it goes through, dragged to `to`, and
           * a pair, `[2, 1]`, is a control of that point, on the side toward
           * the previous point (1) or the next (2), whose handle is dragged
           * until its control vector is `to`. For a cobweb, always the
           * number of its last vertex, the one drawn with a handle. */
          part?: DragPart | number | [number, number];
          /** For a point, the places one drag passes through, in order,
           * before it is let go at `to`: `[[x1, y1], [x2, y2], …]`. */
          path?: number[][];
      }
    | {
          do: "navigate";
          name: string;
          /** The graph's bounds once a reader has panned or zoomed it,
           * `[xMin, xMax, yMin, yMax]`. */
          to: [number, number, number, number];
      }
    /** Time passing, `ms` milliseconds by the core's own clock: each
     * running animation takes the steps due in it. */
    | { do: "wait"; ms: number }
    /** A reader's style overrides changed by the host, as a viewer is
     * given new ones: `null` clears them. */
    | { do: "setStyleOverrides"; styleOverrides: CaseStyleOverrides | null }
    | { do: "reload" }
    | { do: "load"; doenetML?: string; variant?: number }
) & { expect: Expectation };

/** The parts of a vector a reader drags: a handle at its head or its tail,
 * or the arrow, which drags the whole vector. */
export const DRAG_PARTS = ["head", "tail", "whole"] as const;
export type DragPart = (typeof DRAG_PARTS)[number];

/** A core's known failure of a case: `ref` the issue that tracks it,
 * `reason` one line on how it fails, and `fails` what fails, as substrings
 * of the failure lines (`./namedFailures.ts`). */
export type ExpectedFailure = NamedFailure;

export type Case = {
    /** The ids it checks: its statement's first, then those its
     * `principle` names. */
    principle: PrincipleId[];
    name: string;
    doenetML: string;
    variants?: number[];
    /** The host's flags, as a viewer takes them (`maxNumAttempts`,
     * `showCorrectness`): each core is created with them, at the load and
     * at every `reload` and `load` step. */
    flags?: Record<string, CaseFlag>;
    /** A reader's style overrides, as a host gives them to the viewer
     * (`styleOverrides`): each core is created with them, at the load and
     * at every `reload` and `load` step, as they are then (a
     * `setStyleOverrides` step changes them). */
    styleOverrides?: CaseStyleOverrides;
    /** The host's language (`locale`), a BCP 47 tag, as a page gives it to
     * the viewer: each core is created with it and with its translations,
     * at the load and at every `reload` and `load` step. A `lang` the
     * document writes comes before it. */
    locale?: string;
    expect: Expectation;
    steps?: Step[];
    expectedFailures?: Partial<Record<CoreName, ExpectedFailure>>;
};

/** A file of cases: its name as the runner reports it
 * (`principles/interaction.md`, `tags/point.md`) and its cases. */
export type CaseFile = { file: string; cases: Case[] };

/** A flag's value, as YAML writes it: a number (`.inf` and `-.inf` for the
 * infinities), a text, a boolean, or `null`. */
export type CaseFlag = number | string | boolean | null;

/** A reader's style overrides, as YAML writes them: a palette's name, and
 * by style number (`1`, from 0) the values a style takes, each a number, a
 * text or a boolean (`{ markerColor: purple }`, `{ markerFilled: false }`).
 * The shape `ReaderStyleOverrides` (`@doenet/utils`) has, with what the core
 * ignores (an unknown palette or key) left to the core. */
export type CaseStyleOverrides = {
    palette?: string;
    styles?: Record<string, Record<string, number | string | boolean>>;
};

/** The info string of a fenced case in a spec file. */
export const CASE_FENCE_INFO = "yaml case";

const CASE_KEYS = new Set([
    "principle",
    "name",
    "doenetML",
    "variants",
    "flags",
    "styleOverrides",
    "locale",
    "expect",
    "steps",
    "expectedFailures",
]);
const EXPECT_KEYS = new Set([
    "shows",
    "showsOf",
    "renders",
    "diagnostics",
    "accessibility",
    "references",
    "numVariants",
    "variantNames",
    "variant",
]);
const DIAGNOSTIC_KEYS = new Set(["level", "marks", "quotes", "code"]);
const ACCESSIBILITY_KEYS = new Set(["level", "marks", "code"]);
const REFERENCE_KEYS = new Set(["ref", "at", "value"]);
const CORE_NAMES = new Set(["js", "cells"]);
const EXPECTED_FAILURE_KEYS = new Set(["ref", "reason", "fails"]);
const SHOWS_OF_KEYS = new Set(["name", "shows"]);

/** Each `«≠name»` whose `«name»` the case doesn't write before it, in the
 * order the checks are made: after the load, then after each step; in each,
 * `shows`, then `showsOf` in order. */
function differsProblems(expectations: [string, any][]): string[] {
    const problems: string[] = [];
    const written = new Set<string>();
    for (const [where, e] of expectations) {
        const texts = [
            e?.shows,
            ...(Array.isArray(e?.showsOf) ? e.showsOf : []).map(
                (s: any) => s?.shows,
            ),
        ].filter((t): t is string => typeof t === "string");
        // Whitespace aside, roughly as the runner reads a check
        // (`canonicalShows`, which keeps a no-break space): enough to find
        // the names written.
        for (const text of texts.map((t) => t.replace(/\s+/g, ""))) {
            for (const [, differs, name] of text.matchAll(/«(≠?)(\w+)»/gu)) {
                if (!differs) written.add(name);
                else if (!written.has(name)) {
                    problems.push(
                        `${where}: «≠${name}» names «${name}», which nothing before it binds`,
                    );
                }
            }
        }
    }
    return problems;
}

/** What is wrong with an expectation's checks of the document's variants. */
function variantsProblems(e: any, where: string): string[] {
    const isCount = (v: unknown) => Number.isInteger(v) && (v as number) >= 1;
    const isName = (v: unknown) => typeof v === "string" && v !== "";
    const { numVariants, variantNames, variant } = e;
    const problems: string[] = [];
    if (numVariants !== undefined && !isCount(numVariants)) {
        problems.push(`${where}: numVariants is not a whole number from 1`);
    }
    if (
        variantNames !== undefined &&
        !(
            Array.isArray(variantNames) &&
            variantNames.length > 0 &&
            variantNames.every(isName)
        )
    ) {
        problems.push(`${where}: variantNames is not a list of names`);
    }
    if (variant !== undefined && !isCount(variant) && !isName(variant)) {
        problems.push(
            `${where}: variant is not a whole number from 1 or a name`,
        );
    }
    return problems;
}

/** The diagnostics each step expects, in order: the ones it writes, or, as
 * every diagnostic is there at load and stays (DIAGNOSTICS-2.9), the ones
 * its document was loaded with. A `load` step loads the document again: as
 * the case writes it, with the case's own diagnostics, or an edit of it
 * (`doenetML`), with none, where the step doesn't write them. */
export function expectedDiagnostics(
    c: Pick<Case, "expect" | "steps">,
): ExpectedDiagnostic[][] {
    const atLoad = c.expect?.diagnostics ?? [];
    let loadedWith = atLoad;
    return (c.steps ?? []).map((step) => {
        const written = step.expect?.diagnostics;
        if (step.do === "load") {
            loadedWith = written ?? (step.doenetML === undefined ? atLoad : []);
        }
        return written ?? loadedWith;
    });
}

/** The levels and the text marked of a list of diagnostics, in one order,
 * to compare two lists by. */
function diagnosticsKey(list: any[]): string {
    return JSON.stringify(
        list.map((d) => JSON.stringify([d?.level, d?.marks])).sort(),
    );
}

/** Each step whose diagnostics aren't the ones its document was loaded with:
 * no step adds or removes one (DIAGNOSTICS-2.9). */
function comingAndGoingProblems(c: any): string[] {
    const problems: string[] = [];
    const steps = (Array.isArray(c.steps) ? c.steps : []).filter(isMapping);
    const lists = [c.expect, ...steps.map((s: any) => s.expect)].map(
        (e: any) => e?.diagnostics,
    );
    if (lists.some((l) => l !== undefined && !Array.isArray(l))) {
        return ["diagnostics is not a list"];
    }
    let loadedWith = lists[0] ?? [];
    for (const [i, expected] of expectedDiagnostics({
        expect: c.expect,
        steps,
    } as Pick<Case, "expect" | "steps">).entries()) {
        if (steps[i].do === "load") loadedWith = expected;
        else if (diagnosticsKey(expected) !== diagnosticsKey(loadedWith)) {
            problems.push(
                `step ${i + 1} (${steps[i].do}): its diagnostics aren't the ones the document was loaded with: every diagnostic is there at load and stays (DIAGNOSTICS-2.9), so write them after the load and leave them out of the steps`,
            );
        }
    }
    return problems;
}

/** What is wrong with a case's form, as sentences; none when it is
 * well formed. */
export function caseProblems(c: any): string[] {
    const problems: string[] = [];
    if (typeof c !== "object" || c === null || Array.isArray(c)) {
        return ["a case is a mapping"];
    }
    for (const key of Object.keys(c)) {
        if (!CASE_KEYS.has(key)) problems.push(`unknown key "${key}"`);
    }
    if (typeof c.name !== "string" || c.name === "") {
        problems.push("no name");
    }
    if (typeof c.doenetML !== "string") problems.push("no doenetML");
    if (
        c.principle !== undefined &&
        typeof c.principle !== "string" &&
        !(
            Array.isArray(c.principle) &&
            c.principle.every((id: unknown) => typeof id === "string")
        )
    ) {
        problems.push("principle is not an id or a list of ids");
    }
    if (c.expectedFailures !== undefined) {
        problems.push(...expectedFailuresProblems(c.expectedFailures));
    }
    if (c.flags !== undefined) {
        if (!isMapping(c.flags)) {
            problems.push("flags is not a mapping from flags to values");
        } else {
            for (const [flag, value] of Object.entries(c.flags)) {
                if (
                    value !== null &&
                    !["number", "string", "boolean"].includes(typeof value)
                ) {
                    problems.push(
                        `flags.${flag} is not a number, a text, a boolean or null`,
                    );
                }
            }
        }
    }
    if (c.styleOverrides !== undefined) {
        problems.push(
            ...styleOverridesProblems(c.styleOverrides, "styleOverrides"),
        );
    }
    if (
        c.locale !== undefined &&
        (typeof c.locale !== "string" || !isLanguageTag(c.locale))
    ) {
        problems.push("locale is not a language tag");
    }
    const expectations: [string, any][] = [["expect", c.expect]];
    if (c.steps !== undefined && !Array.isArray(c.steps)) {
        problems.push("steps is not a list");
    }
    for (const [i, step] of (Array.isArray(c.steps) ? c.steps : []).entries()) {
        if (typeof step?.do !== "string") {
            problems.push(`step ${i + 1} has no "do"`);
        }
        if (step?.do === "navigate") {
            problems.push(...navigateProblems(step, i));
        }
        if (
            step?.do === "focus" &&
            (typeof step.name !== "string" || step.name === "")
        ) {
            problems.push(`step ${i + 1} (focus) names no object`);
        }
        if (
            step?.do === "turnPage" &&
            !(Number.isInteger(step.to) && step.to >= 1)
        ) {
            problems.push(
                `step ${i + 1} (turnPage): to is not a page's number`,
            );
        }
        if (step?.do === "typeCell") {
            problems.push(...typeCellProblems(step, i));
        } else if (step?.cell !== undefined) {
            problems.push(`step ${i + 1}: only a typeCell step has a cell`);
        }
        if (step?.box !== undefined) {
            const problem =
                step.do === "typeMath" || step.do === "editMath"
                    ? boxProblem(step.box)
                    : "only a typeMath or an editMath step has a box";
            if (problem)
                problems.push(`step ${i + 1} (${step.do}): ${problem}`);
        }
        if (step?.beside !== undefined) {
            if (step.do !== "typeText") {
                problems.push(
                    `step ${i + 1}: only a typeText step has a beside`,
                );
            } else if (typeof step.beside !== "string" || step.beside === "") {
                problems.push(
                    `step ${i + 1} (typeText): beside is not the text of a pretzel's statement (quote a number)`,
                );
            }
        }
        if (step?.do === "choose") {
            problems.push(...chooseProblems(step, i));
        } else if (step?.text !== undefined || step?.index !== undefined) {
            problems.push(
                `step ${i + 1}: only a choose step has a text or an index`,
            );
        }
        if (step?.do === "wait") {
            if (!Number.isFinite(step.ms) || step.ms <= 0) {
                problems.push(
                    `step ${i + 1} (wait): ms is not a number of milliseconds above 0`,
                );
            }
            if (step.name !== undefined) {
                problems.push(
                    `step ${i + 1}: a wait has no name: time passes for the whole document`,
                );
            }
        } else if (step?.ms !== undefined) {
            problems.push(`step ${i + 1}: only a wait has ms`);
        }
        if (step?.do === "setStyleOverrides") {
            if (!("styleOverrides" in step)) {
                problems.push(
                    `step ${i + 1} (setStyleOverrides): no styleOverrides (null clears them)`,
                );
            } else if (step.styleOverrides !== null) {
                problems.push(
                    ...styleOverridesProblems(
                        step.styleOverrides,
                        `step ${i + 1} (setStyleOverrides): styleOverrides`,
                    ),
                );
            }
            if (step.name !== undefined) {
                problems.push(
                    `step ${i + 1}: a setStyleOverrides has no name: the overrides are the whole document's`,
                );
            }
        } else if (step?.styleOverrides !== undefined) {
            problems.push(
                `step ${i + 1}: only a setStyleOverrides has styleOverrides`,
            );
        }
        if (
            step?.do === "slide" &&
            !Number.isFinite(step.to) &&
            typeof step.to !== "string"
        ) {
            problems.push(
                `step ${i + 1} (slide): to is not a number, or a slider's text`,
            );
        }
        if (step?.part !== undefined) {
            if (step.do !== "drag") {
                problems.push(`step ${i + 1}: only a drag has a part`);
            } else if (
                !(DRAG_PARTS as readonly unknown[]).includes(step.part) &&
                !(Number.isInteger(step.part) && step.part >= 1) &&
                !(
                    Array.isArray(step.part) &&
                    step.part.length === 2 &&
                    Number.isInteger(step.part[0]) &&
                    step.part[0] >= 1 &&
                    (step.part[1] === 1 || step.part[1] === 2)
                )
            ) {
                problems.push(
                    `step ${i + 1}: part is not one of ${DRAG_PARTS.join(", ")}, a vertex's number, from 1, or a curve's control, [point, 1 or 2]`,
                );
            }
        }
        if (step?.path !== undefined) {
            if (step.do !== "drag") {
                problems.push(`step ${i + 1}: only a drag has a path`);
            } else if (
                !Array.isArray(step.path) ||
                step.path.length === 0 ||
                step.path.some(
                    (at: unknown) =>
                        !Array.isArray(at) ||
                        at.length !== 2 ||
                        at.some((c) => typeof c !== "number"),
                )
            ) {
                problems.push(
                    `step ${i + 1}: path is not a list of places, [[x1, y1], [x2, y2], …]`,
                );
            }
        }
        expectations.push([`step ${i + 1}'s expect`, step?.expect]);
    }
    problems.push(...differsProblems(expectations));
    problems.push(...comingAndGoingProblems(c));
    for (const [where, e] of expectations) {
        if (typeof e !== "object" || e === null || Array.isArray(e)) {
            problems.push(`${where} is not a mapping`);
            continue;
        }
        for (const key of Object.keys(e)) {
            if (!EXPECT_KEYS.has(key)) {
                problems.push(`${where}: unknown key "${key}"`);
            }
        }
        if (e.shows !== undefined && typeof e.shows !== "string") {
            // `shows: [graph]` is a YAML list: quote it.
            problems.push(`${where}: shows is not text (quote it)`);
        }
        if (e.references !== undefined) {
            if (!Array.isArray(e.references)) {
                problems.push(`${where}: references is not a list`);
                continue;
            }
            for (const r of e.references) {
                if (typeof r?.ref !== "string") {
                    problems.push(`${where}: a reference check has no ref`);
                    continue;
                }
                for (const key of Object.keys(r)) {
                    if (key === "shows") {
                        problems.push(
                            `${where}: ${r.ref}: a reference check has no shows (it is written in a <setup>, which isn't drawn): check its value, or write the reference in the document and check what it shows with shows or showsOf`,
                        );
                    } else if (!REFERENCE_KEYS.has(key)) {
                        problems.push(
                            `${where}: ${r.ref}: unknown key "${key}"`,
                        );
                    }
                }
                if (r.value === undefined) {
                    problems.push(`${where}: ${r.ref} checks no value`);
                }
            }
        }
        problems.push(...variantsProblems(e, where));
        if (e.renders !== undefined) {
            problems.push(...rendersProblems(e.renders, where));
        }
        if (e.diagnostics !== undefined) {
            problems.push(...diagnosticsProblems(e.diagnostics, where));
        }
        if (e.accessibility !== undefined) {
            problems.push(...accessibilityProblems(e.accessibility, where));
        }
        if (e.showsOf !== undefined) {
            if (!Array.isArray(e.showsOf)) {
                problems.push(`${where}: showsOf is not a list`);
                continue;
            }
            for (const s of e.showsOf) {
                if (typeof s?.name !== "string" || s.name === "") {
                    problems.push(`${where}: a showsOf check has no name`);
                    continue;
                }
                for (const key of Object.keys(s)) {
                    if (!SHOWS_OF_KEYS.has(key)) {
                        problems.push(
                            `${where}: showsOf ${s.name}: unknown key "${key}"`,
                        );
                    }
                }
                if (typeof s.shows !== "string") {
                    problems.push(
                        `${where}: showsOf ${s.name}: shows is not text (quote it)`,
                    );
                }
            }
        }
    }
    return problems;
}

/** What is wrong with a `diagnostics` check: a list of `{ level, marks }`,
 * with an optional `quotes`, a list of texts, and an optional `code`, a note.
 * Any other key would check nothing, so it is refused. */
function diagnosticsProblems(list: unknown, where: string): string[] {
    // `comingAndGoingProblems` says that one is not a list.
    if (!Array.isArray(list)) return [];
    const problems: string[] = [];
    for (const d of list) {
        if (!isMapping(d)) {
            problems.push(`${where}: a diagnostic is not { level, marks }`);
            continue;
        }
        for (const key of Object.keys(d)) {
            if (!DIAGNOSTIC_KEYS.has(key)) {
                problems.push(`${where}: a diagnostic: unknown key "${key}"`);
            }
        }
        if (!["error", "warning", "info"].includes(d.level as string)) {
            problems.push(
                `${where}: a diagnostic's level is not error, warning or info`,
            );
        }
        if (typeof d.marks !== "string") {
            problems.push(`${where}: a diagnostic's marks is not text`);
        }
        if (
            d.quotes !== undefined &&
            !(
                Array.isArray(d.quotes) &&
                d.quotes.every((q) => typeof q === "string")
            )
        ) {
            problems.push(
                `${where}: a diagnostic's quotes is not a list of texts`,
            );
        }
    }
    return problems;
}

/** What is wrong with an `accessibility` check: a list of
 * `{ level, marks }`, the level 1 or 2, with an optional `code`. */
function accessibilityProblems(list: unknown, where: string): string[] {
    if (!Array.isArray(list)) {
        return [`${where}: accessibility is not a list`];
    }
    const problems: string[] = [];
    for (const a of list) {
        if (!isMapping(a)) {
            problems.push(
                `${where}: an accessibility check is not { level, marks }`,
            );
            continue;
        }
        for (const key of Object.keys(a)) {
            if (!ACCESSIBILITY_KEYS.has(key)) {
                problems.push(
                    `${where}: an accessibility check: unknown key "${key}"`,
                );
            }
        }
        if (a.level !== 1 && a.level !== 2) {
            problems.push(
                `${where}: an accessibility check's level is not 1 or 2, as the cores give it`,
            );
        }
        if (typeof a.marks !== "string" || a.marks === "") {
            problems.push(`${where}: an accessibility check has no marks`);
        }
        if (a.code !== undefined && typeof a.code !== "string") {
            problems.push(
                `${where}: an accessibility check's code is not text`,
            );
        }
    }
    return problems;
}

/** What is wrong with the `navigate` step `step`, the `i`-th (from 0): it
 * names a graph and the bounds it is panned or zoomed to, `to`, four
 * finite numbers, `[xMin, xMax, yMin, yMax]`, as a renderer sends them. */
function navigateProblems(step: any, i: number): string[] {
    const where = `step ${i + 1} (navigate)`;
    const problems: string[] = [];
    if (typeof step.name !== "string" || step.name === "") {
        problems.push(`${where} has no name`);
    }
    if (!(
        Array.isArray(step.to) &&
        step.to.length === 4 &&
        step.to.every(
            (n: unknown) => typeof n === "number" && Number.isFinite(n),
        )
    )) {
        problems.push(
            `${where}: to is not four finite numbers, [xMin, xMax, yMin, yMax]`,
        );
    }
    return problems;
}

/** What is wrong with a `renders` check's `entries`, a legend's, each the
 * end of a sentence: a list of mappings of an entry's fields, each `style`
 * a mapping of a swatch's style fields. */
function entriesProblems(value: unknown): string[] {
    if (!Array.isArray(value)) return [" is not a list"];
    const problems: string[] = [];
    for (const [i, entry] of value.entries()) {
        const at = ` entry ${i + 1}`;
        if (!isMapping(entry)) {
            problems.push(`${at} is not a mapping`);
            continue;
        }
        for (const [key, v] of Object.entries(entry)) {
            if (!LEGEND_ENTRY_FIELDS.has(key)) {
                problems.push(`${at}: unknown field "${key}"`);
            } else if (key === "style") {
                if (!isMapping(v)) {
                    problems.push(`${at}: style is not a mapping`);
                    continue;
                }
                for (const k of Object.keys(v)) {
                    if (!LEGEND_STYLE_FIELDS.has(k)) {
                        problems.push(`${at}: unknown style field "${k}"`);
                    }
                }
            }
        }
    }
    return problems;
}

/** A cell's address as a reader sees it: column letters, then a row
 * number from 1 (`B3`, `AA12`). */
export const CELL_ADDRESS = /^[A-Z]+[1-9][0-9]*$/;

/** What is wrong with a `typeCell` step, `i` its place among the steps. */
function typeCellProblems(step: any, i: number): string[] {
    const problems: string[] = [];
    const where = `step ${i + 1} (typeCell)`;
    if (typeof step.name !== "string") {
        problems.push(`${where} names no spreadsheet`);
    }
    if (typeof step.cell !== "string" || !CELL_ADDRESS.test(step.cell)) {
        problems.push(
            `${where}: cell is not a cell's address, column letters then a row from 1 (B3)`,
        );
    }
    if (typeof step.value !== "string") {
        problems.push(
            `${where}: value is not text (quote it; "" clears the cell)`,
        );
    }
    return problems;
}

/** What is wrong with the `choose` step `step`, the `i`-th (from 0): it
 * chooses by `text` or by `index`, not both, each one value or a list of
 * them, texts or whole numbers from 1. */
function chooseProblems(step: any, i: number): string[] {
    const where = `step ${i + 1} (choose)`;
    if (typeof step.name !== "string" || step.name === "") {
        return [`${where} has no name`];
    }
    const byText = step.text !== undefined;
    const byIndex = step.index !== undefined;
    if (byText === byIndex) {
        return [`${where} chooses by text or by index: give one of them`];
    }
    const given: unknown[] = [step.text ?? step.index].flat();
    if (
        byText
            ? !given.every((t) => typeof t === "string")
            : !given.every(
                  (n) => typeof n === "number" && Number.isInteger(n) && n >= 1,
              )
    ) {
        return [
            byText
                ? `${where}: text is not a text or a list of texts (quote a number)`
                : `${where}: index is not a whole number from 1, or a list of them`,
        ];
    }
    return [];
}

/**
 * A docs example's expectation: what a docs page says its example shows,
 * in the case format without `doenetML` and `name`, which come from the
 * example. It is written in a fence whose info string is `yaml expect`
 * (`DOCS_EXPECTATION_FENCE_INFO`), right after its example, and read by the
 * docs-example runner (`../docsExamples/docsExamples.ts`).
 */
export type DocsExpectation = Pick<Case, "expect" | "steps" | "variants">;

/** The info string of a docs example's expectation. */
export const DOCS_EXPECTATION_FENCE_INFO = "yaml expect";

/** Why a key a case has isn't in a docs expectation. */
const NOT_IN_DOCS_EXPECTATIONS: Record<string, string> = {
    doenetML: "the document is the example's",
    name: "an expectation is named by its example",
    principle:
        "the docs are independent of the spec files and don't cite their ids",
    flags: "an example is shown with the viewer's flags as they are",
    styleOverrides:
        "an example is shown as an author sees it, with no reader's style overrides",
    locale: "an example is shown with no host's language",
    expectedFailures:
        "a core's known failures are listed in the docs-example runner (knownFailures/expectations.ts), not on the page",
};

/** What is wrong with a docs expectation's form, as sentences; none when
 * it is well formed. It is checked as a case is (`caseProblems`), with no
 * `doenetML`, `name`, `principle` or `expectedFailures`. */
export function docsExpectationProblems(e: any): string[] {
    if (!isMapping(e)) return ["an expectation is a mapping"];
    const problems: string[] = [];
    for (const [key, why] of Object.entries(NOT_IN_DOCS_EXPECTATIONS)) {
        if (key in e) problems.push(`no "${key}" in an expectation: ${why}`);
    }
    const rest = Object.fromEntries(
        Object.entries(e).filter(([key]) => !(key in NOT_IN_DOCS_EXPECTATIONS)),
    );
    problems.push(
        ...caseProblems({ ...rest, name: "expectation", doenetML: "" }),
    );
    return problems;
}

/** What is wrong with a case's `expectedFailures`, as sentences: each is
 * under a core's name, with `ref` and `reason` text and `fails` a non-empty
 * list of non-empty strings. */
function expectedFailuresProblems(expectedFailures: unknown): string[] {
    if (!isMapping(expectedFailures)) {
        return ["expectedFailures is not a mapping from cores to failures"];
    }
    const problems: string[] = [];
    for (const [core, failure] of Object.entries(expectedFailures)) {
        const where = `expectedFailures.${core}`;
        if (!CORE_NAMES.has(core)) {
            problems.push(`${where}: unknown core "${core}"`);
            continue;
        }
        if (!isMapping(failure)) {
            problems.push(`${where} is not a mapping`);
            continue;
        }
        for (const key of Object.keys(failure)) {
            if (!EXPECTED_FAILURE_KEYS.has(key)) {
                problems.push(`${where}: unknown key "${key}"`);
            }
        }
        for (const key of ["ref", "reason"]) {
            if (typeof failure[key] !== "string" || failure[key] === "") {
                problems.push(`${where}: no ${key}`);
            }
        }
        const form = failsProblem(failure.fails);
        if (form) problems.push(`${where}: ${form}`);
    }
    return problems;
}

/** Whether `tag` is a well-formed BCP 47 language tag (`es`, `hi-IN`). */
function isLanguageTag(tag: string): boolean {
    try {
        return Intl.getCanonicalLocales(tag).length === 1;
    } catch {
        return false;
    }
}

/** What is wrong with a reader's style overrides (`CaseStyleOverrides`),
 * `where` they are written, as sentences. */
function styleOverridesProblems(value: unknown, where: string): string[] {
    if (!isMapping(value)) {
        return [`${where} is not a mapping with a palette or styles`];
    }
    const problems: string[] = [];
    for (const key of Object.keys(value)) {
        if (key !== "palette" && key !== "styles") {
            problems.push(`${where}: unknown key "${key}"`);
        }
    }
    if (value.palette !== undefined && typeof value.palette !== "string") {
        problems.push(`${where}: palette is not a palette's name`);
    }
    if (value.styles !== undefined) {
        if (!isMapping(value.styles)) {
            problems.push(
                `${where}: styles is not a mapping from style numbers to values`,
            );
        } else {
            for (const [number, values] of Object.entries(value.styles)) {
                if (!/^(0|[1-9][0-9]*)$/.test(number)) {
                    problems.push(
                        `${where}: styles: "${number}" is not a style number`,
                    );
                }
                if (!isMapping(values)) {
                    problems.push(
                        `${where}: styles.${number} is not a mapping from style keys to values`,
                    );
                    continue;
                }
                for (const [key, v] of Object.entries(values)) {
                    if (
                        typeof v !== "number" &&
                        typeof v !== "string" &&
                        typeof v !== "boolean"
                    ) {
                        problems.push(
                            `${where}: styles.${number}.${key} is not a number, a text or a boolean`,
                        );
                    }
                }
            }
        }
    }
    return problems;
}

function isMapping(x: unknown): x is Record<string, unknown> {
    return typeof x === "object" && x !== null && !Array.isArray(x);
}

/** What is wrong with a `renders` check's `checkWork`, each the end of a
 * sentence: it is `null` (no button) or a mapping of its fields. */
function checkWorkProblems(value: unknown): string[] {
    if (value === null) return [];
    if (!isMapping(value)) return [" is not a mapping or null"];
    const problems: string[] = [];
    for (const [key, v] of Object.entries(value)) {
        if (!CHECK_WORK_FIELDS.has(key)) {
            problems.push(`: unknown field "${key}"`);
        } else if (
            key === "state" &&
            !(typeof v === "string" && CHECK_WORK_STATES.has(v))
        ) {
            problems.push(
                `.state is not one of ${[...CHECK_WORK_STATES].join(", ")}`,
            );
        } else if (key === "percent" && typeof v !== "number") {
            problems.push(".percent is not a number");
        } else if (key === "label" && typeof v !== "string") {
            problems.push(".label is not a text");
        } else if (key === "disabled" && typeof v !== "boolean") {
            problems.push(".disabled is not a boolean");
        }
    }
    return problems;
}

/** What is wrong with a `renders` check's form, as sentences. */
function rendersProblems(renders: unknown, where: string): string[] {
    if (!isMapping(renders)) {
        return [`${where}: renders is not a mapping from names to fields`];
    }
    const problems: string[] = [];
    for (const [name, checked] of Object.entries(renders)) {
        if (!isMapping(checked)) {
            problems.push(`${where}: renders ${name} is not a mapping`);
            continue;
        }
        // The fields read on their own (`./drawnFields.ts`), and a text's
        // colors (`./textStyles.ts`), apart from the rest.
        const { drawn, rest } = splitDrawnFields(checked);
        const { textStyle, rest: fields } = splitTextStyle(rest);
        problems.push(
            ...drawnFieldsProblems(drawn ?? {}).map(
                (p) => `${where}: renders ${name}: ${p}`,
            ),
        );
        problems.push(
            ...textStyleProblems(textStyle ?? {}).map(
                (p) => `${where}: renders ${name}: ${p}`,
            ),
        );
        // A spreadsheet's fields (`./spreadsheets.ts`).
        if (isSpreadsheetCheck(fields)) {
            problems.push(
                ...spreadsheetFieldsProblems(fields).map(
                    (p) => `${where}: renders ${name}: ${p}`,
                ),
            );
            continue;
        }
        // A chart's fields (`./charts.ts`).
        if (isChartCheck(fields)) {
            problems.push(
                ...chartFieldsProblems(fields).map(
                    (p) => `${where}: renders ${name}: ${p}`,
                ),
            );
            continue;
        }
        // The fields of a graph PreFigure draws (`./prefigureGraphs.ts`).
        if (isPrefigureCheck(fields)) {
            problems.push(
                ...prefigureFieldsProblems(fields).map(
                    (p) => `${where}: renders ${name}: ${p}`,
                ),
            );
            continue;
        }
        for (const [field, value] of Object.entries(fields)) {
            if (field === "statistics") {
                problems.push(
                    ...statisticsProblems(value).map(
                        (p) => `${where}: renders ${name}: ${p}`,
                    ),
                );
            } else if (field === "orbitals") {
                problems.push(
                    ...orbitalsProblems(value).map(
                        (p) => `${where}: renders ${name}: ${p}`,
                    ),
                );
            } else if (
                !RENDERS_FIELDS.has(field) &&
                !TABLE_RENDERS_FIELDS.has(field)
            ) {
                problems.push(
                    `${where}: renders ${name}: unknown field "${field}"`,
                );
            } else if (
                TABLE_RENDERS_FIELDS.has(field) &&
                !RENDERS_FIELDS.has(field)
            ) {
                problems.push(
                    ...tableFieldProblems(field, value).map(
                        (p) => `${where}: renders ${name}: ${p}`,
                    ),
                );
            } else if (field === "style") {
                if (!isMapping(value)) {
                    problems.push(
                        `${where}: renders ${name}: style is not a mapping`,
                    );
                    continue;
                }
                for (const key of Object.keys(value)) {
                    if (!RENDERS_STYLE_FIELDS.has(key)) {
                        problems.push(
                            `${where}: renders ${name}: unknown style field "${key}"`,
                        );
                    }
                }
            } else if (
                COORDINATE_FIELDS.has(field) &&
                !(
                    Array.isArray(value) &&
                    value.every((c) => typeof c === "number" || c === null)
                )
            ) {
                problems.push(
                    `${where}: renders ${name}: ${field} is not a list of numbers`,
                );
            } else if (
                POINT_LIST_FIELDS.has(field) &&
                !(
                    Array.isArray(value) &&
                    value.every(
                        (p) =>
                            Array.isArray(p) &&
                            p.every((c) => typeof c === "number" || c === null),
                    )
                )
            ) {
                problems.push(
                    `${where}: renders ${name}: ${field} is not a list of points, each a list of numbers`,
                );
            } else if (field === "entries") {
                problems.push(
                    ...entriesProblems(value).map(
                        (p) => `${where}: renders ${name}: entries${p}`,
                    ),
                );
            } else if (
                field === "grid" &&
                !(
                    typeof value === "string" ||
                    (Array.isArray(value) &&
                        value.length === 2 &&
                        value.every((n) => typeof n === "number"))
                )
            ) {
                problems.push(
                    `${where}: renders ${name}: grid is not a text or two numbers`,
                );
            } else if (field === "checkWork") {
                problems.push(
                    ...checkWorkProblems(value).map(
                        (p) => `${where}: renders ${name}: checkWork${p}`,
                    ),
                );
            } else if (
                field === "correctness" &&
                !(typeof value === "string" && INPUT_CORRECTNESS.has(value))
            ) {
                problems.push(
                    `${where}: renders ${name}: correctness is not one of ${[...INPUT_CORRECTNESS].join(", ")}`,
                );
            } else if (field === "expanded" && typeof value !== "boolean") {
                problems.push(
                    `${where}: renders ${name}: expanded is not a boolean`,
                );
            } else if (
                (field === "width" ||
                    field === "height" ||
                    field === "minWidth") &&
                // `null`: a tabular drawn with no size written (`./tables.ts`).
                !(field !== "minWidth" && value === null) &&
                !(
                    typeof value === "string" &&
                    /^\d+(\.\d+)?(px|%|em)$/.test(value)
                )
            ) {
                problems.push(
                    `${where}: renders ${name}: ${field} is not a CSS length in px, % or em, such as "300px", "50%" or "10em"`,
                );
            } else if (
                field === "arc" &&
                value !== null &&
                !(
                    Array.isArray(value) &&
                    value.length === 2 &&
                    value.every((d) => typeof d === "number")
                )
            ) {
                problems.push(
                    `${where}: renders ${name}: arc is not the directions of two sides, in degrees, or null (not drawn)`,
                );
            } else if (
                field === "extent" &&
                value !== null &&
                !(
                    Array.isArray(value) &&
                    value.length === 2 &&
                    value.every((c) => typeof c === "number" || c === null)
                )
            ) {
                problems.push(
                    `${where}: renders ${name}: extent is not two numbers (null for an end at the graph's edge), or null (drawn over no x range within the graph)`,
                );
            } else if (
                field === "passesThrough" &&
                !(
                    Array.isArray(value) &&
                    value.every(
                        (p) =>
                            Array.isArray(p) &&
                            p.length === 2 &&
                            typeof p[0] === "number" &&
                            (typeof p[1] === "number" || p[1] === null),
                    )
                )
            ) {
                problems.push(
                    `${where}: renders ${name}: passesThrough is not a list of points [x, y] (y null where it isn't drawn)`,
                );
            } else if (field === "marks" && !isMarkList(value)) {
                problems.push(
                    `${where}: renders ${name}: marks is not a list of marks [x, y, mark] (a slope, upright, a vector [u, v], or null for none drawn)`,
                );
            } else if (
                field === "handles" &&
                !(
                    Array.isArray(value) &&
                    value.every((h) =>
                        (CURVE_HANDLES as readonly unknown[]).includes(h),
                    )
                )
            ) {
                problems.push(
                    `${where}: renders ${name}: handles is not a list of ${CURVE_HANDLES.join(", ")}, one per point the curve goes through`,
                );
            } else if (
                field === "radius" &&
                !(typeof value === "number" || value === null)
            ) {
                problems.push(
                    `${where}: renders ${name}: radius is not a number`,
                );
            } else if (
                BOOLEAN_LIST_FIELDS.has(field) &&
                !(
                    Array.isArray(value) &&
                    value.every((b) => typeof b === "boolean")
                )
            ) {
                problems.push(
                    `${where}: renders ${name}: ${field} is not a list of booleans`,
                );
            }
        }
    }
    return problems;
}

/**
 * The cases of a spec file's Markdown, each with the id of the statement
 * it sits under first among its `principle`. Throws, naming the line, on a
 * case under no statement, a case that isn't valid YAML, or one that isn't
 * well formed (`caseProblems`).
 */
export function casesFromMarkdown(markdown: string, doc: string): Case[] {
    const lines = markdown.split("\n");
    const cases: Case[] = [];
    let statement: string | undefined;
    let i = 0;
    while (i < lines.length) {
        const line = lines[i];
        const fence = fenceOpening(line);
        if (fence) {
            const { marker, info } = fence;
            const start = i;
            const body: string[] = [];
            i++;
            while (i < lines.length && !closesFence(lines[i], marker)) {
                body.push(lines[i]);
                i++;
            }
            i++;
            const where = `${doc}:${start + 1}`;
            if (info !== CASE_FENCE_INFO) {
                // a fence that was meant as a case but is mistyped would
                // otherwise be skipped with no word
                if (/\bcases?\b/i.test(info)) {
                    throw Error(
                        `${where}: a fence "${info}" that isn't a case; a case's fence is \`${CASE_FENCE_INFO}\``,
                    );
                }
                continue;
            }
            if (!statement) {
                throw Error(
                    `${where}: a case under no statement heading ("### id: statement")`,
                );
            }
            let c: any;
            try {
                c = parseYaml(body.join("\n"));
            } catch (e) {
                throw Error(`${where}: the case isn't valid YAML: ${e}`);
            }
            const problems = caseProblems(c);
            if (problems.length > 0) {
                throw Error(`${where}: ${problems.join("; ")}`);
            }
            const more =
                c.principle === undefined
                    ? []
                    : Array.isArray(c.principle)
                      ? c.principle
                      : [c.principle];
            c.principle = [statement, ...more].filter(
                (id, k, all) => all.indexOf(id) === k,
            );
            cases.push(c as Case);
            continue;
        }
        if (/^#{1,6}\s/.test(line)) {
            const principleHeading = headingRegex.exec(line);
            const tagHeading = tagHeadingRegex.exec(line);
            statement = principleHeading
                ? `${principleHeading[1]}-${principleHeading[2]}.${principleHeading[3]}`
                : tagHeading
                  ? `${tagHeading[1]}.${tagHeading[2]}`
                  : undefined;
        }
        i++;
    }
    return cases;
}

/** Every file of cases, in the order the runner runs them: the cases of
 * the principle files, then those of the tag specs (a file with no case is
 * left out). */
export function readCaseFiles(): CaseFile[] {
    const files: CaseFile[] = [];
    const markdown: [string, string, string[]][] = [
        [
            principlesDocsDir,
            "principles",
            fs
                .readdirSync(principlesDocsDir)
                .filter((f) => f.endsWith(".md"))
                .sort(),
        ],
        [tagsDocsDir, "tags", tagSpecFiles()],
    ];
    for (const [dir, label, names] of markdown) {
        for (const name of names) {
            const file = `${label}/${name}`;
            const cases = casesFromMarkdown(
                fs.readFileSync(path.join(dir, name), "utf8"),
                file,
            );
            if (cases.length > 0) files.push({ file, cases });
        }
    }
    return files;
}
