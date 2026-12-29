/**
 * `HeadlessCore.showReference`: what a reference shows and is, asked of a
 * loaded document without changing it, on the JavaScript core and on the
 * cells core (run through the core API), which shows the references
 * declared when it is made.
 *
 * The runner reads every reference check with `showReference`. Here every
 * reference check of the spec files and of the docs
 * expectations is read both ways, after the load and after each step, and
 * compared:
 *
 * - the value: `showReference`'s against the `<setup>` route's
 *   (`readReference`), exactly, as the same core writes both;
 * - what it shows: `showReference`'s against what the same span shows
 *   when it is drawn, written as the last child of `at` without the
 *   `<setup>` around it (`showsOf`), since what is in a `<setup>` isn't
 *   drawn.
 *
 * Where the `<setup>` route is the wrong one (it changes a component made
 * from its content, #3278, #3279, or draws its error box at the setup), the
 * difference is expected, and listed in `EXPECTED_MISMATCHES` with its
 * reason. The cases where only `showReference` works are tested on their
 * own below.
 */
import { describe, expect, it, vi } from "vitest";
import { lezerToDast } from "@doenet/parser";
import type { HeadlessCore, HeadlessReferenceShown } from "@doenet/utils";
import { headlessFactory } from "../utils/headless-cores";
import {
    docsFiles,
    examplesInFiles,
    exampleName,
} from "../docsExamples/docsExamples";
import {
    readReference,
    siteKey,
    writeReferenceChecks,
    type ReferenceSite,
} from "./referenceChecks";
import {
    createCore,
    referenceSites,
    setStyleOverrides,
    takeStep,
    wait,
    type RunnableCase,
} from "./runCase";
import { canonicalShows, shows, showsOf } from "./shows";
import { readCaseFiles } from "./specCases";
import { describeValue, valueMatches } from "./values";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

const SKIP = process.env.DOENET_TEST_CORE === "rust";

/** A case with reference checks, and where it comes from. */
type Source = { name: string; c: RunnableCase };

/** Every case of the spec files and docs expectation with a reference
 * check. */
function casesWithReferences(): Source[] {
    const found: Source[] = [];
    const hasReferences = (c: RunnableCase) =>
        referenceSites(c).some((sites) => sites.length > 0);
    for (const { file, cases } of readCaseFiles()) {
        for (const c of cases) {
            if (hasReferences(c)) found.push({ name: `${file}: ${c.name}`, c });
        }
    }
    for (const example of examplesInFiles(docsFiles())) {
        if (!example.expectation) continue;
        const c = { doenetML: example.source, ...example.expectation.expect };
        if (hasReferences(c)) found.push({ name: exampleName(example), c });
    }
    return found;
}

/**
 * The differences from the `<setup>` route that are expected, by the case's
 * name and then by `${when}: ${ref} at ${at}`, with the reason: the
 * `<setup>` route is the wrong one there, or an open issue of the core makes
 * the loads differ (named, with the case's expected failure citing it).
 */
const EXPECTED_MISMATCHES: Record<string, Record<string, string>> = {
    "principles/copies.md: copies of a repeatForSequence of answers, of a section holding it and of a copy of the repeat each keep their own answers, through a reload":
        {
            "after step 12 (reload): $sec4.r[1].ans.submittedResponse":
                "#4628: with a copy in the document, the save right after a submission can miss it, so whether the reload keeps the last submission differs from one load of the document to another; the case expects the failure on the JavaScript core",
        },
};

/** `doenetML` with `sites` written in, each span drawn: the `<setup>`
 * route's source without the `<setup>`s around the spans. */
function writtenDrawn(doenetML: string, sites: ReferenceSite[]) {
    const written = writeReferenceChecks({
        doenetML,
        dast: lezerToDast(doenetML),
        sites,
    });
    return {
        ...written,
        doenetML: written.doenetML.replace(
            /<setup>((?:<span name="referenceCheck_\d+">[\s\S]*?<\/span>)+)<\/setup>/g,
            "$1",
        ),
    };
}

/** What each route reads of one check now. */
type Read = { value: string; shows: string | null };

function describeShown(shown: HeadlessReferenceShown): Read {
    return {
        value: describeValue(
            shown.value.map((m) => [m.componentType, m.value ?? null]),
        ),
        shows: canonicalShows(shows(shown.flatDast)),
    };
}

/**
 * Whether `doenetML` holds a sampler (`<sampleRandomNumbers>`,
 * `<samplePrimeNumbers>`, `<sampleMultivariateRandomNumber>`, …) without
 * `variantDeterminesSeed`. Such a sampler draws differently on each fresh load
 * in the same variant (CHOICES-1.1, decided on #3792), so two loads of the
 * document, asked about or not, rightly show different draws. Skipping the
 * comparison for it is the behavior the principle asks for, not a workaround;
 * a sampler with `variantDeterminesSeed` draws the same, and is compared.
 */
function drawsAfresh(doenetML: string): boolean {
    return (doenetML.match(/<sample[A-Z][^>]*>/g) ?? []).some(
        (tag) => !/\bvariantDeterminesSeed\b(?!\s*=\s*"false")/.test(tag),
    );
}

/**
 * Run `c`'s steps on four cores of the JavaScript core, after the load and
 * after each step reading each reference check by `showReference` on the
 * case's own document, by the `<setup>` route, and drawn, and give every
 * difference, by `${when}: ${ref} at ${at}`, and the number of checks read.
 * The fourth is the case's document never asked about: the one asked about
 * must show, save and report what it does (`${when}: the document`), unless
 * the document holds a sampler that draws afresh (`drawsAfresh`).
 */
async function compareRoutes(
    c: RunnableCase,
): Promise<{ differences: Map<string, string>; checks: number }> {
    const factory = await headlessFactory("js");
    const differences = new Map<string, string>();
    let checks = 0;
    const segments = referenceSites(c);
    for (const variant of c.variants ?? [undefined]) {
        const v = variant === undefined ? "" : ` (variant ${variant})`;
        let segment = 0;
        let doenetML = c.doenetML;
        let current = variant;
        let setup = writeReferenceChecks({
            doenetML,
            dast: lezerToDast(doenetML),
            sites: segments[0],
        });
        let drawn = writtenDrawn(doenetML, segments[0]);
        // The reader's style overrides the host gives now.
        let overrides = c.styleOverrides ?? null;
        const make = async (source: string, savedState?: any) =>
            createCore(
                factory,
                "js",
                {
                    doenetML: source,
                    variantIndex: current,
                    flags: c.flags,
                    savedState,
                    references: segments[segment],
                },
                overrides,
                c.locale,
            );
        let cores = {
            plain: await make(doenetML),
            untouched: await make(doenetML),
            setup: await make(setup.doenetML),
            drawn: await make(drawn.doenetML),
        };

        async function compare(when: string, sites: ReferenceSite[]) {
            // the document asked about is the one never asked about
            const [asked, untouched] = [
                await seen(cores.plain),
                await seen(cores.untouched),
            ];
            if (
                !drawsAfresh(doenetML) &&
                JSON.stringify(asked) !== JSON.stringify(untouched)
            ) {
                differences.set(
                    `${when}${v}: the document`,
                    `asked about, it is ${JSON.stringify(asked)}; never asked, ${JSON.stringify(untouched)}`,
                );
            }
            const drawnDast = await cores.drawn.getFlatDast();
            for (const site of sites) {
                checks++;
                const key = `${when}${v}: ${site.ref}${site.at ? ` at ${site.at}` : ""}`;
                const asked = describeShown(
                    await cores.plain.showReference(site.ref, site.at),
                );
                const inSetup = await readReference(
                    cores.setup,
                    setup.paths.get(siteKey(site))!,
                );
                const setupValue = describeValue(
                    inSetup.map((m) => [m.componentType, m.value ?? null]),
                );
                const span = await cores.drawn.resolvePath(
                    drawn.paths.get(siteKey(site))!,
                );
                const drawnShows =
                    span.status === "resolved"
                        ? showsOf(drawnDast, span.component.componentIdx)
                        : null;
                const problems: string[] = [];
                if (asked.value !== setupValue) {
                    problems.push(
                        `value ${asked.value}, the setup's ${setupValue}`,
                    );
                }
                if (
                    asked.shows !==
                    (drawnShows === null ? null : canonicalShows(drawnShows))
                ) {
                    problems.push(
                        `shows ${JSON.stringify(asked.shows)}, drawn ${JSON.stringify(drawnShows)}`,
                    );
                }
                if (problems.length > 0) {
                    differences.set(key, problems.join("; "));
                }
            }
        }

        try {
            await compare("after the load", c.expect.references ?? []);
            for (const [i, step] of (c.steps ?? []).entries()) {
                const when = `after step ${i + 1} (${step.do})`;
                if (step.do === "reload") {
                    const saved = {
                        plain: await cores.plain.serializeState(),
                        untouched: await cores.untouched.serializeState(),
                        setup: await cores.setup.serializeState(),
                        drawn: await cores.drawn.serializeState(),
                    };
                    await terminate(cores);
                    cores = {
                        plain: await make(doenetML, saved.plain),
                        untouched: await make(doenetML, saved.untouched),
                        setup: await make(setup.doenetML, saved.setup),
                        drawn: await make(drawn.doenetML, saved.drawn),
                    };
                } else if (step.do === "load") {
                    await terminate(cores);
                    segment++;
                    doenetML = step.doenetML ?? c.doenetML;
                    current = step.variant ?? current;
                    setup = writeReferenceChecks({
                        doenetML,
                        dast: lezerToDast(doenetML),
                        sites: segments[segment],
                    });
                    drawn = writtenDrawn(doenetML, segments[segment]);
                    cores = {
                        plain: await make(doenetML),
                        untouched: await make(doenetML),
                        setup: await make(setup.doenetML),
                        drawn: await make(drawn.doenetML),
                    };
                } else {
                    for (const core of Object.values(cores)) {
                        if (step.do === "wait") {
                            await wait(core, "js", step.ms);
                        } else if (step.do === "setStyleOverrides") {
                            await setStyleOverrides(
                                core,
                                "js",
                                step.styleOverrides,
                            );
                        } else {
                            await takeStep(core, "js", step);
                        }
                    }
                }
                if (step.do === "setStyleOverrides") {
                    overrides = step.styleOverrides;
                }
                await compare(when, step.expect.references ?? []);
            }
        } finally {
            await terminate(cores);
        }
    }
    return { differences, checks };
}

/** What a reader and a host see of `core`, but for the core's own indices:
 * what it shows, what it saves and what it reports. */
async function seen(core: HeadlessCore) {
    return {
        shows: shows(await core.getFlatDast()),
        state: await core.serializeState(),
        diagnostics: await core.getDiagnostics(),
    };
}

async function terminate(cores: Record<string, HeadlessCore>) {
    for (const core of Object.values(cores)) await core.terminate();
}

describe.skipIf(SKIP)("showReference against the <setup> route", () => {
    const sources = casesWithReferences();
    it("finds the reference checks", () => {
        expect(sources.length).toBeGreaterThan(10);
    });
    for (const { name, c } of sources) {
        it(name, async () => {
            const { differences, checks } = await compareRoutes(c);
            expect(checks).toBeGreaterThan(0);
            const expected = EXPECTED_MISMATCHES[name] ?? {};
            const unexpected = [...differences].filter(
                ([key]) => !(key in expected),
            );
            expect(
                unexpected.map(([key, d]) => `${key}: ${d}`).join("\n"),
            ).toBe("");
            for (const key of Object.keys(expected)) {
                expect(
                    differences.has(key),
                    `${key} is listed in EXPECTED_MISMATCHES, but both routes agree: remove it`,
                ).toBe(true);
            }
        });
    }
});

/** What a reader and a host see of `core` now: what it draws, what it
 * saves, and what it reports. */
async function observable(core: HeadlessCore) {
    return {
        flatDast: JSON.stringify(await core.getFlatDast()),
        state: JSON.stringify(await core.serializeState()),
        diagnostics: JSON.stringify(await core.getDiagnostics()),
    };
}

/** Ask `core` about `ref` at `at`, checking that nothing it shows, saves or
 * reports changes, and give what it shows, its value and its diagnostics. */
async function ask(core: HeadlessCore, ref: string, at?: string) {
    const before = await observable(core);
    const shown = await core.showReference(ref, at);
    expect(await observable(core)).toEqual(before);
    return {
        shows: canonicalShows(shows(shown.flatDast)),
        value: shown.value,
        diagnostics: shown.diagnostics,
    };
}

async function jsCore(doenetML: string) {
    return (await headlessFactory("js")).create({ doenetML });
}

describe.skipIf(SKIP)("showReference on the JavaScript core", () => {
    it("says it supports it, and takes the references declared at load", async () => {
        const core = await (
            await headlessFactory("js")
        ).create({
            doenetML: `<p name="p">hi</p>`,
            references: [{ ref: "$p", at: "$p" }],
        });
        expect(core.capabilities.showReference).toBe(true);
        // a reference not declared is answered too
        expect((await ask(core, "$p.text")).value).toEqual([
            { componentType: "text", value: "hi" },
        ]);
        await core.terminate();
    });

    it("reads the live document, after the load and after actions, and leaves it as it was", async () => {
        const core = await jsCore(
            `<graph name="g"><point name="P">(1,2)</point></graph><p name="p">a</p>`,
        );
        expect(await ask(core, "$P.x")).toEqual({
            shows: "1",
            value: [{ componentType: "math", value: 1 }],
            diagnostics: [],
        });
        expect((await ask(core, "$P")).shows).toBe("(1,2)");
        const P = await core.resolvePath("P");
        if (P.status !== "resolved") throw Error("no P");
        await core.dispatchAction({
            componentIdx: P.component.componentIdx,
            actionName: "movePoint",
            args: { x: 3, y: 4 },
        });
        expect((await ask(core, "$P.x")).value).toEqual([
            { componentType: "math", value: 3 },
        ]);
        expect((await ask(core, "$P.xs[2]")).shows).toBe("4");
        // asked again, the same
        expect((await ask(core, "$P.x")).shows).toBe("3");
        // the document's own components are as they were: a reference made
        // after the asking is drawn as before
        expect(canonicalShows(shows(await core.getFlatDast()))).toBe(
            "[graph:point]a",
        );
        await core.terminate();
    });

    it("resolves from `at`: a section, a <p>, a <graph> and a repeat's iteration", async () => {
        const core = await jsCore(`
<section name="s1"><number name="x">1</number></section>
<section name="s2"><number name="x">2</number></section>
<p name="p1"><number name="y">3</number></p><p name="p2"><number name="y">4</number></p>
<graph name="g1"><point name="z">(5,6)</point></graph><graph name="g2"><point name="z">(7,8)</point></graph>
<repeatForSequence name="r" from="1" to="3" valueName="v" indexName="i"><p>$v</p></repeatForSequence>
`);
        // from the root, `x` names more than one component
        expect((await ask(core, "$x")).diagnostics.map((d) => d.code)).toEqual([
            "doenet-e0105",
        ]);
        expect((await ask(core, "$x", "$s1")).shows).toBe("1");
        expect((await ask(core, "$x", "$s2")).shows).toBe("2");
        expect((await ask(core, "$y", "$p2")).shows).toBe("4");
        expect((await ask(core, "$z", "$g2")).value).toEqual([
            { componentType: "point", value: ["vector", 7, 8] },
        ]);
        expect((await ask(core, "$v", "$r[2]")).value).toEqual([
            { componentType: "number", value: 2 },
        ]);
        expect((await ask(core, "$i", "$r[3]")).shows).toBe("3");
        await core.terminate();
    });

    it("resolves a repeat's value and index from inside an iteration, and of a repeat the iteration is in", async () => {
        // `i` is read, so the repeat holds the indices as one list; `w` is
        // not, so the outer repeat holds its values nowhere
        const core = await jsCore(`
<repeat name="r" for="a b" valueName="v" indexName="i"><p name="q">$v $i <text name="t">z</text></p></repeat>
<repeatForSequence name="o" from="1" to="2" valueName="w"><repeat name="inner" for="c d" valueName="u"><p name="q2">$u</p></repeat></repeatForSequence>
`);
        expect((await ask(core, "$i", "$r[2].q")).value).toEqual([
            { componentType: "integer", value: 2 },
        ]);
        expect((await ask(core, "$i", "$r[2].q.t")).shows).toBe("2");
        expect((await ask(core, "$v", "$r[2].q.t")).shows).toBe("b");
        expect((await ask(core, "$w", "$o[2].inner[1]")).value).toEqual([
            { componentType: "number", value: 2 },
        ]);
        expect((await ask(core, "$w", "$o[2].inner[1].q2")).shows).toBe("2");
        expect((await ask(core, "$u", "$o[2].inner[2].q2")).shows).toBe("d");
        await core.terminate();
    });

    it("leaves a component made from its content, which the <setup> route changes", async () => {
        const doenetML = `<point name="P"/><math name="m">x+1</math><text name="t">ab</text>`;
        const core = await jsCore(doenetML);
        expect(await ask(core, "$P", "$P")).toMatchObject({
            shows: "(0,0)",
            value: [{ componentType: "point", value: ["vector", 0, 0] }],
        });
        expect(await ask(core, "$m", "$m")).toMatchObject({
            shows: "x+1",
            value: [{ componentType: "math", value: ["+", "x", 1] }],
        });
        expect(await ask(core, "$t", "$t")).toMatchObject({
            shows: "ab",
            value: [{ componentType: "text", value: "ab" }],
        });
        expect(canonicalShows(shows(await core.getFlatDast()))).toBe(
            "(0,0)x+1ab",
        );
        await core.terminate();

        // In a <setup>, the self-closing point loses its coordinates (#3279).
        const sites = [{ ref: "$P", at: "$P" }];
        const setup = writeReferenceChecks({
            doenetML,
            dast: lezerToDast(doenetML),
            sites,
        });
        const withSetup = await jsCore(setup.doenetML);
        const read = await readReference(
            withSetup,
            setup.paths.get(siteKey(sites[0]))!,
        );
        expect(valueMatches("(0,0)", read)).toBe(false);
        await withSetup.terminate();
    });

    it("gives a bad reference's diagnostic from the call, not in the document", async () => {
        const core = await jsCore(`<point name="P">(1,2)</point>`);
        const nonexistent = await ask(core, "$P.nonexistent");
        expect(nonexistent.shows).toBe("⟦⟧");
        expect(
            nonexistent.diagnostics.map((d) => [
                d.type,
                d.code,
                d.inReference,
                d.position?.start.offset,
                d.position?.end.offset,
            ]),
        ).toEqual([["error", "doenet-e0106", true, 0, 14]]);
        expect(nonexistent.diagnostics[0].message).toContain(
            "`$P.nonexistent`",
        );
        const nope = await ask(core, "$nope");
        expect(nope.shows).toBe("⟦⟧");
        expect(nope.diagnostics.map((d) => [d.type, d.code])).toEqual([
            ["error", "doenet-e0104"],
        ]);
        expect(nope.diagnostics[0].message).toContain("`$nope`");
        expect(await core.getDiagnostics()).toEqual([]);
        await core.terminate();
    });

    it("gives the diagnostics the reference would cause written there, accessibility ones too", async () => {
        const doenetML = `<graph name="g" description="d"/><graph name="h"/>`;
        const core = await jsCore(doenetML);
        // as the document reports it, of a reference written at its end
        const written = await jsCore(`${doenetML}$h`);
        const fromWritten = (await written.getDiagnostics()).filter(
            (d) => (d.position?.start?.offset ?? 0) >= doenetML.length,
        );
        expect(fromWritten.map((d) => [d.type, d.code])).toEqual([
            ["accessibility", "doenet-a0001"],
        ]);
        const h = await ask(core, "$h");
        expect(
            h.diagnostics.map((d) => [
                d.type,
                d.code,
                d.inReference,
                d.position?.start.offset,
                d.position?.end.offset,
            ]),
        ).toEqual([["accessibility", "doenet-a0001", true, 0, 2]]);
        expect(h.diagnostics[0].message).toBe(fromWritten[0].message);
        expect((await ask(core, "$g")).diagnostics).toEqual([]);
        await core.terminate();
        await written.terminate();
    });

    it("answers calls made without waiting, one at a time", async () => {
        const doenetML = `<graph name="g"><point name="P">(1,2)</point></graph><math name="m">x+1</math>`;
        const refs = ["$P", "$nope", "$m", "$g", "$P.x", "$zz"];
        const inTurn = await jsCore(doenetML);
        const expected = [];
        for (const ref of refs) expected.push(await ask(inTurn, ref));
        const core = await jsCore(doenetML);
        const before = await observable(core);
        const together = await Promise.all([
            ...refs.map((ref) => core.showReference(ref)),
            core.getFlatDast(),
        ]);
        expect(
            together.slice(0, refs.length).map((shown: any) => ({
                shows: canonicalShows(shows(shown.flatDast)),
                value: shown.value,
                diagnostics: shown.diagnostics,
            })),
        ).toEqual(expected);
        expect(await observable(core)).toEqual(before);
        await inTurn.terminate();
        await core.terminate();
    });

    it("rejects a place that names nothing and what is not one reference", async () => {
        const core = await jsCore(`<p name="p">a</p>`);
        await expect(core.showReference("$p", "$nothing")).rejects.toThrow(
            /names no one component/,
        );
        await expect(core.showReference("p")).rejects.toThrow(
            /is not a reference/,
        );
        await expect(core.showReference("$p $p")).rejects.toThrow(
            /is not a reference/,
        );
        await core.terminate();
    });
});

describe.skipIf(SKIP)("showReference on the cells core", () => {
    /** A core of `doenetML`, declaring `references`. */
    async function cellsCore(
        doenetML: string,
        references: ReferenceSite[] = [],
    ) {
        return (await headlessFactory("cells")).create({
            doenetML,
            references,
        });
    }

    /** What a host sees of a core: its flat DAST, saved state and
     * diagnostics. */
    async function seen(core: HeadlessCore) {
        const state = await core.serializeState();
        return {
            flatDast: await core.getFlatDast(),
            coreState: withoutSampleSeed(state.coreState),
            diagnostics: await core.getDiagnostics(),
        };
    }

    /** A cells saved state without the load's own seed (`sampleSeed`):
     * each new load has one of its own for what samples without
     * `variantDeterminesSeed` (#3011), so two loads never save the same
     * one. These documents sample nothing. */
    function withoutSampleSeed(coreState: unknown) {
        const parsed =
            typeof coreState === "string" ? JSON.parse(coreState) : coreState;
        if (parsed && typeof parsed === "object" && "state" in parsed) {
            const inner =
                typeof parsed.state === "string"
                    ? JSON.parse(parsed.state)
                    : parsed.state;
            if (inner && typeof inner === "object") delete inner.sampleSeed;
            return { ...parsed, state: inner };
        }
        if (parsed && typeof parsed === "object") delete parsed.sampleSeed;
        return parsed;
    }

    it("shows a declared reference's value, live", async () => {
        const references = [
            { ref: "$n" },
            { ref: "$x", at: "$sec2" },
            { ref: "$v", at: "$r[2]" },
            { ref: "$i", at: "$r[3].q" },
        ];
        const doenetML = `<number name="n">5</number>
            <section name="sec2"><number name="x">7</number></section>
            <repeatForSequence name="r" length="3" valueName="v" indexName="i"><p name="q">$v</p></repeatForSequence>`;
        const core = await cellsCore(doenetML, references);
        expect(core.capabilities.showReference).toBe(true);
        const values = async () =>
            Promise.all(
                references.map(
                    async ({ ref, at }) =>
                        (await core.showReference(ref, at)).value,
                ),
            );
        expect(await values()).toEqual([
            [{ componentType: "number", value: 5 }],
            [{ componentType: "number", value: 7 }],
            [expect.objectContaining({ value: 2 })],
            [expect.objectContaining({ value: 3 })],
        ]);
        await core.terminate();
    });

    it("changes nothing the document shows, saves or reports", async () => {
        const doenetML = `<graph><point name="P">(1,2)</point></graph><p name="p">$P.x</p>
            <select name="s"><option><p>a</p></option><option><p>b</p></option></select>`;
        const references = [
            { ref: "$P.x" },
            { ref: "$P", at: "$p" },
            { ref: "$nope" },
            { ref: "$P.nonexistent" },
            { ref: "$s" },
        ];
        for (const variantIndex of [1, 2]) {
            const plain = await (
                await headlessFactory("cells")
            ).create({ doenetML, variantIndex });
            const declared = await (
                await headlessFactory("cells")
            ).create({ doenetML, variantIndex, references });
            for (const { ref, at } of references) {
                await declared.showReference(ref, at);
            }
            expect(await seen(declared)).toEqual(await seen(plain));
            await plain.terminate();
            await declared.terminate();
        }
    });

    it("gives a bad reference's diagnostics, marked in it", async () => {
        const core = await cellsCore(`<point name="P">(1,2)</point>`, [
            { ref: "$nope" },
        ]);
        const shown = await core.showReference("$nope");
        expect(shown.value).toEqual(
            expect.not.arrayContaining([
                expect.objectContaining({ value: expect.anything() }),
            ]),
        );
        expect(shown.diagnostics).toEqual([
            expect.objectContaining({ type: "error", inReference: true }),
        ]);
        await core.terminate();
    });

    it("rejects what is not one reference, a place that names nothing, and a reference not declared", async () => {
        const core = await cellsCore(`<p name="p">a</p>`, [{ ref: "$p" }]);
        await expect(core.showReference("p")).rejects.toThrow(
            /not one reference/,
        );
        await expect(core.showReference("$p $p")).rejects.toThrow(
            /not one reference/,
        );
        await expect(core.showReference("$p", "$nothing")).rejects.toThrow(
            /does not name one component/,
        );
        await expect(core.showReference("$p", "$p")).rejects.toThrow(
            /declared/,
        );
        await core.terminate();
    });
});
