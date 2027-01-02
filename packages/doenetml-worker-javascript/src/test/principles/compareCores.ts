/**
 * Runs a document on both cores as a reader would use it, and gives what
 * differs between them: a tool for finding bugs, not a check of the spec.
 * `compareCoresRun.mjs` runs it on many documents (docs/principles/README.md,
 * "Comparing the cores on many documents").
 *
 * A reader acts on what both cores draw, by kind and place (`mathInput 2`,
 * the second math input drawn), so a document needs no names.
 */
import type {
    HeadlessCore,
    HeadlessFlatDast,
    HeadlessFlatDastElement,
} from "@doenet/utils";
import { CORES, headlessFactory, type CoreName } from "../utils/headless-cores";
import { describe, describeGraph, drawnInGraph } from "./graphics";
import { diagnosticsInSource, type ActualDiagnostic } from "./referenceChecks";
import {
    createCore,
    loadSeed,
    placesChosenIn,
    stepActions,
    takeStep,
    wait,
} from "./runCase";
import { canonicalShows, shows, showsOfElement } from "./shows";
import type { Case, Step } from "./specCases";

/** A document to compare, with the steps to take in it if it gives any: a
 * case of the specs is one. What a step expects isn't read. */
export type ComparedDocument = Pick<Case, "name" | "doenetML"> & {
    steps?: (Partial<Step> & { do: string })[];
    variants?: number[];
    flags?: Case["flags"];
};

export type CompareOptions = {
    /** Act as a reader in everything the document draws, in this many
     * rounds; 0 takes only the document's own steps. */
    rounds: number;
    /** The most steps taken by acting. */
    maxSteps: number;
    seed: number;
    /** Save and reload after the load and each step, and compare each core
     * with itself. */
    reload: boolean;
};

export type Difference = {
    /** What differs: equal groups of two documents are one cause, probably. */
    kind: string;
    group: string;
    /** One line: when, what the JavaScript core has, what the cells core has. */
    line: string;
};

/** What each core draws differs by chance in these: their text, objects and
 * credit are compared with the numbers left out. */
const RANDOM =
    /<(select|selectFromSequence|selectRandomNumbers|selectPrimeNumbers|sample\w+|shuffle|matching|cardSort|parsons)\b|\bshuffle(Order)?\b|animationMode="random"/;

type Element = HeadlessFlatDastElement;
/** Something drawn that a reader can act on. */
type Target = {
    key: string;
    kind: string;
    element: Element;
    /** The ids of what it is drawn in, from the document down. */
    within: number[];
};

const propsOf = (e: Element): Record<string, any> => e.data?.props ?? {};

const BUTTONS = new Set(["updateValue", "callAction", "triggerSet"]);
const DRAGGED = new Set(["point", "vector", "circle", "polygon", "polyline"]);
for (const kind of ["triangle", "rectangle", "regularPolygon", "lineSegment"]) {
    DRAGGED.add(kind);
}
const ACTED_ON = new Set([
    ...["mathInput", "textInput", "booleanInput", "choiceInput", "slider"],
    ...["hint", "solution", "givenAnswer", "division", "paginator"],
    ...["spreadsheet", "answer", "pretzel"],
    ...BUTTONS,
    ...DRAGGED,
]);

/** Everything drawn that a reader can act on, in document order. */
export function targetsIn(flat: HeadlessFlatDast): Target[] {
    const targets: Target[] = [];
    const counts = new Map<string, number>();
    const seen = new Set<number>();
    const walk = (children: HeadlessFlatDast["children"], within: number[]) => {
        for (const child of children) {
            if (typeof child === "string" || seen.has(child.id)) continue;
            seen.add(child.id);
            const element = flat.elements[child.id] as Element | undefined;
            if (element?.type !== "element") continue;
            const props = propsOf(element);
            if (props.hidden === true || element.name === "setup") continue;
            if (ACTED_ON.has(element.name) && canAct(element.name, props)) {
                const n = (counts.get(element.name) ?? 0) + 1;
                counts.set(element.name, n);
                const key = `${element.name} ${n}`;
                targets.push({ key, kind: element.name, element, within });
            }
            walk(element.children ?? [], [...within, element.data.id]);
        }
    };
    walk(flat.children, []);
    return targets;
}

function canAct(kind: string, props: Record<string, any>): boolean {
    if (kind === "division") {
        return props.collapsible === true || props.createSubmitAllButton;
    }
    return !DRAGGED.has(kind) || props.draggable !== false;
}

/** The values a document grades against, in order: what an answer holds, or
 * an award, or a comparison in a `<when>`. Typed in the second round, each
 * in the input of its place, so that many answers get their right value. */
export function valuesGraded(doenetML: string): string[] {
    const values: string[] = [];
    for (const [, tag, held] of doenetML.matchAll(
        /<(award|when|answer)\b[^>]*>([^<]*)(?=<\/\1>)/g,
    )) {
        const graded =
            tag === "when"
                ? [...held.matchAll(/=(.*?)(?=\band\b|\bor\b|$)/gs)].map(
                      (comparison) => comparison[1],
                  )
                : [held];
        for (const value of graded) {
            if (value.trim() && !value.includes("$")) values.push(value.trim());
        }
    }
    return values;
}

/** A number below `n` decided by `seed` and `what`. */
function pick(n: number, seed: number, what: string): number {
    let h = 2166136261 ^ seed;
    for (const c of what) h = Math.imul(h ^ c.charCodeAt(0), 16777619);
    return ((h ^ (h >>> 15)) >>> 0) % n;
}

const TYPED = ["x", "3", "-1", "2x+1", "0", "\\frac{1}{2}", "1,2", ""];

/** What a reader does to `target` in round `round`: a step as a case writes
 * one, for its kind; nothing when there is nothing to do. */
function actionOn(
    { key, kind, element }: Target,
    round: number,
    seed: number,
    graded: string[],
): Record<string, any> | null {
    const props = propsOf(element);
    const nth = Number(key.split(" ")[1]);
    const at = (n: number) => pick(n, seed, `${key} ${round}`);
    const right = round % 2 === 1 && graded.length > 0;
    const place = [at(9) - 4, pick(9, seed, `${round} ${key}`) - 4];
    switch (kind) {
        case "mathInput":
        case "textInput":
            return {
                do: kind === "mathInput" ? "typeMath" : "typeText",
                value: right
                    ? graded[(nth - 1) % graded.length]
                    : TYPED[at(TYPED.length)],
            };
        case "booleanInput":
            return { do: "setBoolean", value: round % 2 === 0 };
        case "choiceInput": {
            // By its text, in an order of its own: each core may shuffle
            // the choices in its own way.
            const texts = ((props.choiceTexts ?? []) as unknown[]).map(String);
            const shown = [...new Set(texts)].sort();
            if (texts.length === 0) return null;
            return shown.length === texts.length
                ? { do: "choose", text: shown[(round + nth) % shown.length] }
                : { do: "choose", index: ((round + nth) % texts.length) + 1 };
        }
        case "slider": {
            const items = props.items as unknown[] | undefined;
            if (props.type === "text") {
                return items?.length
                    ? { do: "slide", to: items[at(items.length)] }
                    : null;
            }
            const [from, to] = [Number(props.from), Number(props.to)];
            const step = Number(props.step) || 1;
            const n = Math.floor((to - from) / step);
            return n > 0
                ? { do: "slide", to: from + step * at(Math.min(n, 1000) + 1) }
                : null;
        }
        case "spreadsheet":
            return { do: "typeCell", cell: "A1", value: String(at(9)) };
        case "paginator":
            return { do: "turnPage", to: round + 2 };
        case "answer":
        case "pretzel":
            return { do: "submit" };
        case "division":
            if (props.createSubmitAllButton) return { do: "submit" };
        // falls through
        case "hint":
        case "solution":
        case "givenAnswer":
            return { do: props.open === true ? "close" : "open" };
        case "point":
        case "circle":
            return { do: "drag", to: place };
        case "vector":
            return { do: "drag", to: place, part: "head" };
    }
    if (BUTTONS.has(kind)) return { do: "click" };
    return { do: "drag", to: place, part: 1 };
}

/** What a step says it does, in a line. */
const said = (step: Record<string, any>, key = step.name ?? "") =>
    [step.do, key, step.value ?? step.to ?? step.index ?? step.text]
        .filter((x) => x !== undefined && x !== "")
        .map((x) => (typeof x === "string" ? x : JSON.stringify(x)))
        .join(" ");

/** What a document holds at one moment, as it is compared. */
type Snapshot = {
    flat: HeadlessFlatDast;
    text: string;
    drawn: { kind: string; fields: Record<string, unknown> }[];
    diagnostics: ActualDiagnostic[];
    credit: string;
};

async function snapshot(
    core: HeadlessCore,
    doenetML: string,
): Promise<Snapshot> {
    const flat = await core.getFlatDast();
    const drawn: Snapshot["drawn"] = [];
    for (const graph of flat.elements) {
        if (graph?.type !== "element" || graph.name !== "graph") continue;
        if (propsOf(graph as Element).hidden === true) continue;
        const g = graph as Element;
        drawn.push({ kind: "graph", fields: describeGraph(propsOf(g)) });
        for (const e of drawnInGraph(flat, g)) {
            const text = () => showsOfElement(flat, e.data.id);
            const fields = describe(e, text, g) as Record<string, unknown>;
            drawn.push({ kind: String(fields.kind), fields });
        }
    }
    const diagnostics = await diagnosticsInSource(core, doenetML, {
        doenetML,
        paths: new Map(),
        toOriginal: (offset) => offset,
        injectedStart: (offset) => offset,
    });
    const answers = core.capabilities.grading ? await core.getAnswers() : [];
    const round = (x: number) => Number(x.toPrecision(6));
    const credit = answers.map(
        (a) =>
            `${round(a.stored.creditAchieved)} (${round(a.creditAchievedIfSubmit)} if submitted, ${a.stored.numSubmissions} made)`,
    );
    if (answers.length > 0) {
        const all = await core.getDocumentCredit();
        credit.push(`document ${round(all.stored.creditAchieved)}`);
    }
    return {
        flat,
        text: shows(flat),
        drawn,
        diagnostics,
        credit: credit.join("; "),
    };
}

/** The pieces of two texts that differ, whitespace aside. */
export function textDifferences(a: string, b: string): [string, string][] {
    if (canonicalShows(a) === canonicalShows(b)) return [];
    let [x, y] = [a.trim().split(/\s+/), b.trim().split(/\s+/)];
    const equal = (s: string, t: string) =>
        canonicalShows(s) === canonicalShows(t);
    let start = 0;
    while (start < x.length && start < y.length && equal(x[start], y[start])) {
        start++;
    }
    [x, y] = [x.slice(start), y.slice(start)];
    while (x.length && y.length && equal(x.at(-1)!, y.at(-1)!)) {
        x.pop();
        y.pop();
    }
    if (x.length * y.length > 4e6) return [[x.join(" "), y.join(" ")]];
    // The longest common subsequence, from the end.
    const width = y.length + 1;
    const longest = new Uint16Array((x.length + 1) * width);
    for (let i = x.length - 1; i >= 0; i--) {
        for (let j = y.length - 1; j >= 0; j--) {
            longest[i * width + j] = equal(x[i], y[j])
                ? longest[(i + 1) * width + j + 1] + 1
                : Math.max(
                      longest[(i + 1) * width + j],
                      longest[i * width + j + 1],
                  );
        }
    }
    const pieces: [string, string][] = [];
    let [i, j] = [0, 0];
    let [was, is]: string[][] = [[], []];
    const close = () => {
        const [s, t] = [was.join(" "), is.join(" ")];
        if (!equal(s, t)) pieces.push([s, t]);
        [was, is] = [[], []];
    };
    while (i < x.length || j < y.length) {
        if (i < x.length && j < y.length && equal(x[i], y[j])) {
            close();
            i++;
            j++;
        } else if (
            j === y.length ||
            (i < x.length &&
                longest[(i + 1) * width + j] >= longest[i * width + j + 1])
        ) {
            was.push(x[i++]);
        } else {
            is.push(y[j++]);
        }
    }
    close();
    return pieces.length ? pieces : [[a, b]];
}

/** Whether two fields of a drawn object are the same: numbers to 1e-6, and
 * heights, a function, at a few places. */
function same(a: unknown, b: unknown): boolean {
    if (typeof a === "number" && typeof b === "number") {
        return (
            Object.is(a, b) ||
            a === b ||
            Math.abs(a - b) <= 1e-6 * Math.max(1, Math.abs(a), Math.abs(b))
        );
    }
    if (typeof a === "function" && typeof b === "function") {
        return [-7.3, -2.1, 0.4, 1, 3.7].every((x) => same(a(x), b(x)));
    }
    // What one core's description can't tell isn't a difference.
    if (a === undefined || b === undefined) return true;
    if (a && b && typeof a === "object" && typeof b === "object") {
        if (Array.isArray(a) && a.length !== (b as unknown[]).length) {
            return false;
        }
        return [...new Set([...Object.keys(a), ...Object.keys(b)])].every((k) =>
            same((a as any)[k], (b as any)[k]),
        );
    }
    return a === b;
}

const brief = (x: unknown, most = 160) => {
    const s =
        typeof x === "string"
            ? JSON.stringify(x)
            : typeof x === "function"
              ? "a function"
              : (JSON.stringify(x) ?? "nothing");
    return s.length > most ? `${s.slice(0, most)}…` : s;
};
/** Text with its numbers and quotes left out, so that two documents with
 * one cause read alike. */
const shape = (s: string) =>
    s
        .replace(/-?\d+(\.\d+)?/g, "#")
        .replace(/`[^`]*`|'[^']*'|"[^"]*"/g, "…")
        .slice(0, 80);
const tagAt = (marks: string) => /^<(\w+)/.exec(marks)?.[1] ?? "content";

/** How `b` differs from `a`, the two named `names`, in groups that start
 * with `prefix`. */
function compareSnapshots(
    a: Snapshot,
    b: Snapshot,
    [nameA, nameB]: [string, string],
    when: string,
    prefix: string,
    random: boolean,
): Difference[] {
    const found: Difference[] = [];
    const add = (kind: string, group: string, was: string, is: string) =>
        found.push({
            kind: prefix + kind,
            group,
            line: `${when}: ${kind}: ${nameA} ${was} | ${nameB} ${is}`,
        });
    // Chance: only what isn't a number can be compared.
    const text = (s: string) => (random ? s.replace(/-?\d+(\.\d+)?/g, "#") : s);
    const loose = random ? " (random document)" : "";
    for (const [was, is] of textDifferences(text(a.text), text(b.text))) {
        // An error box on one side alone is told by its code.
        const boxes = [was, is].map((s) => s.match(/⟦[^⟧]*⟧/g)?.join("") ?? "");
        add(
            `text${loose}`,
            canonicalShows(boxes[0]) !== canonicalShows(boxes[1])
                ? `box ${boxes[0] || "none"} → ${boxes[1] || "none"}`
                : random
                  ? "draws"
                  : `${shape(was)} → ${shape(is)}`,
            brief(was),
            brief(is),
        );
    }
    if (a.drawn.length !== b.drawn.length) {
        const kinds = (s: Snapshot) => s.drawn.map((d) => d.kind).join(", ");
        add(`drawn${loose}`, "other objects", kinds(a), kinds(b));
    } else if (!random) {
        for (const [i, { kind, fields }] of a.drawn.entries()) {
            const other = b.drawn[i];
            for (const field of Object.keys(fields)) {
                if (same(fields[field], other.fields[field])) continue;
                add(
                    "drawn",
                    `${kind}.${field}`,
                    `${kind}.${field} ${brief(fields[field])}`,
                    brief(other.fields[field]),
                );
            }
        }
    }
    if (!random && a.credit !== b.credit) {
        add("credit", "credit", a.credit, b.credit);
    }
    const left = [...b.diagnostics];
    const only: ActualDiagnostic[] = [];
    for (const d of a.diagnostics) {
        const i = left.findIndex(
            (e) => e.level === d.level && e.marks === d.marks,
        );
        if (i === -1) only.push(d);
        else left.splice(i, 1);
    }
    const told = (d: ActualDiagnostic | undefined) =>
        d
            ? `${d.level} ${d.code} at ${brief(d.marks, 90)}: ${d.message.slice(0, 120)}`
            : "none";
    const label = (d: ActualDiagnostic) =>
        `${d.level} ${d.code}${/^cells-/.test(d.code) ? ` ${shape(d.message)}` : ""} at ${tagAt(d.marks)}`;
    for (const d of only) {
        const i = left.findIndex((e) => e.marks === d.marks);
        const [e] = i === -1 ? [] : left.splice(i, 1);
        add(
            "diagnostic",
            `${label(d)} → ${e ? label(e) : "none"}`,
            told(d),
            told(e),
        );
    }
    for (const e of left) {
        add("diagnostic", `none → ${label(e)}`, told(undefined), told(e));
    }
    return found;
}

/** Take `step` (an action on the thing `key` draws) on `core`. */
async function act(
    core: HeadlessCore,
    coreName: CoreName,
    flat: HeadlessFlatDast,
    target: Target,
    step: Record<string, any>,
) {
    const idx = target.element.data.id;
    const kind = target.kind === "division" ? "section" : target.kind;
    const named = { ...step, name: target.key } as any;
    const places =
        step.do === "choose"
            ? placesChosenIn(flat, idx, kind, named)
            : undefined;
    // The cells core takes an action only on what was reached from a name or
    // from what holds it.
    for (const id of target.within) await core.getChildren(id);
    for (const a of stepActions(coreName, named, idx, kind, places)) {
        await core.dispatchAction(a);
    }
}

/** Everything that differs between the cores on `doc`, each difference
 * once, at the first moment it shows. `doing` is told what is about to run,
 * so that whoever watches knows where a core stopped. */
export async function compareDocument(
    doc: ComparedDocument,
    options: CompareOptions,
    doing: (what: string) => void = () => {},
): Promise<{ differences: Difference[]; steps: number }> {
    const found = new Map<string, Difference>();
    let steps = 0;
    for (const variant of doc.variants ?? [undefined]) {
        steps += await compareVariant(doc, variant, options, doing, (ds) => {
            for (const d of ds) {
                const key = `${d.kind} ${d.group}`;
                if (!found.has(key)) found.set(key, d);
            }
        });
    }
    return { differences: [...found.values()], steps };
}

async function compareVariant(
    doc: ComparedDocument,
    variant: number | undefined,
    { rounds, maxSteps, seed, reload }: CompareOptions,
    doing: (what: string) => void,
    report: (ds: Difference[]) => void,
): Promise<number> {
    const { doenetML } = doc;
    const random = RANDOM.test(doenetML);
    const graded = valuesGraded(doenetML);
    const suffix = variant === undefined ? "" : ` (variant ${variant})`;
    const cores = new Map<CoreName, HeadlessCore>();
    const now = new Map<CoreName, Snapshot>();
    const load = async (name: CoreName, savedState?: any) =>
        createCore(
            await headlessFactory(name),
            name,
            {
                doenetML,
                variantIndex: variant,
                flags: doc.flags,
                references: [],
                seed: loadSeed(variant, 1),
                ...(savedState === undefined ? {} : { savedState }),
            },
            undefined,
        );
    /** Run `f` on each core; what one throws and the other doesn't is a
     * difference, and the document is over when either does. */
    const onBoth = async (
        when: string,
        f: (name: CoreName) => Promise<void>,
    ): Promise<boolean> => {
        const thrown: Partial<Record<CoreName, string>> = {};
        for (const name of CORES) {
            doing(`${name}: ${when}`);
            try {
                await f(name);
            } catch (e) {
                thrown[name] = String(e).split("\n")[0];
            }
        }
        const { js, cells } = thrown;
        if (js === undefined && cells === undefined) return true;
        report([
            {
                kind:
                    js && cells
                        ? "both cores throw"
                        : `${js ? "js" : "cells"} throws`,
                group: shape((cells ?? js)!),
                line: `${when}: js ${brief(js ?? "goes on")} | cells ${brief(cells ?? "goes on")}`,
            },
        ]);
        return false;
    };
    const compareNow = async (when: string): Promise<boolean> => {
        const read = await onBoth(when, async (name) => {
            now.set(name, await snapshot(cores.get(name)!, doenetML));
        });
        if (!read) return false;
        const [js, cells] = CORES.map((name) => now.get(name)!);
        report(
            news(
                compareSnapshots(js, cells, ["js", "cells"], when, "", random),
            ),
        );
        if (!reload) return true;
        return onBoth(`${when}, saved and reloaded`, async (name) => {
            const again = await load(
                name,
                await cores.get(name)!.serializeState(),
            );
            try {
                report(
                    news(
                        compareSnapshots(
                            now.get(name)!,
                            await snapshot(again, doenetML),
                            ["before", "after"],
                            `${when}, reloaded on ${name}`,
                            `${name} reload `,
                            false,
                        ),
                    ),
                );
            } finally {
                await again.terminate();
            }
        });
    };
    // A text or a credit that differs goes on differing, in other words, at
    // each step after: told again only when there are more of them.
    const most = new Map<string, number>();
    const news = (ds: Difference[]) => {
        const counts = new Map<string, number>();
        for (const d of ds) counts.set(d.kind, (counts.get(d.kind) ?? 0) + 1);
        const told = ds.filter(
            (d) =>
                !/(text|credit)/.test(d.kind) ||
                counts.get(d.kind)! > (most.get(d.kind) ?? 0),
        );
        for (const [kind, n] of counts) {
            most.set(kind, Math.max(n, most.get(kind) ?? 0));
        }
        return told;
    };
    let steps = 0;
    try {
        const loaded = `after the load${suffix}`;
        const both = await onBoth(loaded, async (name) => {
            cores.set(name, await load(name));
        });
        if (!both || !(await compareNow(loaded))) return steps;
        for (const step of doc.steps ?? []) {
            // A load of another document isn't compared, nor what follows it.
            if (step.do === "load" || step.do === "setStyleOverrides") break;
            const when = `after ${said(step)}${suffix}`;
            steps++;
            const taken = await onBoth(when, async (name) => {
                const core = cores.get(name)!;
                if (step.do === "wait") {
                    await wait(core, name, (step as any).ms);
                } else if (step.do === "reload") {
                    const saved = await core.serializeState();
                    await core.terminate();
                    cores.set(name, await load(name, saved));
                } else {
                    await takeStep(core, name, step as any, false);
                }
            });
            if (!taken || !(await compareNow(when))) return steps;
        }
        for (let round = 0; round < rounds; round++) {
            const done = new Set<string>();
            while (steps < maxSteps) {
                const targets = CORES.map((name) =>
                    targetsIn(now.get(name)!.flat),
                );
                const keys = targets.map((ts) => ts.map((t) => t.key));
                const [only, other] = [
                    keys[0].filter((k) => !keys[1].includes(k)),
                    keys[1].filter((k) => !keys[0].includes(k)),
                ];
                if (!random && only.length + other.length > 0) {
                    const list = (ks: string[]) => ks.join(", ") || "nothing";
                    const kinds = (ks: string[]) =>
                        list([...new Set(ks.map((k) => k.split(" ")[0]))]);
                    report([
                        {
                            kind: "what a reader can act on",
                            group: `${kinds(only)} → ${kinds(other)}`,
                            line: `after ${steps} steps${suffix}: what a reader can act on: js also ${list(only)} | cells also ${list(other)}`,
                        },
                    ]);
                }
                // An answer is submitted after what is in it is filled in.
                const waiting = targets[1]
                    .filter((t) => keys[0].includes(t.key) && !done.has(t.key))
                    .sort(
                        (s, t) =>
                            Number(s.kind === "answer") -
                            Number(t.kind === "answer"),
                    );
                if (waiting.length === 0) break;
                const { key } = waiting[0];
                done.add(key);
                const step = actionOn(waiting[0], round, seed, graded);
                if (step === null || propsOf(waiting[0].element).disabled) {
                    continue;
                }
                steps++;
                const when = `after ${said(step, key)} (step ${steps})${suffix}`;
                const taken = await onBoth(when, (name) =>
                    act(
                        cores.get(name)!,
                        name,
                        now.get(name)!.flat,
                        targetsIn(now.get(name)!.flat).find(
                            (t) => t.key === key,
                        )!,
                        step,
                    ),
                );
                if (!taken || !(await compareNow(when))) return steps;
            }
        }
    } finally {
        for (const core of cores.values()) {
            await core.terminate().catch(() => {});
        }
    }
    return steps;
}
