/**
 * The screening records, `docs/tags/screening/<tag>.md`: where each of the
 * JavaScript core's tests of a tag went (a case in a spec file, a principle
 * or a tag statement with no case yet, the JavaScript core's internals, a
 * duplicate, or open).
 * `./screening.test.ts` checks each record against the tests it covers and
 * against the spec files, so a record can't go stale silently. The format
 * is described in `docs/tags/README.md` ("The screening records").
 *
 * A record names the files it covers in its header, as a list after a
 * `**Covers:**` line, each a link to a test file:
 *
 * ```markdown
 * **Covers:**
 *
 * - [`point.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/point.test.ts)
 * ```
 *
 * Each covered file has a section, a `##` heading that is the same link,
 * with a table of one row per test:
 *
 * ```markdown
 * | Line | Test | Sorted as | Where | Why | Tagged with |
 * | ---- | ---- | --------- | ----- | --- | ----------- |
 * | 102 | point sugar a copy | tag spec case | `point.drag: a coordinate copied from another point` | … | point.coordinates, point.drag |
 * ```
 *
 * The "Where" cell names, each in a code span, what the category needs: a
 * case (`` `point.drag: a coordinate copied from another point` ``, a
 * statement's or a principle's id, then the case's name), a principle
 * (`` `INTERACTION-1.6` ``), another test of the same file
 * (`` `3411: point constrained to …` ``, its line and name), a format
 * feature from the README's list, or another spec (`` `<graph>` ``); an
 * issue is written as `#3284`.
 *
 * The tests of a file are read from its source with the TypeScript parser,
 * not run: an `it(…)` or `test(…)` call (`it.skip(…)` and the like
 * included) whose name is a string, with its line and its tags, the ids
 * given to `principle(…)` and the strings written beside it in `tags`.
 */
import path from "node:path";
import ts from "typescript";

/** The categories a test is sorted into, as the README defines them. */
export const SCREENING_CATEGORIES = [
    "tag spec case",
    "principle case",
    "principle, no case yet",
    "tag statement, no case yet",
    "JavaScript internals",
    "duplicate",
    "open: unstated, checkable now",
    "open: needs a format feature",
    "open: another spec",
    "open: pending a decision",
] as const;

export type ScreeningCategory = (typeof SCREENING_CATEGORIES)[number];

/** A test of a test file, as its source writes it. */
export type ScreenedTest = {
    line: number;
    name: string;
    /** The ids given to `principle(…)` and the strings in `tags`, or
     * undefined when `tags` isn't written in a form read here. */
    tags: string[] | undefined;
};

/** A row of a record's table. */
export type ScreeningRow = {
    /** The line of the record it is on, for messages. */
    recordLine: number;
    line: number;
    name: string;
    category: string;
    where: string;
    why: string;
    taggedWith: string[];
};

/** A section of a record: a covered file and its rows. */
export type ScreeningSection = {
    /** The test file, as the heading's link resolves from the record. */
    file: string;
    recordLine: number;
    rows: ScreeningRow[];
};

export type ScreeningRecord = {
    /** The test files the header names, resolved from the record. */
    covers: string[];
    sections: ScreeningSection[];
    /** What couldn't be read as a record. */
    problems: string[];
};

/** A link `[text](target)` in a line; the target, or undefined. */
function linkTarget(text: string): string | undefined {
    return /\[[^\]]*\]\(([^)\s]+)\)/.exec(text)?.[1];
}

/** The cells of a table row: split on `|` not escaped, the outer two
 * dropped, each trimmed. */
function tableCells(line: string): string[] {
    const cells: string[] = [];
    let cell = "";
    for (let i = 0; i < line.length; i++) {
        if (line[i] === "\\" && line[i + 1] === "|") {
            cell += "|";
            i++;
        } else if (line[i] === "|") {
            cells.push(cell);
            cell = "";
        } else {
            cell += line[i];
        }
    }
    cells.push(cell);
    return cells.slice(1, -1).map((c) => c.trim());
}

/** Reads a record. `recordPath` is its path, from which its links are
 * resolved. */
export function readScreeningRecord(
    markdown: string,
    recordPath: string,
): ScreeningRecord {
    const dir = path.dirname(recordPath);
    const lines = markdown.split("\n");
    const covers: string[] = [];
    const sections: ScreeningSection[] = [];
    const problems: string[] = [];
    const at = (i: number) => `${path.basename(recordPath)}:${i + 1}`;

    const coversAt = lines.findIndex((l) => /^\*\*Covers:\*\*\s*$/.test(l));
    if (coversAt === -1) {
        problems.push(
            `${path.basename(recordPath)}: no "**Covers:**" line naming the test files it covers`,
        );
    } else {
        let i = coversAt + 1;
        while (i < lines.length && lines[i].trim() === "") i++;
        for (; i < lines.length && /^- /.test(lines[i]); i++) {
            const target = linkTarget(lines[i]);
            if (target === undefined) {
                problems.push(
                    `${at(i)}: a covered file that isn't a link: ${lines[i]}`,
                );
            } else {
                covers.push(path.resolve(dir, target));
            }
        }
        if (covers.length === 0) {
            problems.push(`${at(coversAt)}: "**Covers:**" lists no file`);
        }
    }

    let section: ScreeningSection | undefined;
    for (let i = 0; i < lines.length; i++) {
        const line = lines[i];
        if (/^## /.test(line)) {
            const target = linkTarget(line);
            section = target
                ? {
                      file: path.resolve(dir, target),
                      recordLine: i + 1,
                      rows: [],
                  }
                : undefined;
            if (section) sections.push(section);
            continue;
        }
        if (/^# /.test(line)) {
            section = undefined;
            continue;
        }
        if (!line.startsWith("|")) continue;
        const cells = tableCells(line);
        if (
            cells[0] === "Line" ||
            cells.every((c) => /^:?-+:?$/.test(c) || c === "")
        ) {
            continue;
        }
        if (!section) {
            problems.push(
                `${at(i)}: a row outside a section for a covered file (a "## [\`file\`](link)" heading)`,
            );
            continue;
        }
        if (cells.length !== 6 || !/^\d+$/.test(cells[0])) {
            problems.push(
                `${at(i)}: a row isn't "| line | test | sorted as | where | why | tagged with |": ${line}`,
            );
            continue;
        }
        section.rows.push({
            recordLine: i + 1,
            line: Number(cells[0]),
            name: cells[1],
            category: cells[2],
            where: cells[3],
            why: cells[4],
            taggedWith: cells[5]
                .split(",")
                .map((t) => t.trim())
                .filter((t) => t !== ""),
        });
    }
    return { covers, sections, problems };
}

/** The format features a row may name, from the README's list: the items
 * under its `### Format features` heading, each starting with a code span. */
export function readFormatFeatures(readme: string): string[] {
    const lines = readme.split("\n");
    const start = lines.findIndex((l) => /^### Format features\s*$/.test(l));
    if (start === -1) return [];
    const features: string[] = [];
    for (let i = start + 1; i < lines.length && !/^#/.test(lines[i]); i++) {
        const m = /^- `([^`]+)`/.exec(lines[i]);
        if (m) features.push(m[1]);
    }
    return features;
}

/** The string literals among `nodes`, or undefined when one isn't. */
function literalStrings(nodes: readonly ts.Node[]): string[] | undefined {
    const strings: string[] = [];
    for (const node of nodes) {
        if (
            ts.isStringLiteral(node) ||
            ts.isNoSubstitutionTemplateLiteral(node)
        ) {
            strings.push(node.text);
        } else {
            return undefined;
        }
    }
    return strings;
}

/** The arguments of a `principle(…)` call, when `node` is one. */
function principleArgs(node: ts.Node): string[] | undefined {
    if (
        ts.isCallExpression(node) &&
        ts.isIdentifier(node.expression) &&
        node.expression.text === "principle"
    ) {
        return literalStrings(node.arguments);
    }
    return undefined;
}

/** A test's tags as its options write them: `principle(…)`, or an array of
 * `...principle(…)` and strings. Undefined when written otherwise. */
function tagsOf(options: ts.Expression | undefined): string[] | undefined {
    if (options === undefined || !ts.isObjectLiteralExpression(options)) {
        return [];
    }
    const prop = options.properties.find(
        (p): p is ts.PropertyAssignment =>
            ts.isPropertyAssignment(p) &&
            ts.isIdentifier(p.name) &&
            p.name.text === "tags",
    );
    if (!prop) return [];
    const direct = principleArgs(prop.initializer);
    if (direct) return direct;
    if (!ts.isArrayLiteralExpression(prop.initializer)) return undefined;
    const tags: string[] = [];
    for (const element of prop.initializer.elements) {
        if (ts.isSpreadElement(element)) {
            const args = principleArgs(element.expression);
            if (!args) return undefined;
            tags.push(...args);
        } else {
            const strings = literalStrings([element]);
            if (!strings) return undefined;
            tags.push(...strings);
        }
    }
    return tags;
}

/** Whether `callee` is `it`, `test`, or one of their modifiers
 * (`it.skip`, `test.fails`). */
function isTestCallee(callee: ts.Expression): boolean {
    if (ts.isIdentifier(callee)) {
        return callee.text === "it" || callee.text === "test";
    }
    return (
        ts.isPropertyAccessExpression(callee) &&
        ts.isIdentifier(callee.expression) &&
        (callee.expression.text === "it" ||
            callee.expression.text === "test") &&
        callee.name.text !== "each"
    );
}

/** The tests of a test file's source, in order, and those whose name isn't
 * a string (a template with substitutions), which a record can't list. */
export function testsInSource(
    source: string,
    fileName: string,
): { tests: ScreenedTest[]; unnamed: number[] } {
    const sf = ts.createSourceFile(
        fileName,
        source,
        ts.ScriptTarget.Latest,
        true,
        ts.ScriptKind.TS,
    );
    const tests: ScreenedTest[] = [];
    const unnamed: number[] = [];
    function visit(node: ts.Node) {
        if (ts.isCallExpression(node) && isTestCallee(node.expression)) {
            const line =
                sf.getLineAndCharacterOfPosition(node.getStart(sf)).line + 1;
            const [nameArg, options] = node.arguments;
            const name =
                nameArg !== undefined ? literalStrings([nameArg]) : undefined;
            if (name) {
                tests.push({
                    line,
                    name: name[0],
                    tags: tagsOf(
                        options !== undefined &&
                            !ts.isArrowFunction(options) &&
                            !ts.isFunctionExpression(options)
                            ? options
                            : undefined,
                    ),
                });
            } else {
                unnamed.push(line);
            }
        }
        ts.forEachChild(node, visit);
    }
    visit(sf);
    return { tests, unnamed };
}

/** What a "Where" cell names: its code spans, sorted by what they are, and
 * the issues written outside them. */
export function namesInWhere(where: string) {
    const spans = [...where.matchAll(/`([^`]+)`/g)].map((m) => m[1]);
    const outside = where.replace(/`[^`]*`/g, "");
    const idPattern = String.raw`[A-Z]+-[12]\.\d+|[a-z][A-Za-z0-9]*\.[a-z0-9]+(?:-[a-z0-9]+)*`;
    const caseRef = new RegExp(`^(${idPattern}): (.+)$`);
    const idRef = new RegExp(`^(${idPattern})$`);
    const names = {
        cases: [] as { id: string; name: string }[],
        ids: [] as string[],
        tests: [] as { line: number; name: string }[],
        others: [] as string[],
        issues: [...outside.matchAll(/#(\d+)/g)].map((m) => `#${m[1]}`),
    };
    for (const span of spans) {
        let m: RegExpExecArray | null;
        if ((m = /^(\d+): (.+)$/.exec(span))) {
            names.tests.push({ line: Number(m[1]), name: m[2] });
        } else if ((m = caseRef.exec(span))) {
            names.cases.push({ id: m[1], name: m[2] });
        } else if ((m = idRef.exec(span))) {
            names.ids.push(m[1]);
        } else {
            names.others.push(span);
        }
    }
    return names;
}

/** What the check needs besides the record: the test files' sources, the
 * known ids, the cases' names under each id and the format features. */
export type ScreeningContext = {
    /** The source of a covered test file, or undefined when there is none. */
    readTestFile(file: string): string | undefined;
    /** Each id, a principle's (`kind: "principle"`) or a tag statement's. */
    ids: Record<string, { kind: "principle" | "tag" }>;
    /** The names of the cases that check each id. */
    caseNames: Map<string, Set<string>>;
    features: string[];
};

/** Every problem of a record, as sentences; none when it holds. */
export function checkScreeningRecord(
    markdown: string,
    recordPath: string,
    context: ScreeningContext,
): string[] {
    const record = readScreeningRecord(markdown, recordPath);
    const problems = [...record.problems];
    const where = (row: ScreeningRow) =>
        `${path.basename(recordPath)}:${row.recordLine} (line ${row.line}, "${row.name}")`;

    for (const file of record.covers) {
        const n = record.sections.filter((s) => s.file === file).length;
        if (n !== 1) {
            problems.push(
                `${path.basename(recordPath)}: ${path.basename(file)} is covered, so it needs one section ("## [\`${path.basename(file)}\`](link)"), not ${n}`,
            );
        }
    }

    for (const section of record.sections) {
        const base = path.basename(section.file);
        if (!record.covers.includes(section.file)) {
            problems.push(
                `${path.basename(recordPath)}:${section.recordLine}: a section for ${base}, which "**Covers:**" doesn't list`,
            );
        }
        const source = context.readTestFile(section.file);
        if (source === undefined) {
            problems.push(
                `${path.basename(recordPath)}:${section.recordLine}: ${base} doesn't exist`,
            );
            continue;
        }
        const { tests, unnamed } = testsInSource(source, section.file);
        for (const line of unnamed) {
            problems.push(
                `${base}:${line}: a test whose name isn't a string, which a record can't list`,
            );
        }
        const byLine = new Map(tests.map((t) => [t.line, t]));
        const listed = new Map<number, ScreeningRow>();
        for (const row of section.rows) {
            if (listed.has(row.line)) {
                problems.push(
                    `${where(row)}: line ${row.line} is listed twice`,
                );
            }
            listed.set(row.line, row);
            const test = byLine.get(row.line);
            if (!test) {
                problems.push(
                    `${where(row)}: no test starts on ${base}:${row.line}`,
                );
            } else if (test.name !== row.name) {
                problems.push(
                    `${where(row)}: the test on ${base}:${row.line} is "${test.name}"`,
                );
            } else if (test.tags === undefined) {
                problems.push(
                    `${where(row)}: the test's tags aren't written as principle(…) and strings, so they can't be compared`,
                );
            } else {
                const want = [...new Set(test.tags)].sort();
                const have = [...row.taggedWith].sort();
                if (
                    want.join(", ") !== have.join(", ") ||
                    have.length !== row.taggedWith.length
                ) {
                    problems.push(
                        `${where(row)}: "Tagged with" is "${row.taggedWith.join(", ")}", but the test is tagged "${test.tags.join(", ")}"`,
                    );
                }
            }
            problems.push(
                ...rowProblems(row, context, byLine).map(
                    (p) => `${where(row)}: ${p}`,
                ),
            );
        }
        for (const test of tests) {
            if (!listed.has(test.line)) {
                problems.push(
                    `${base}:${test.line}: the test "${test.name}" isn't listed in ${path.basename(recordPath)}`,
                );
            }
        }
    }
    return problems;
}

/** The problems of a row's category and of what its "Where" names. */
function rowProblems(
    row: ScreeningRow,
    context: ScreeningContext,
    tests: Map<number, ScreenedTest>,
): string[] {
    const problems: string[] = [];
    const categories: readonly string[] = SCREENING_CATEGORIES;
    if (!categories.includes(row.category)) {
        return [
            `"${row.category}" isn't a category (${SCREENING_CATEGORIES.join("; ")})`,
        ];
    }
    const names = namesInWhere(row.where);

    // Everything named must exist, whatever the category.
    for (const { id, name } of names.cases) {
        if (!context.ids[id]) {
            problems.push(`${id} isn't a principle or a tag statement`);
        } else if (!context.caseNames.get(id)?.has(name)) {
            problems.push(`no case "${name}" checks ${id}`);
        }
    }
    for (const id of names.ids) {
        if (!context.ids[id]) {
            problems.push(`${id} isn't a principle or a tag statement`);
        }
    }
    for (const { line, name } of names.tests) {
        const test = tests.get(line);
        if (!test || test.name !== name) {
            problems.push(`no test "${name}" starts on line ${line}`);
        } else if (line === row.line) {
            problems.push(`it names itself as the test it duplicates`);
        }
    }

    const kindOf = (id: string) => context.ids[id]?.kind;
    switch (row.category as ScreeningCategory) {
        case "tag spec case":
            if (!names.cases.some((c) => kindOf(c.id) === "tag")) {
                problems.push(
                    "a tag spec case names no case of a tag statement (`tag.slug: case name`)",
                );
            }
            break;
        case "principle case":
            if (!names.cases.some((c) => kindOf(c.id) === "principle")) {
                problems.push(
                    "a principle case names no case of a principle (`FAMILY-t.n: case name`)",
                );
            }
            break;
        case "principle, no case yet":
            if (!names.ids.some((id) => kindOf(id) === "principle")) {
                problems.push(
                    "a principle with no case yet names no principle (`FAMILY-t.n`)",
                );
            }
            break;
        case "tag statement, no case yet":
            if (!names.ids.some((id) => kindOf(id) === "tag")) {
                problems.push(
                    "a tag statement with no case yet names no tag statement (`tag.slug`)",
                );
            }
            break;
        case "duplicate":
            if (names.tests.length === 0) {
                problems.push(
                    "a duplicate names no test it duplicates (`line: test name`)",
                );
            }
            break;
        case "open: needs a format feature": {
            const features = names.others.filter((o) =>
                context.features.includes(o),
            );
            if (features.length === 0) {
                problems.push(
                    `it names no format feature of the README's list (${context.features.map((f) => `\`${f}\``).join(", ")})`,
                );
            }
            break;
        }
        case "open: another spec":
            if (names.others.length === 0) {
                problems.push(
                    "it names no other spec (`<tag>`, or the principle to write)",
                );
            }
            break;
        case "open: pending a decision":
            if (names.issues.length === 0) {
                problems.push("it names no issue (`#1234`)");
            }
            break;
        case "JavaScript internals":
        case "open: unstated, checkable now":
            break;
    }
    return problems;
}
