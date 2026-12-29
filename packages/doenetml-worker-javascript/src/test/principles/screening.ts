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
 * included), and an `it.each(table)(…)`, `test.for(table)(…)` or
 * `it.skipIf(condition)(…)` call as one test, with its line, its name and its tags, the ids given to
 * `principle(…)` and the strings written beside it in `tags`.
 *
 * A name is a string's text, or, for a template with substitutions, the
 * template's source between its backticks, `${…}` kept as written
 * (`sourceText`), or, for a variable (an identifier, as in
 * `for (const name of names) it(name, …)`), the variable's name as written.
 * Tags written as a `const` of the file (`DIAG4.tags`), whose name the file
 * binds nowhere else, are read through it; tags written any other way are
 * compared as written.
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
    /** A string's text, a template's source between its backticks, or a
     * variable's name as written. */
    name: string;
    /** The ids given to `principle(…)` and the strings in `tags`, or, when
     * they aren't written in a form read here, the expression as written
     * (`sourceText`): the `tags` value, or the options when no `tags` can be
     * found in them. */
    tags: string[] | { asWritten: string };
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
    /** The "Tagged with" cell, split on commas. */
    taggedWith: string[];
    /** The "Tagged with" cell whole, for tags compared as written. */
    taggedWithCell: string;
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

/** A link `[text](target)` in a line; the target, or undefined. A space in
 * the target is written `%20`, and decoded here. */
function linkTarget(text: string): string | undefined {
    const target = /\[[^\]]*\]\(([^)\s]+)\)/.exec(text)?.[1];
    return target?.replaceAll("%20", " ");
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
            taggedWithCell: cells[5],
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

/** A node's source as a row writes it: each line break, with the
 * indentation around it, one space. (A `|` in it is written `\|` in the
 * row, which `tableCells` reads back.) */
export function sourceText(node: ts.Node, sf: ts.SourceFile): string {
    return node.getText(sf).replace(/\s*\n\s*/g, " ");
}

/** A test's name: a string's text, a template's source between its
 * backticks, a variable's name as written (`name` for `it(name, …)`), a
 * variable's property as written (`row.name` for `it(row.name, …)`), or a
 * conditional whose two branches are each a name, as written
 * (`` gap ? `${title} [gap: ${gap}]` : title ``). Undefined when it is none
 * of these. */
function nameOf(
    node: ts.Node | undefined,
    sf: ts.SourceFile,
): string | undefined {
    if (node === undefined) return undefined;
    // a name written with a type (`what as string`) is the name inside it
    if (ts.isExpression(node)) node = bare(node);
    if (ts.isConditionalExpression(node)) {
        return nameOf(node.whenTrue, sf) !== undefined &&
            nameOf(node.whenFalse, sf) !== undefined
            ? sourceText(node, sf)
            : undefined;
    }
    if (ts.isTemplateExpression(node)) {
        return sourceText(node, sf).slice(1, -1);
    }
    if (ts.isIdentifier(node)) return node.text;
    if (isPropertyChain(node)) return sourceText(node, sf);
    return literalStrings([node])?.[0];
}

/** A variable's property, as `row.name` or `case_.data.title`: names and
 * dots only, no index, call or `?.`. */
function isPropertyChain(node: ts.Node): boolean {
    while (ts.isPropertyAccessExpression(node)) {
        if (node.questionDotToken !== undefined) return false;
        if (!ts.isIdentifier(node.name)) return false;
        node = node.expression;
    }
    return ts.isIdentifier(node);
}

/** `node` without parentheses, `as …` and `satisfies …`. */
function bare(node: ts.Expression): ts.Expression {
    while (
        ts.isParenthesizedExpression(node) ||
        ts.isAsExpression(node) ||
        ts.isSatisfiesExpression(node)
    ) {
        node = node.expression;
    }
    return node;
}

/** The `const` declarations of a file with an initializer, by name. A name
 * the file binds anywhere else too (another declaration, in any scope, a
 * loop's `const`, a parameter, a destructured name, a function, a class or
 * an import) is left out, since a use of it may not be the `const`. */
function constsOf(sf: ts.SourceFile): Map<string, ts.Expression> {
    const consts = new Map<string, ts.Expression | null>();
    function bind(name: ts.Node | undefined, value: ts.Expression | null) {
        if (name === undefined || !ts.isIdentifier(name)) return;
        consts.set(name.text, consts.has(name.text) ? null : value);
    }
    function visit(node: ts.Node) {
        if (ts.isVariableDeclaration(node)) {
            const isConst =
                ts.isVariableDeclarationList(node.parent) &&
                (node.parent.flags & ts.NodeFlags.Const) !== 0;
            bind(
                node.name,
                isConst && node.initializer ? node.initializer : null,
            );
        } else if (
            ts.isParameter(node) ||
            ts.isBindingElement(node) ||
            ts.isFunctionDeclaration(node) ||
            ts.isFunctionExpression(node) ||
            ts.isClassDeclaration(node) ||
            ts.isClassExpression(node) ||
            ts.isImportClause(node) ||
            ts.isImportSpecifier(node) ||
            ts.isNamespaceImport(node) ||
            ts.isImportEqualsDeclaration(node) ||
            ts.isEnumDeclaration(node) ||
            ts.isModuleDeclaration(node)
        ) {
            bind(node.name, null);
        }
        ts.forEachChild(node, visit);
    }
    visit(sf);
    return new Map(
        [...consts].filter((e): e is [string, ts.Expression] => e[1] !== null),
    );
}

/** What an expression is, through the file's `const`s: an identifier is
 * its initializer, `X.p` the property `p` written in the object `X` is.
 * The expression itself when it is neither. */
function resolve(
    node: ts.Expression,
    consts: Map<string, ts.Expression>,
    depth = 0,
): ts.Expression {
    node = bare(node);
    if (depth > 10) return node;
    if (ts.isIdentifier(node) && consts.has(node.text)) {
        return resolve(consts.get(node.text)!, consts, depth + 1);
    }
    if (ts.isPropertyAccessExpression(node)) {
        const object = resolve(node.expression, consts, depth + 1);
        if (ts.isObjectLiteralExpression(object)) {
            const value = propertyOf(object, node.name.text);
            if (value) return resolve(value, consts, depth + 1);
        }
    }
    return node;
}

/** The value written for `name` in an object literal: the last property of
 * that name. */
function propertyOf(
    object: ts.ObjectLiteralExpression,
    name: string,
): ts.Expression | undefined {
    for (const p of [...object.properties].reverse()) {
        if (
            ts.isPropertyAssignment(p) &&
            (ts.isIdentifier(p.name) || ts.isStringLiteral(p.name)) &&
            p.name.text === name
        ) {
            return p.initializer;
        }
    }
    return undefined;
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

/** A `tags` value: `principle(…)`, or an array of `...principle(…)` and
 * strings, read through the file's `const`s. Undefined when written
 * otherwise. */
function tagsValue(
    value: ts.Expression,
    consts: Map<string, ts.Expression>,
): string[] | undefined {
    value = resolve(value, consts);
    const direct = principleArgs(value);
    if (direct) return direct;
    if (!ts.isArrayLiteralExpression(value)) return undefined;
    const tags: string[] = [];
    for (const element of value.elements) {
        if (ts.isSpreadElement(element)) {
            const spread = tagsValue(element.expression, consts);
            if (!spread) return undefined;
            tags.push(...spread);
        } else {
            const strings = literalStrings([resolve(element, consts)]);
            if (!strings) return undefined;
            tags.push(...strings);
        }
    }
    return tags;
}

/** A test's tags as its options write them. The options are an object,
 * written or a `const` of the file; its `tags` is the last one written in
 * it or in an object spread into it (`{ ...DIAG4, tags: DIAG4.tags }`), and
 * is read by `tagsValue`. No `tags` is no tags. When the `tags`, or an
 * object spread after the last `tags`, can't be read, the tags are the
 * expression as written: the `tags` value, or the options. */
function tagsOf(
    options: ts.Expression | undefined,
    sf: ts.SourceFile,
    consts: Map<string, ts.Expression>,
): ScreenedTest["tags"] {
    // A number there is a timeout (`it(name, 1000, fn)`), not options.
    if (options === undefined || ts.isNumericLiteral(options)) return [];
    const asWritten = (node: ts.Node) => ({ asWritten: sourceText(node, sf) });
    /** The `tags` of an object: the value, none (null), or unreadable. */
    function tagsIn(
        node: ts.Expression,
        depth = 0,
    ): ts.Expression | null | undefined {
        const object = resolve(node, consts);
        if (!ts.isObjectLiteralExpression(object) || depth > 10) {
            return undefined;
        }
        for (const p of [...object.properties].reverse()) {
            if (ts.isSpreadAssignment(p)) {
                const inner = tagsIn(p.expression, depth + 1);
                if (inner !== null) return inner;
            } else if (
                ts.isPropertyAssignment(p) &&
                (ts.isIdentifier(p.name) || ts.isStringLiteral(p.name)) &&
                p.name.text === "tags"
            ) {
                return p.initializer;
            } else if (
                ts.isShorthandPropertyAssignment(p) &&
                p.name.text === "tags"
            ) {
                return p.name;
            }
        }
        return null;
    }
    const value = tagsIn(options);
    if (value === null) return [];
    if (value === undefined) return asWritten(options);
    return tagsValue(value, consts) ?? asWritten(value);
}

/** The modifiers of `it` that make a test from an argument
 * (`it.each(table)`, `it.skipIf(condition)`): the call they return is the
 * test. */
const TEST_MAKERS = ["each", "for", "skipIf", "runIf"];

/** Whether `callee` is `it`, `test`, or one of their modifiers
 * (`it.skip`, `test.fails`), but not a maker (`it.each`). */
function isTestCallee(callee: ts.Expression): boolean {
    if (ts.isIdentifier(callee)) {
        return callee.text === "it" || callee.text === "test";
    }
    return (
        ts.isPropertyAccessExpression(callee) &&
        ts.isIdentifier(callee.expression) &&
        (callee.expression.text === "it" ||
            callee.expression.text === "test") &&
        !TEST_MAKERS.includes(callee.name.text)
    );
}

/** Whether `callee` is a maker's call, `it.each(table)`, `test.for(table)`
 * or `it.skipIf(condition)` (or `it.skip.each(table)`, or with a tagged
 * template table), whose own call is one test. */
function isEachCallee(callee: ts.Expression): boolean {
    const maker = ts.isCallExpression(callee)
        ? callee.expression
        : ts.isTaggedTemplateExpression(callee)
          ? callee.tag
          : undefined;
    return (
        maker !== undefined &&
        ts.isPropertyAccessExpression(maker) &&
        TEST_MAKERS.includes(maker.name.text) &&
        isTestCallee(maker.expression)
    );
}

/** The tests of a test file's source, in order, and those whose name is
 * neither a string, a template, a variable, a variable's property nor a
 * conditional of them (`names[0]`, say), which a record can't list. */
export function testsInSource(
    source: string,
    fileName: string,
): { tests: ScreenedTest[]; unnamed: number[] } {
    const sf = ts.createSourceFile(
        fileName,
        source,
        ts.ScriptTarget.Latest,
        true,
        fileName.endsWith(".tsx") ? ts.ScriptKind.TSX : ts.ScriptKind.TS,
    );
    const consts = constsOf(sf);
    const tests: ScreenedTest[] = [];
    const unnamed: number[] = [];
    function visit(node: ts.Node) {
        if (
            ts.isCallExpression(node) &&
            (isTestCallee(node.expression) || isEachCallee(node.expression))
        ) {
            const line =
                sf.getLineAndCharacterOfPosition(node.getStart(sf)).line + 1;
            const [nameArg, options] = node.arguments;
            const name = nameOf(nameArg, sf);
            if (name !== undefined) {
                tests.push({
                    line,
                    name,
                    tags: tagsOf(
                        options !== undefined &&
                            !ts.isArrowFunction(options) &&
                            !ts.isFunctionExpression(options)
                            ? options
                            : undefined,
                        sf,
                        consts,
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
    // A code span opens and closes with the same number of backticks, so a
    // test name with a backtick in it is written in ``…`` (one space inside
    // each end, as markdown strips, when the name starts or ends with one).
    const codeSpan = /(?<!`)(`+)(?!`)([\s\S]*?[^`])\1(?!`)/g;
    const spans = [...where.matchAll(codeSpan)].map((m) =>
        /^ [\s\S]* $/.test(m[2]) && m[2].trim() !== ""
            ? m[2].slice(1, -1)
            : m[2],
    );
    const outside = where.replace(codeSpan, "");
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
                `${base}:${line}: a test whose name isn't a string, a template, a variable, a variable's property or a conditional of them, which a record can't list`,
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
            } else if (test.name.trim() !== row.name) {
                // (spaces at a name's ends can't be written in a table's cell)
                problems.push(
                    `${where(row)}: the test on ${base}:${row.line} is "${test.name}"`,
                );
            } else if (!Array.isArray(test.tags)) {
                if (row.taggedWithCell !== test.tags.asWritten) {
                    problems.push(
                        `${where(row)}: "Tagged with" is "${row.taggedWithCell}", but the test's tags can't be read, so it is the expression as written: "${test.tags.asWritten}"`,
                    );
                }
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

/**
 * Which test files need a record. A test file is a `*.test.ts` or
 * `*.test.tsx` under `src/test/`, named here by its path from there. Every
 * one needs a record, except those below, each with why: a folder (ending
 * in `/`) or a file. A new test file needs a record, or a line on the
 * allowlist of files not yet screened, by default.
 */
export const NOT_SCREENED: readonly { path: string; why: string }[] = [
    {
        path: "principles/",
        why: "the runner of the spec files' cases and the screening check, with their self-tests",
    },
    {
        path: "docsExamples/",
        why: "the runner of the docs examples and their expectations",
    },
    {
        path: "headless/",
        why: "tests the JavaScript core's HeadlessCore, through which the cases run",
    },
    {
        path: "pretext/",
        why: "the PreTeXt export through the core API, compared between the cores, which no tag spec states",
    },
    {
        path: "perf/",
        why: "the census and the perf bench: costs, not behavior",
    },
    { path: "drag-bench.test.ts", why: "a profiling instrument" },
    { path: "memory-bench.test.ts", why: "a profiling instrument" },
    ...[
        "baseComponent/blockerOrder.test.ts",
        "baseComponent/circularCheckMarks.test.ts",
        "utils/attributes.test.ts",
        "utils/calcStartEndIdx.test.ts",
        "utils/componentIndices.test.ts",
        "utils/compositeExpander.test.ts",
        "utils/copy.test.ts",
        "utils/processQueueExclusive.test.ts",
    ].map((path) => ({
        path,
        why: "loads no document: it calls a module of the JavaScript core (or math-expressions) directly, so all it checks is the JavaScript core's internals",
    })),
];

/** Whether an entry of `NOT_SCREENED` (a folder ending in `/`, or a file)
 * names a test file, both from `src/test/`. */
function notScreenedMatches(entry: string, file: string): boolean {
    return entry.endsWith("/") ? file.startsWith(entry) : file === entry;
}

/** The allowlist of test files not yet screened: one path from `src/test/`
 * per line; a blank line, or one starting with `#`, is no entry. */
export function readUnscreened(text: string): { file: string; line: number }[] {
    return text
        .split("\n")
        .map((l, i) => ({ file: l.trim(), line: i + 1 }))
        .filter((e) => e.file !== "" && !e.file.startsWith("#"));
}

/** What the coverage check reads. Paths are absolute. */
export type ScreeningCoverageInput = {
    /** The folder the test files, the allowlist and `NOT_SCREENED` are
     * written from (`src/test/`). */
    testDir: string;
    /** Every test file under it. */
    testFiles: string[];
    notScreened: readonly { path: string; why: string }[];
    /** The allowlist's text, and its name for messages. */
    unscreened: { name: string; text: string };
    records: { path: string; markdown: string }[];
    readTestFile(file: string): string | undefined;
};

/**
 * That every test of every test file the rule covers is listed in exactly
 * one record, unless its file is on the allowlist of files not yet
 * screened; and that the allowlist and `NOT_SCREENED` name only test files
 * that exist and need it. Each record is checked against its own files by
 * `checkScreeningRecord`; this checks what no one record can see. Every
 * problem, as sentences; none when it holds.
 */
export function checkScreeningCoverage(
    input: ScreeningCoverageInput,
): string[] {
    const problems: string[] = [];
    const rel = (file: string) =>
        path.relative(input.testDir, file).split(path.sep).join("/");
    const testFiles = input.testFiles.map(rel);
    const isNotScreened = (file: string) =>
        input.notScreened.some((e) => notScreenedMatches(e.path, file));

    for (const entry of input.notScreened) {
        if (!testFiles.some((f) => notScreenedMatches(entry.path, f))) {
            problems.push(
                `NOT_SCREENED names ${entry.path}, which is no test file or folder of test files`,
            );
        }
    }

    // What each record covers, and the records that list each test.
    const coveredBy = new Map<string, string[]>();
    const listedIn = new Map<string, string[]>();
    for (const { path: recordPath, markdown } of input.records) {
        const name = path.basename(recordPath);
        const record = readScreeningRecord(markdown, recordPath);
        for (const file of new Set(record.covers)) {
            const f = rel(file);
            coveredBy.set(f, [...(coveredBy.get(f) ?? []), name]);
        }
        for (const section of record.sections) {
            for (const row of section.rows) {
                const key = `${rel(section.file)}:${row.line}`;
                const where = listedIn.get(key) ?? [];
                if (!where.includes(name)) where.push(name);
                listedIn.set(key, where);
            }
        }
    }

    const unscreened = new Map<string, number>();
    for (const { file, line } of readUnscreened(input.unscreened.text)) {
        const at = `${input.unscreened.name}:${line}`;
        if (unscreened.has(file)) {
            problems.push(
                `${at}: ${file} is listed twice (line ${unscreened.get(file)} too)`,
            );
            continue;
        }
        unscreened.set(file, line);
        if (!testFiles.includes(file)) {
            problems.push(`${at}: ${file} is no test file`);
        } else if (isNotScreened(file)) {
            problems.push(
                `${at}: ${file} needs no record (NOT_SCREENED), so it isn't listed`,
            );
        } else if (coveredBy.has(file)) {
            problems.push(
                `${at}: ${file} has a record (${coveredBy.get(file)!.join(", ")}), so it leaves the list`,
            );
        }
    }

    for (const [file, records] of coveredBy) {
        if (isNotScreened(file)) {
            problems.push(
                `${records.join(", ")}: covers ${file}, which needs no record (NOT_SCREENED)`,
            );
        }
    }

    for (const file of testFiles) {
        if (isNotScreened(file) || unscreened.has(file)) continue;
        if (!coveredBy.has(file)) {
            problems.push(
                `${file} has no screening record and isn't on ${input.unscreened.name}`,
            );
            continue;
        }
        const source = input.readTestFile(path.join(input.testDir, file));
        if (source === undefined) continue;
        for (const test of testsInSource(source, file).tests) {
            const where = listedIn.get(`${file}:${test.line}`) ?? [];
            if (where.length === 0) {
                problems.push(
                    `${file}:${test.line}: the test "${test.name}" is listed in no record`,
                );
            } else if (where.length > 1) {
                problems.push(
                    `${file}:${test.line}: the test "${test.name}" is listed in ${where.length} records (${where.join(", ")}), not one`,
                );
            }
        }
    }
    return problems;
}
