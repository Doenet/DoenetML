import { describe, expect, it } from "vitest";
import { principles } from "./registry";
import {
    caseProblems,
    casesFromMarkdown,
    docsExpectationProblems,
    expectedDiagnostics,
    readCaseFiles,
    type Step,
} from "./specCases";
import { namedFailuresProblem } from "./namedFailures";

const spec = [
    "# `<point>`",
    "",
    "Prose, with a fence that isn't a case:",
    "",
    "```yaml",
    "name: not a case",
    "```",
    "",
    "## Coordinates",
    "",
    "### point.coordinates: a point's coordinates are one value",
    "",
    "```yaml case",
    "name: from its content",
    "doenetML: |",
    '    <point name="P">(1,2)</point>',
    "expect:",
    '    shows: "(1,2)"',
    "```",
    "",
    "```yaml case",
    "principle: [INTERACTION-1.4, point.coordinates]",
    "name: dragged",
    'doenetML: <graph><point name="P">(1,2)</point></graph>',
    'expect: { shows: "[graph]" }',
    "steps:",
    "    - do: drag",
    "      name: P",
    "      to: [3, 4]",
    '      expect: { shows: "[graph]" }',
    "expectedFailures:",
    "    cells:",
    '        ref: "#3163"',
    '        reason: "a note"',
    '        fails: ["after step 1 (drag): shows"]',
    "```",
    "",
    "#### An example of a nested heading, not a statement",
    "",
    "### INTERACTION-1.4: a principle's heading is a statement too",
    "",
    "````yaml case",
    "name: a longer fence",
    "doenetML: <p>```</p>",
    "expect: {}",
    "````",
].join("\n");

describe("Spec-file cases", () => {
    it("reads each `yaml case` fence as a case of the statement above it", () => {
        const cases = casesFromMarkdown(spec, "tags/point.md");
        expect(cases.map((c) => [c.name, c.principle])).eqls([
            ["from its content", ["point.coordinates"]],
            ["dragged", ["point.coordinates", "INTERACTION-1.4"]],
            ["a longer fence", ["INTERACTION-1.4"]],
        ]);
        expect(cases[0].doenetML).eq('<point name="P">(1,2)</point>\n');
        expect(cases[1].steps).eqls([
            { do: "drag", name: "P", to: [3, 4], expect: { shows: "[graph]" } },
        ]);
        expect(cases[1].expectedFailures).eqls({
            cells: {
                ref: "#3163",
                reason: "a note",
                fails: ["after step 1 (drag): shows"],
            },
        });
        expect(cases[2].doenetML).eq("<p>```</p>");
    });

    it("reads backticks in a paragraph, with backticks after them, as inline code, not a fence", () => {
        // `docs/principles/testing-principles.md` has such a line: read as
        // a fence, it hid every case and heading after it.
        const markdown = [
            "### point.coordinates: a statement",
            "",
            "- an annotation such as",
            '  ```` ```doenet test="point.coordinates" ````, in a paragraph',
            "",
            "```yaml case",
            "name: after the paragraph",
            "doenetML: <p/>",
            "expect: {}",
            "```",
            "",
            "~~~yaml case",
            "name: in tildes",
            "doenetML: <p>```</p>",
            "expect: {}",
            "~~~",
        ].join("\n");
        expect(
            casesFromMarkdown(markdown, "tags/point.md").map((c) => c.name),
        ).eqls(["after the paragraph", "in tildes"]);
    });

    it("refuses a case under no statement, naming its line", () => {
        expect(() =>
            casesFromMarkdown(
                [
                    "# `<point>`",
                    "```yaml case",
                    "name: x",
                    "doenetML: <p/>",
                    "expect: {}",
                    "```",
                ].join("\n"),
                "tags/point.md",
            ),
        ).toThrow(/tags\/point.md:2: a case under no statement/);
        // A heading that isn't a statement ends the one before it.
        expect(() =>
            casesFromMarkdown(
                [
                    "### point.coordinates: a statement",
                    "## Notes",
                    "```yaml case",
                    "name: x",
                    "doenetML: <p/>",
                    "expect: {}",
                    "```",
                ].join("\n"),
                "tags/point.md",
            ),
        ).toThrow(/tags\/point.md:3: a case under no statement/);
        // A tag statement's numbered heading from before is not a
        // statement's.
        expect(() =>
            casesFromMarkdown(
                [
                    "### point-2.9: a numbered id",
                    "```yaml case",
                    "name: x",
                    "doenetML: <p/>",
                    "expect: {}",
                    "```",
                ].join("\n"),
                "tags/point.md",
            ),
        ).toThrow(/tags\/point.md:2: a case under no statement/);
    });

    it("refuses a case that isn't well formed, naming its line", () => {
        const bad = (yaml: string[]) =>
            casesFromMarkdown(
                [
                    "### point.coordinates: s",
                    "```yaml case",
                    ...yaml,
                    "```",
                ].join("\n"),
                "tags/point.md",
            );
        expect(() =>
            bad(["name: x", "doenetML: <p/>", "expect:", "    shows: [graph]"]),
        ).toThrow(/tags\/point.md:2: expect: shows is not text \(quote it\)/);
        expect(() =>
            bad(["name: x", "doenetML: <p/>", "expect: {}", "exepct: {}"]),
        ).toThrow(/unknown key "exepct"/);
        expect(() => bad(["name: [x", "doenetML: <p/>"])).toThrow(
            /isn't valid YAML/,
        );
        expect(caseProblems({ name: "x", doenetML: "", expect: {} })).eqls([]);
        expect(
            caseProblems({ name: "x", doenetML: "", expect: {}, principle: 3 }),
        ).eqls(["principle is not an id or a list of ids"]);
        expect(
            caseProblems({
                name: "x",
                doenetML: "",
                expect: {},
                principle: ["INTERACTION-1.4", 3],
            }),
        ).eqls(["principle is not an id or a list of ids"]);
    });

    it("a step has the diagnostics its document was loaded with, and can't write others", () => {
        const a = { level: "info" as const, marks: "$a" };
        const b = { level: "error" as const, marks: "$b" };
        const click = (diagnostics?: (typeof a | typeof b)[]): Step => ({
            do: "click",
            name: "u",
            expect: diagnostics ? { diagnostics } : {},
        });
        const problems = (diagnostics: unknown, steps: unknown[]) =>
            caseProblems({
                name: "x",
                doenetML: "",
                expect: { diagnostics },
                steps,
            });
        // Left out, they are the load's; written, they are the same ones, in
        // any order.
        expect(
            expectedDiagnostics({
                expect: { diagnostics: [a, b] },
                steps: [click(), click([b, a])],
            }),
        ).eqls([
            [a, b],
            [b, a],
        ]);
        expect(expectedDiagnostics({ expect: {}, steps: [click()] })).eqls([
            [],
        ]);
        expect(problems([a, b], [click(), click([b, a])])).eqls([]);
        // One that comes, one that goes, one at another level, one twice.
        const differs = [
            expect.stringMatching(
                /^step 1 \(click\): its diagnostics aren't the ones the document was loaded with/,
            ),
        ];
        expect(problems([a], [click([a, b])])).toEqual(differs);
        expect(problems(undefined, [click([a])])).toEqual(differs);
        expect(problems([a], [click([])])).toEqual(differs);
        expect(problems([a], [click([{ ...a, level: "error" }])])).toEqual(
            differs,
        );
        expect(problems([a, a], [click([a])])).toEqual(differs);
        // A load is a load of its own: the case's document has the case's,
        // an edit of it what the step writes, or none; a reload is no load.
        const load = (more: object, expectation: object = {}) =>
            ({ do: "load", ...more, expect: expectation }) as Step;
        expect(
            expectedDiagnostics({
                expect: { diagnostics: [a] },
                steps: [
                    load({ doenetML: "$b" }, { diagnostics: [b] }),
                    click(),
                    { do: "reload", expect: {} },
                    load({ variant: 2 }),
                    click(),
                    load({ doenetML: "" }),
                    click(),
                ],
            }),
        ).eqls([[b], [b], [b], [a], [a], [], []]);
        expect(
            problems(
                [a],
                [
                    load({ doenetML: "$b" }, { diagnostics: [b] }),
                    click([a]),
                    load({}),
                    click([b]),
                ],
            ),
        ).toEqual([
            expect.stringMatching(/^step 2 \(click\)/),
            expect.stringMatching(/^step 4 \(click\)/),
        ]);
        expect(problems("none", [])).eqls(["diagnostics is not a list"]);
    });

    it("refuses a choose step that doesn't say what it chooses", () => {
        const choose = (step: Record<string, unknown>) =>
            caseProblems({
                name: "x",
                doenetML: "",
                expect: {},
                steps: [{ do: "choose", name: "ci", ...step, expect: {} }],
            });
        expect(choose({ text: "dog" })).eqls([]);
        expect(choose({ text: ["dog", "cat"] })).eqls([]);
        expect(choose({ text: [] })).eqls([]);
        expect(choose({ index: 2 })).eqls([]);
        expect(choose({ index: [1, 3] })).eqls([]);
        expect(choose({})).eqls([
            "step 1 (choose) chooses by text or by index: give one of them",
        ]);
        expect(choose({ text: "dog", index: 2 })).eqls([
            "step 1 (choose) chooses by text or by index: give one of them",
        ]);
        expect(choose({ text: 2 })).eqls([
            "step 1 (choose): text is not a text or a list of texts (quote a number)",
        ]);
        for (const index of [0, 1.5, "2", [1, 0]]) {
            expect(choose({ index })).eqls([
                "step 1 (choose): index is not a whole number from 1, or a list of them",
            ]);
        }
        expect(
            caseProblems({
                name: "x",
                doenetML: "",
                expect: {},
                steps: [{ do: "choose", text: "dog", expect: {} }],
            }),
        ).eqls(["step 1 (choose) has no name"]);
        expect(
            caseProblems({
                name: "x",
                doenetML: "",
                expect: {},
                steps: [
                    {
                        do: "typeText",
                        name: "t",
                        value: "a",
                        text: "a",
                        expect: {},
                    },
                ],
            }),
        ).eqls(["step 1: only a choose step has a text or an index"]);
    });

    it("only a typeText step has a beside, a statement's text", () => {
        const problems = (step: Record<string, unknown>) =>
            caseProblems({
                name: "x",
                doenetML: "",
                expect: {},
                steps: [{ name: "p", value: "1", ...step, expect: {} }],
            });
        expect(problems({ do: "typeText", beside: "What is 1+1?" })).eqls([]);
        for (const beside of ["", 2, ["a"]]) {
            expect(problems({ do: "typeText", beside })).eqls([
                "step 1 (typeText): beside is not the text of a pretzel's statement (quote a number)",
            ]);
        }
        expect(problems({ do: "editText", beside: "a" })).eqls([
            "step 1: only a typeText step has a beside",
        ]);
    });

    it("a typeCell gives a cell's address and a text, and only it has a cell", () => {
        const problems = (step: any) =>
            caseProblems({
                name: "x",
                doenetML: "",
                expect: {},
                steps: [{ ...step, expect: {} }],
            });
        expect(
            problems({ do: "typeCell", name: "s", cell: "B3", value: "5" }),
        ).eqls([]);
        expect(
            problems({ do: "typeCell", name: "s", cell: "AA12", value: "" }),
        ).eqls([]);
        for (const cell of [undefined, "b3", "B0", "3B", "B", 3]) {
            expect(
                problems({ do: "typeCell", name: "s", cell, value: "5" }),
            ).eqls([
                "step 1 (typeCell): cell is not a cell's address, column letters then a row from 1 (B3)",
            ]);
        }
        expect(
            problems({ do: "typeCell", name: "s", cell: "B3", value: 5 }),
        ).eqls([
            'step 1 (typeCell): value is not text (quote it; "" clears the cell)',
        ]);
        expect(problems({ do: "typeCell", cell: "B3", value: "5" })).eqls([
            "step 1 (typeCell) names no spreadsheet",
        ]);
        expect(problems({ do: "click", name: "b", cell: "B3" })).eqls([
            "step 1: only a typeCell step has a cell",
        ]);
    });

    it("a wait gives its ms, a number above 0, and nothing else does", () => {
        const problems = (step: any) =>
            caseProblems({
                name: "x",
                doenetML: "",
                expect: {},
                steps: [{ ...step, expect: {} }],
            });
        expect(problems({ do: "wait", ms: 0.5 })).eqls([]);
        for (const ms of [undefined, 0, -1, Infinity, "100"]) {
            expect(problems({ do: "wait", ms })).eqls([
                "step 1 (wait): ms is not a number of milliseconds above 0",
            ]);
        }
        expect(problems({ do: "wait", ms: 1, name: "a" })).eqls([
            "step 1: a wait has no name: time passes for the whole document",
        ]);
        expect(problems({ do: "click", name: "a", ms: 1 })).eqls([
            "step 1: only a wait has ms",
        ]);
    });

    it("a focus names an object, and takes nothing of another step's", () => {
        const problems = (step: any) =>
            caseProblems({
                name: "x",
                doenetML: "",
                expect: {},
                steps: [{ do: "focus", ...step, expect: {} }],
            });
        expect(problems({ name: "P" })).eqls([]);
        for (const name of [undefined, "", 3]) {
            expect(problems({ name })).eqls(["step 1 (focus) names no object"]);
        }
        expect(problems({ name: "P", part: 2 })).eqls([
            "step 1: only a drag has a part",
        ]);
    });

    it("a slide gives where to, a number or a text", () => {
        const slide = (to: unknown) =>
            caseProblems({
                name: "a",
                doenetML: "a",
                expect: {},
                steps: [{ do: "slide", name: "s", to, expect: {} }],
            });
        expect(slide(3)).eqls([]);
        expect(slide("banana")).eqls([]);
        for (const to of [undefined, [1, 2], NaN]) {
            expect(slide(to)).eqls([
                "step 1 (slide): to is not a number, or a slider's text",
            ]);
        }
    });

    it("takes a drag's part as a vector's part, a vertex's number, from 1, or a curve's control", () => {
        const drag = (part: unknown, step: string = "drag") =>
            caseProblems({
                name: "x",
                doenetML: "",
                expect: {},
                steps: [{ do: step, name: "v", to: [1, 2], part, expect: {} }],
            });
        for (const part of ["head", "tail", "whole", 1, 2, 7, [1, 1], [3, 2]]) {
            expect(drag(part)).eqls([]);
        }
        for (const part of [
            0,
            -1,
            1.5,
            "2",
            "vertex",
            [1],
            [0, 1],
            [1, 0],
            [1, 3],
            [1, 2, 1],
        ]) {
            expect(drag(part)).eqls([
                "step 1: part is not one of head, tail, whole, a vertex's number, from 1, or a curve's control, [point, 1 or 2]",
            ]);
        }
        expect(drag(2, "click")).eqls(["step 1: only a drag has a part"]);
    });

    it("checks a drag's path: places, on a drag only", () => {
        const drag = (path: unknown, step: string = "drag") =>
            caseProblems({
                name: "x",
                doenetML: "",
                expect: {},
                steps: [{ do: step, name: "P", to: [1, 2], path, expect: {} }],
            });
        expect(
            drag([
                [2, 5],
                [4, 5],
            ]),
        ).eqls([]);
        for (const path of [[], [[1]], [[1, "2"]], [1, 2], "[[1, 2]]"]) {
            expect(drag(path)).eqls([
                "step 1: path is not a list of places, [[x1, y1], [x2, y2], …]",
            ]);
        }
        expect(drag([[1, 2]], "click")).eqls([
            "step 1: only a drag has a path",
        ]);
    });

    it("refuses an expected failure that doesn't name what fails, naming its line", () => {
        const bad = (failure: string[]) =>
            casesFromMarkdown(
                [
                    "### point.coordinates: s",
                    "```yaml case",
                    "name: x",
                    "doenetML: <p/>",
                    "expect: {}",
                    "expectedFailures:",
                    ...failure.map((line) => `    ${line}`),
                    "```",
                ].join("\n"),
                "tags/point.md",
            );
        expect(() => bad(['cells: { ref: "#1", reason: "r" }'])).toThrow(
            /tags\/point.md:2: expectedFailures.cells: no fails: list what fails/,
        );
        expect(() =>
            bad(['cells: { ref: "#1", reason: "r", fails: [] }']),
        ).toThrow(
            /expectedFailures.cells: fails is not a non-empty list of non-empty strings/,
        );
        expect(() =>
            bad(['cells: { ref: "#1", reason: "r", fails: ["shows", ""] }']),
        ).toThrow(/fails is not a non-empty list of non-empty strings/);
        expect(() =>
            bad(['cells: { ref: "#1", reason: "r", fails: "shows" }']),
        ).toThrow(/fails is not a non-empty list of non-empty strings/);
        expect(() =>
            bad(['cells: { ref: "#1", reason: "r", fails: [3] }']),
        ).toThrow(/fails is not a non-empty list of non-empty strings/);
        expect(() => bad(['cells: { ref: "#1", fails: ["shows"] }'])).toThrow(
            /expectedFailures.cells: no reason/,
        );
        expect(() =>
            bad(['rust: { ref: "#1", reason: "r", fails: ["shows"] }']),
        ).toThrow(/expectedFailures.rust: unknown core "rust"/);
        expect(() =>
            bad([
                'cells: { ref: "#1", reason: "r", fails: ["shows"], fail: [] }',
            ]),
        ).toThrow(/expectedFailures.cells: unknown key "fail"/);
        expect(
            bad(['cells: { ref: "#1", reason: "r", fails: ["shows"] }'])[0]
                .expectedFailures,
        ).eqls({ cells: { ref: "#1", reason: "r", fails: ["shows"] } });
    });

    it("a listed case must fail as its fails names: no more, no less", () => {
        const listed = {
            ref: "#1",
            reason: "r",
            fails: ["after the load: renders P: movable"],
        };
        const where = "expectedFailures.cells";
        const movable =
            "after the load: renders P: movable is true, expected false";
        // fails as named
        expect(namedFailuresProblem([movable], listed, where)).toBeUndefined();
        // a check that passed now fails too: the test fails, naming it
        const extra =
            "after the load: renders P: coords is [1,2], expected [3,4]";
        expect(namedFailuresProblem([movable, extra], listed, where)).toMatch(
            /doesn't name .*\n {4}after the load: renders P: coords is/,
        );
        // an entry of fails that matches nothing is stale
        expect(
            namedFailuresProblem(
                [movable],
                {
                    ...listed,
                    fails: [...listed.fails, "after step 1 (drag): shows"],
                },
                where,
            ),
        ).toMatch(
            /names a failure that no longer happens: remove it from fails:\n {4}"after step 1 \(drag\): shows"/,
        );
        // nothing fails: remove the whole expected failure
        expect(namedFailuresProblem([], listed, where)).toMatch(
            /expected to fail \(#1: r\), but it passes: remove it from expectedFailures.cells/,
        );
    });

    it("an entry of fails doesn't name a line in which it ends mid-name", () => {
        const listed = (fails: string[]) => ({ ref: "#1", reason: "r", fails });
        const where = "expectedFailures.cells";
        const shows = 'after the load: shows "a", expected "b"';
        // a whole-document `shows` entry doesn't name a `showsOf` line
        const showsOf =
            "after the load: showsOf P: it does not resolve (unresolved)";
        expect(
            namedFailuresProblem(
                [shows, showsOf],
                listed(["after the load: shows"]),
                where,
            ),
        ).toMatch(/doesn't name .*\n {4}after the load: showsOf P:/);
        // nor a field's entry a longer field, nor a name's a longer name
        const color =
            'after the load: renders P: style.markerColor is not sent, expected "#1f5dff"';
        const dark =
            'after the load: renders P: style.markerColorDarkMode is not sent, expected "#648FFF"';
        expect(
            namedFailuresProblem(
                [color, dark],
                listed(["after the load: renders P: style.markerColor"]),
                where,
            ),
        ).toMatch(/doesn't name .*\n {4}.*markerColorDarkMode/);
        expect(
            namedFailuresProblem(
                [dark],
                listed(["after the load: renders P: style.markerColor"]),
                where,
            ),
        ).toMatch(/ends mid-name/);
        expect(
            namedFailuresProblem(
                ["after the load: renders P2: movable is true, expected false"],
                listed(["after the load: renders P"]),
                where,
            ),
        ).toMatch(/doesn't name/);
        // nor a name's entry a name going on with `-`, nor a path's entry a
        // path going on with `.` or `[`
        for (const [line, entry] of [
            [
                "after the load: renders P-2: movable is true, expected false",
                "after the load: renders P",
            ],
            [
                "after the load: renders g.P: movable is true, expected false",
                "after the load: renders g",
            ],
            [
                "after the load: renders Ps[2]: it does not resolve (unresolved)",
                "after the load: renders Ps",
            ],
            ["after the load: $P.x is 3, expected 4", "after the load: $P"],
            [
                "after the load: renders P: style.lineWidth is 1, expected 2",
                "after the load: renders P: style",
            ],
        ]) {
            expect(
                namedFailuresProblem([line], listed([entry]), where),
                entry,
            ).toMatch(/doesn't name[^]*ends mid-name/);
        }
        // an entry cut at the end of a name in a path is told to go on, not
        // that its failure no longer happens
        const cut = namedFailuresProblem(
            ['after the load: no error at "$cc.numItems"'],
            listed(['after the load: no error at "$cc']),
            where,
        );
        expect(cut).toMatch(
            /ends mid-name in a failure line[^\n]*: write it to the end of the name or path:\n {4}"after the load: no error at \\"\$cc"/,
        );
        expect(cut).not.toMatch(/no longer happens/);
        // but an entry whose longer line another entry names was fixed: it
        // no longer happens, and isn't cut short
        const fixed = namedFailuresProblem(
            ['after the load: renders P: style.markerColorDarkMode is "x"'],
            listed([
                "after the load: renders P: style.markerColor",
                "after the load: renders P: style.markerColorDarkMode",
            ]),
            where,
        );
        expect(fixed).toMatch(
            /no longer happens: remove it from fails:\n {4}"after the load: renders P: style.markerColor"$/,
        );
        expect(fixed).not.toMatch(/ends mid-name/);
        // a `.` that ends a sentence doesn't go on with a name
        expect(
            namedFailuresProblem(
                ["after step 1 (click): Error: no such component P."],
                listed(["after step 1 (click): Error: no such component P"]),
                where,
            ),
        ).toBeUndefined();
        // an entry ending at a word's end, or at a non-word character, names it
        expect(
            namedFailuresProblem(
                [shows, color, dark],
                listed([
                    "after the load: shows",
                    "after the load: renders P: style.markerColor",
                    'after the load: renders P: style.markerColorDarkMode is not sent, expected "',
                ]),
                where,
            ),
        ).toBeUndefined();
    });

    it("refuses a fence that looks like a case but isn't one, naming its line", () => {
        const fence = (info: string) =>
            casesFromMarkdown(
                [
                    "### point.coordinates: s",
                    "```" + info,
                    "name: x",
                    "doenetML: <p/>",
                    "expect: {}",
                    "```",
                ].join("\n"),
                "tags/point.md",
            );
        for (const info of ["yaml-case", "yaml cases", "yml case", "case"]) {
            expect(() => fence(info), info).toThrow(
                /tags\/point.md:2: a fence ".*" that isn't a case; a case's fence is `yaml case`/,
            );
        }
        expect(fence("yaml case")).toHaveLength(1);
        expect(fence("yaml")).toHaveLength(0);
    });

    it("refuses a reference check with shows, or with no value", () => {
        const problems = (references: unknown) =>
            caseProblems({ name: "x", doenetML: "", expect: { references } });
        expect(problems([{ ref: "$P.x", value: 1 }])).eqls([]);
        expect(problems([{ ref: "$P.x", value: 1, at: "$s" }])).eqls([]);
        expect(problems([{ ref: "$P.x", shows: "1", value: 1 }]).join()).match(
            /\$P\.x: a reference check has no shows \(it is written in a <setup>, which isn't drawn\)/,
        );
        expect(problems([{ ref: "$P.x" }])).eqls([
            "expect: $P.x checks no value",
        ]);
        expect(problems([{ value: 1 }])).eqls([
            "expect: a reference check has no ref",
        ]);
    });

    it("checks the form of showsOf", () => {
        const problems = (showsOf: unknown) =>
            caseProblems({ name: "x", doenetML: "", expect: { showsOf } });
        expect(problems([{ name: "p", shows: "(1,2)" }])).eqls([]);
        expect(problems({ name: "p", shows: "x" })).eqls([
            "expect: showsOf is not a list",
        ]);
        expect(problems([{ shows: "x" }])).eqls([
            "expect: a showsOf check has no name",
        ]);
        expect(problems([{ name: "p", shows: ["graph"] }])).eqls([
            "expect: showsOf p: shows is not text (quote it)",
        ]);
        expect(problems([{ name: "p", shows: "x", value: 1 }])).eqls([
            'expect: showsOf p: unknown key "value"',
        ]);
    });

    it("checks the form of accessibility: a list of { level, marks }, the level as the cores give it", () => {
        const problems = (accessibility: unknown) =>
            caseProblems({
                name: "x",
                doenetML: "",
                expect: { accessibility },
                steps: [{ do: "click", name: "b", expect: { accessibility } }],
            });
        expect(problems([])).eqls([]);
        expect(
            problems([
                { level: 1, marks: "<graph", code: "doenet-a0001" },
                { level: 2, marks: "<shortDescription" },
            ]),
        ).eqls([]);
        expect(problems({ level: 1, marks: "<graph" })).eqls([
            "expect: accessibility is not a list",
            "step 1's expect: accessibility is not a list",
        ]);
        expect(problems([{ level: "warning", marks: "<graph" }])[0]).eq(
            "expect: an accessibility check's level is not 1 or 2, as the cores give it",
        );
        expect(problems([{ level: 1 }])[0]).eq(
            "expect: an accessibility check has no marks",
        );
        expect(problems([{ level: 1, marks: "<graph", quotes: ["g"] }])[0]).eq(
            'expect: an accessibility check: unknown key "quotes"',
        );
        expect(problems(["<graph"])[0]).eq(
            "expect: an accessibility check is not { level, marks }",
        );
    });

    it("checks the form of a diagnostic, and refuses any other key", () => {
        const problems = (diagnostics: unknown) =>
            caseProblems({ name: "x", doenetML: "", expect: { diagnostics } });
        const ok = { level: "error", marks: "$x" };
        expect(problems([])).eqls([]);
        expect(problems([ok, { ...ok, quotes: ["$x"], code: "e1" }])).eqls([]);
        expect(problems([{ ...ok, says: "numItems" }])).eqls([
            'expect: a diagnostic: unknown key "says"',
        ]);
        expect(problems([{ ...ok, level: "err" }])).eqls([
            "expect: a diagnostic's level is not error, warning or info",
        ]);
        expect(problems([{ level: "error" }])).eqls([
            "expect: a diagnostic's marks is not text",
        ]);
        expect(problems([{ ...ok, quotes: "$x" }])).eqls([
            "expect: a diagnostic's quotes is not a list of texts",
        ]);
        expect(problems(["$x"])).eqls([
            "expect: a diagnostic is not { level, marks }",
        ]);
        expect(
            caseProblems({
                name: "x",
                doenetML: "",
                expect: { diagnostics: [ok] },
                steps: [
                    {
                        do: "load",
                        doenetML: "",
                        expect: { diagnostics: [{ ...ok, says: "y" }] },
                    },
                ],
            }),
        ).eqls(['step 1\'s expect: a diagnostic: unknown key "says"']);
        // A docs example's expectation is checked alike.
        expect(
            docsExpectationProblems({
                expect: { diagnostics: [{ ...ok, says: "y" }] },
            }),
        ).eqls(['expect: a diagnostic: unknown key "says"']);
    });

    it("checks the form of flags", () => {
        const problems = (flags: unknown) =>
            caseProblems({ name: "x", doenetML: "", expect: {}, flags });
        expect(
            problems({
                maxNumAttempts: 2,
                showCorrectness: false,
                solutionDisplayMode: "button",
                other: null,
                capped: -Infinity,
            }),
        ).eqls([]);
        expect(problems([2])).eqls([
            "flags is not a mapping from flags to values",
        ]);
        expect(problems({ maxNumAttempts: [2] })).eqls([
            "flags.maxNumAttempts is not a number, a text, a boolean or null",
        ]);
    });

    it("checks the form of a reader's style overrides", () => {
        const problems = (styleOverrides: unknown) =>
            caseProblems({
                name: "x",
                doenetML: "",
                expect: {},
                styleOverrides,
            });
        expect(
            problems({
                palette: "grayscale",
                styles: {
                    0: { textColor: "red" },
                    "12": { markerColor: "purple", lineWidth: 3 },
                },
            }),
        ).eqls([]);
        expect(problems({})).eqls([]);
        expect(problems(null)).eqls([
            "styleOverrides is not a mapping with a palette or styles",
        ]);
        expect(problems({ palette: 2, colors: {} })).eqls([
            'styleOverrides: unknown key "colors"',
            "styleOverrides: palette is not a palette's name",
        ]);
        expect(problems({ styles: [] })).eqls([
            "styleOverrides: styles is not a mapping from style numbers to values",
        ]);
        expect(
            problems({
                styles: { one: {}, "-1": { lineColor: "red" }, 2: "red" },
            }),
        ).eqls([
            "styleOverrides: styles.2 is not a mapping from style keys to values",
            'styleOverrides: styles: "one" is not a style number',
            'styleOverrides: styles: "-1" is not a style number',
        ]);
        expect(problems({ styles: { 1: { markerColor: ["red"] } } })).eqls([
            "styleOverrides: styles.1.markerColor is not a number, a text or a boolean",
        ]);
        // `markerFilled` is a reader's to give, and a boolean.
        expect(
            problems({ styles: { 1: { markerFilled: false, lineWidth: 4 } } }),
        ).eqls([]);
        // A docs example is shown as an author sees it.
        expect(
            docsExpectationProblems({
                expect: {},
                styleOverrides: { palette: "grayscale" },
            }),
        ).eqls([
            'no "styleOverrides" in an expectation: an example is shown as an author sees it, with no reader\'s style overrides',
        ]);
    });

    it("a turnPage names a page by its number", () => {
        const problems = (to: unknown) =>
            caseProblems({
                name: "x",
                doenetML: "",
                expect: {},
                steps: [{ do: "turnPage", name: "c", to, expect: {} }],
            });
        expect(problems(2)).eqls([]);
        for (const to of [undefined, "2", 1.5, null, 0, -1]) {
            expect(problems(to)).eqls([
                "step 1 (turnPage): to is not a page's number",
            ]);
        }
    });

    it("a locale is a language tag, and a docs expectation has none", () => {
        const problems = (locale: unknown) =>
            caseProblems({ name: "x", doenetML: "", expect: {}, locale });
        for (const tag of ["es", "hi-IN", "zh-Hant"]) {
            expect(problems(tag)).eqls([]);
        }
        for (const tag of ["", "not a tag", "e", 2, null, ["es"]]) {
            expect(problems(tag)).eqls(["locale is not a language tag"]);
        }
        expect(docsExpectationProblems({ expect: {}, locale: "es" })).eqls([
            'no "locale" in an expectation: an example is shown with no host\'s language',
        ]);
    });

    it("a setStyleOverrides gives its styleOverrides, or null, and nothing else does", () => {
        const problems = (step: any) =>
            caseProblems({
                name: "x",
                doenetML: "",
                expect: {},
                steps: [{ ...step, expect: {} }],
            });
        expect(
            problems({
                do: "setStyleOverrides",
                styleOverrides: { palette: "grayscale" },
            }),
        ).eqls([]);
        expect(
            problems({ do: "setStyleOverrides", styleOverrides: null }),
        ).eqls([]);
        expect(problems({ do: "setStyleOverrides" })).eqls([
            "step 1 (setStyleOverrides): no styleOverrides (null clears them)",
        ]);
        expect(
            problems({ do: "setStyleOverrides", styleOverrides: "grayscale" }),
        ).eqls([
            "step 1 (setStyleOverrides): styleOverrides is not a mapping with a palette or styles",
        ]);
        expect(
            problems({
                do: "setStyleOverrides",
                name: "P",
                styleOverrides: null,
            }),
        ).eqls([
            "step 1: a setStyleOverrides has no name: the overrides are the whole document's",
        ]);
        expect(
            problems({ do: "reload", styleOverrides: { palette: "x" } }),
        ).eqls(["step 1: only a setStyleOverrides has styleOverrides"]);
    });

    it("refuses a check of variants that isn't a number of them, their names or the one loaded", () => {
        const problems = (expect: Record<string, unknown>) =>
            caseProblems({ name: "x", doenetML: "", expect });
        expect(
            problems({ numVariants: 2, variantNames: ["a", "b"], variant: 2 }),
        ).eqls([]);
        expect(problems({ variant: "b" })).eqls([]);
        for (const [numVariants, variantNames, variant] of [
            [0, [], 0],
            ["3", "a b", 1.5],
            [2.5, ["a", 2], ""],
        ]) {
            expect(problems({ numVariants, variantNames, variant })).eqls([
                "expect: numVariants is not a whole number from 1",
                "expect: variantNames is not a list of names",
                "expect: variant is not a whole number from 1 or a name",
            ]);
        }
    });

    it("refuses a «≠a» whose «a» nothing before it writes", () => {
        const problems = (c: Record<string, unknown>) =>
            caseProblems({ name: "x", doenetML: "", ...c });
        expect(
            problems({
                expect: { shows: "«a»" },
                steps: [
                    {
                        do: "load",
                        variant: 2,
                        expect: { showsOf: [{ name: "p", shows: "«≠a»" }] },
                    },
                ],
            }),
        ).eqls([]);
        expect(problems({ expect: { shows: "«a» |«≠a»|" } })).eqls([]);
        // Whitespace aside, as the runner reads it.
        expect(problems({ expect: { shows: "«a » |«≠ a»|" } })).eqls([]);
        expect(problems({ expect: { shows: "«≠ a»" } })).eqls([
            "expect: «≠a» names «a», which nothing before it binds",
        ]);
        expect(
            problems({
                expect: { shows: "«≠a»" },
                steps: [{ do: "load", expect: { shows: "«a»" } }],
            }),
        ).eqls(["expect: «≠a» names «a», which nothing before it binds"]);
        expect(
            problems({
                expect: { shows: "«b»" },
                steps: [{ do: "load", expect: { shows: "«≠a» «a»" } }],
            }),
        ).eqls([
            "step 1's expect: «≠a» names «a», which nothing before it binds",
        ]);
    });

    it("checks the form of renders", () => {
        const problems = (renders: unknown) =>
            caseProblems({ name: "x", doenetML: "", expect: { renders } });
        expect(
            problems({
                P: {
                    kind: "point",
                    coords: [1, null],
                    label: "A",
                    movable: false,
                    style: { markerColor: "red", filled: true },
                },
            }),
        ).eqls([]);
        expect(problems([{ P: { coords: [1, 2] } }])).eqls([
            "expect: renders is not a mapping from names to fields",
        ]);
        expect(problems({ P: "(1,2)" })).eqls([
            "expect: renders P is not a mapping",
        ]);
        expect(
            problems({
                P: {
                    color: "red",
                    coords: "(1,2)",
                    style: { styleNumber: 2 },
                },
            }),
        ).eqls([
            'expect: renders P: unknown field "color"',
            "expect: renders P: coords is not a list of numbers",
            'expect: renders P: unknown style field "styleNumber"',
        ]);
        expect(problems({ P: { style: "red" } })).eqls([
            "expect: renders P: style is not a mapping",
        ]);
        expect(
            problems({
                s: {
                    endpoints: [
                        [1, 2],
                        [3, null],
                    ],
                    center: [0, 0],
                    radius: 2,
                    verticesMovable: [true, false],
                    style: { fillColor: "red", lineStyle: "dashed" },
                },
            }),
        ).eqls([]);
        expect(
            problems({
                s: {
                    endpoints: [1, 2],
                    vertices: [[1, "a"]],
                    center: [[0, 0]],
                    verticesMovable: true,
                    radius: "3",
                },
            }),
        ).eqls([
            "expect: renders s: endpoints is not a list of points, each a list of numbers",
            "expect: renders s: vertices is not a list of points, each a list of numbers",
            "expect: renders s: center is not a list of numbers",
            "expect: renders s: verticesMovable is not a list of booleans",
            "expect: renders s: radius is not a number",
        ]);
        expect(
            problems({
                f: {
                    extent: [0, null],
                    passesThrough: [
                        [1, 2],
                        [3, null],
                    ],
                },
            }),
        ).eqls([]);
        expect(problems({ f: { extent: null } })).eqls([]);
        expect(
            problems({
                f: {
                    extent: [0],
                    passesThrough: [
                        [1, "2"],
                        [null, 1],
                    ],
                },
            }),
        ).eqls([
            "expect: renders f: extent is not two numbers (null for an end at the graph's edge), or null (drawn over no x range within the graph)",
            "expect: renders f: passesThrough is not a list of points [x, y] (y null where it isn't drawn)",
        ]);
        expect(
            problems({
                f: {
                    marks: [
                        [0, 1, 2],
                        [0, 1, [2, 3]],
                        [0, 1, null],
                    ],
                },
            }),
        ).eqls([]);
        for (const marks of [3, [[0, 1]], [[0, null, 1]], [[0, 1, [2]]]]) {
            expect(problems({ f: { marks } })).eqls([
                "expect: renders f: marks is not a list of marks [x, y, mark] (a slope, upright, a vector [u, v], or null for none drawn)",
            ]);
        }
        expect(
            problems({ a: { arc: [270, 0], square: true, vertex: [0, null] } }),
        ).eqls([]);
        expect(problems({ a: { arc: null } })).eqls([]);
        expect(problems({ a: { arc: [90, null], vertex: 1 } })).eqls([
            "expect: renders a: arc is not the directions of two sides, in degrees, or null (not drawn)",
            "expect: renders a: vertex is not a list of numbers",
        ]);
        expect(
            problems({ c: { handles: ["next", "both", "none", "previous"] } }),
        ).eqls([]);
        for (const handles of ["both", ["next", "all"]]) {
            expect(problems({ c: { handles } })).eqls([
                "expect: renders c: handles is not a list of none, previous, next, both, one per point the curve goes through",
            ]);
        }
        expect(
            problems({
                t: { expanded: true, width: "50%", height: "120.5px" },
                u: { width: "10em" },
                m: { minWidth: "100px" },
                // A tabular drawn with no size written.
                v: { width: null, height: null },
            }),
        ).eqls([]);
        expect(problems({ m: { minWidth: null } })).eqls([
            'expect: renders m: minWidth is not a CSS length in px, % or em, such as "300px", "50%" or "10em"',
        ]);
        expect(
            problems({
                t: { expanded: "true", width: 300, height: "3cm" },
                m: { minWidth: "100" },
            }),
        ).eqls([
            "expect: renders t: expanded is not a boolean",
            'expect: renders t: width is not a CSS length in px, % or em, such as "300px", "50%" or "10em"',
            'expect: renders t: height is not a CSS length in px, % or em, such as "300px", "50%" or "10em"',
            'expect: renders m: minWidth is not a CSS length in px, % or em, such as "300px", "50%" or "10em"',
        ]);
    });

    it("checks the form of a graph's and a legend's renders", () => {
        const problems = (renders: unknown) =>
            caseProblems({ name: "x", doenetML: "", expect: { renders } });
        expect(
            problems({
                g: {
                    xMin: -5,
                    xAxis: false,
                    xLabel: "",
                    grid: [1, 2],
                    navigable: false,
                    navigationBar: false,
                    width: "255px",
                    aspectRatio: null,
                },
                g2: { grid: "dense" },
                lg: {
                    position: "upperright",
                    boxed: false,
                    entries: [
                        {
                            swatch: "line",
                            label: "a",
                            style: { lineColor: "red" },
                        },
                        { swatch: "marker", style: { markerStyle: "square" } },
                        { style: { filled: true, fillColor: "red" } },
                    ],
                },
            }),
        ).eqls([]);
        expect(
            problems({
                g: { grid: [1], size: "small" },
                lg: {
                    entries: [
                        "a",
                        { color: "red", style: { styleNumber: 2 } },
                        { style: "red" },
                    ],
                },
                lg2: { entries: { label: "a" } },
            }),
        ).eqls([
            "expect: renders g: grid is not a text or two numbers",
            'expect: renders g: unknown field "size"',
            "expect: renders lg: entries entry 1 is not a mapping",
            'expect: renders lg: entries entry 2: unknown field "color"',
            'expect: renders lg: entries entry 2: unknown style field "styleNumber"',
            "expect: renders lg: entries entry 3: style is not a mapping",
            "expect: renders lg2: entries is not a list",
        ]);
    });

    it("refuses a navigate step with no name, or not to four finite numbers", () => {
        const navigate = (step: Record<string, unknown>) =>
            caseProblems({
                name: "x",
                doenetML: "",
                expect: {},
                steps: [{ do: "navigate", ...step, expect: {} }],
            });
        expect(navigate({ name: "g", to: [-5, 15, -8, 12] })).eqls([]);
        expect(navigate({ to: [-5, 15, -8, 12] })).eqls([
            "step 1 (navigate) has no name",
        ]);
        for (const to of [
            undefined,
            [-5, 15, -8],
            [-5, 15, -8, "12"],
            "-5 15 -8 12",
            // A renderer sends the bounds a reader sees, never NaN or
            // infinite ones.
            [-Infinity, 15, -8, 12],
            [-5, 15, NaN, 12],
        ]) {
            expect(navigate({ name: "g", to })).eqls([
                "step 1 (navigate): to is not four finite numbers, [xMin, xMax, yMin, yMax]",
            ]);
        }
    });

    it("reads every file of cases, and every case is well formed and names known ids", () => {
        const files = readCaseFiles();
        expect(files.length).toBeGreaterThan(10);
        for (const { file, cases } of files) {
            for (const c of cases) {
                expect(caseProblems(c), `${file}: ${c.name}`).eqls([]);
                for (const id of c.principle) {
                    expect(
                        Object.prototype.hasOwnProperty.call(principles, id),
                        `${file}: ${c.name}: ${id}`,
                    ).eq(true);
                }
            }
        }
    });
});
