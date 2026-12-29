/**
 * No hard-coded English in what the renderers draw (#2930): their words go
 * through `@doenet/i18n` (`useT`, `useContentT` in `src/i18n.tsx`), whose
 * keys `npm run lint:i18n` checks against the catalogs.
 *
 * Read off each renderer's syntax tree: the text of JSX, a string written
 * as a JSX child (`{"Next"}`, `{label ?? "Next"}`), and the attributes that
 * name or describe an element (`aria-label`, `title`, …), wherever their
 * value is literal English; and, read as a sentence (a capitalized word
 * and another), a string given to any other attribute (`label="Check
 * Work"`) or returned (`return "Not loaded."`), since a prop or a message
 * reaches the reader too. A string inside a translator call is its English
 * fallback and passes, and so do the attributes that name no words: test
 * ids, classes, keys and the like (`NAMELESS_ATTRIBUTES`).
 */
import { describe, expect, it } from "vitest";
import * as fs from "node:fs";
import * as path from "node:path";
import ts from "typescript";

const RENDERERS = path.join(__dirname, "../src/renderers/doenet");
/** The prototype's own editor (`EditorViewer`) and its parts. */
const EDITOR = path.join(__dirname, "../src/editor");
/** The whole prototype: what the tests above leave out (the viewer, its
 * state and messages, the other renderers) is read here. */
const SRC = path.join(__dirname, "../src");
/** The graph's controls panel (#3345) and its parts. */
const GRAPH_CONTROLS = path.join(RENDERERS, "graph-controls");

/** Attributes whose words a reader hears or sees. */
const WORDED_ATTRIBUTES = new Set([
    "aria-label",
    "aria-description",
    "aria-roledescription",
    "aria-valuetext",
    "title",
    "alt",
    "placeholder",
]);

/** Attributes whose strings are names for code or tests, not words. */
const NAMELESS_ATTRIBUTES = new Set([
    "className",
    "id",
    "key",
    "type",
    "role",
    "name",
    "htmlFor",
    "href",
    "src",
    "testPrefix",
]);

function namesNoWords(attribute: string): boolean {
    return NAMELESS_ATTRIBUTES.has(attribute) || attribute.startsWith("data-");
}

/** A sentence's start: a capitalized word, then another. */
const SENTENCE = /^\s*[A-Z][a-z']*[ ,]+[A-Za-z]/;

/** English: two letters in a row, outside an HTML entity (`&ldquo;`).
 * Symbols (`ℝ`, `‹`, `−`), digits and punctuation are not words. */
const LETTERS = /[A-Za-z]{2,}/;
const WORDS = {
    test: (text: string) => LETTERS.test(text.replace(/&\w+;/g, "")),
};

function isTranslatorCall(node: ts.Node): boolean {
    return (
        ts.isCallExpression(node) &&
        ts.isIdentifier(node.expression) &&
        (node.expression.text === "t" || node.expression.text === "translate")
    );
}

function insideTranslatorCall(node: ts.Node): boolean {
    for (let n: ts.Node | undefined = node.parent; n; n = n.parent) {
        if (isTranslatorCall(n)) return true;
        if (ts.isJsxElement(n) || ts.isJsxSelfClosingElement(n)) return false;
    }
    return false;
}

/** The literal strings an expression can evaluate to, past `??`, `||`,
 * `?:` and template literals' text. */
function literalStrings(expr: ts.Expression): ts.Node[] {
    if (ts.isParenthesizedExpression(expr)) {
        return literalStrings(expr.expression);
    }
    if (ts.isStringLiteral(expr) || ts.isNoSubstitutionTemplateLiteral(expr)) {
        return [expr];
    }
    if (ts.isTemplateExpression(expr)) {
        return [expr.head, ...expr.templateSpans.map((span) => span.literal)];
    }
    if (ts.isConditionalExpression(expr)) {
        return [
            ...literalStrings(expr.whenTrue),
            ...literalStrings(expr.whenFalse),
        ];
    }
    if (
        ts.isBinaryExpression(expr) &&
        (expr.operatorToken.kind === ts.SyntaxKind.QuestionQuestionToken ||
            expr.operatorToken.kind === ts.SyntaxKind.BarBarToken)
    ) {
        return [...literalStrings(expr.left), ...literalStrings(expr.right)];
    }
    return [];
}

function textOf(node: ts.Node): string {
    if (
        ts.isStringLiteral(node) ||
        ts.isNoSubstitutionTemplateLiteral(node) ||
        ts.isTemplateHead(node) ||
        ts.isTemplateMiddle(node) ||
        ts.isTemplateTail(node)
    ) {
        return node.text;
    }
    return node.getText();
}

/** The English a renderer file draws, as `line: text`. */
export function hardCodedEnglish(file: string, source: string): string[] {
    const sf = ts.createSourceFile(
        file,
        source,
        ts.ScriptTarget.Latest,
        true,
        ts.ScriptKind.TSX,
    );
    const found: string[] = [];
    const report = (node: ts.Node, text: string) => {
        const { line } = sf.getLineAndCharacterOfPosition(node.getStart());
        found.push(`${path.basename(file)}:${line + 1}: ${text.trim()}`);
    };
    const check = (
        expr: ts.Expression,
        words: { test: (text: string) => boolean } = WORDS,
    ) => {
        for (const literal of literalStrings(expr)) {
            const text = textOf(literal);
            if (!words.test(text) || insideTranslatorCall(literal)) continue;
            report(literal, text);
        }
    };
    const checkAttribute = (node: ts.JsxAttribute, words: typeof WORDS) => {
        if (!node.initializer) return;
        if (ts.isStringLiteral(node.initializer)) {
            check(node.initializer, words);
        } else if (
            ts.isJsxExpression(node.initializer) &&
            node.initializer.expression
        ) {
            check(node.initializer.expression, words);
        }
    };
    const visit = (node: ts.Node) => {
        if (ts.isJsxText(node) && WORDS.test(node.text)) {
            report(node, node.text);
        } else if (
            ts.isJsxExpression(node) &&
            node.expression &&
            (ts.isJsxElement(node.parent) || ts.isJsxFragment(node.parent))
        ) {
            check(node.expression);
        } else if (ts.isJsxAttribute(node)) {
            const attribute = node.name.getText();
            if (WORDED_ATTRIBUTES.has(attribute)) {
                checkAttribute(node, WORDS);
            } else if (!namesNoWords(attribute)) {
                checkAttribute(node, SENTENCE);
            }
        } else if (ts.isReturnStatement(node) && node.expression) {
            check(node.expression, SENTENCE);
        } else if (
            ts.isPropertyAssignment(node) &&
            ts.isStringLiteral(node.name) &&
            WORDED_ATTRIBUTES.has(node.name.text)
        ) {
            // `innerProps={{ "aria-label": … }}`
            check(node.initializer);
        }
        ts.forEachChild(node, visit);
    };
    visit(sf);
    return found;
}

describe("the renderers' UI strings (#2930)", () => {
    it("leave none in the prototype's editor", () => {
        const found = fs
            .readdirSync(EDITOR, { recursive: true, encoding: "utf-8" })
            .filter((name) => name.endsWith(".tsx"))
            .flatMap((name) => {
                const file = path.join(EDITOR, name);
                return hardCodedEnglish(
                    path.join("editor", name),
                    fs.readFileSync(file, "utf-8"),
                );
            });
        expect(found).toEqual([]);
    });

    it("leave none in the graph's controls panel", () => {
        const found = fs
            .readdirSync(GRAPH_CONTROLS, { recursive: true, encoding: "utf-8" })
            .filter((name) => name.endsWith(".tsx"))
            .flatMap((name) => {
                const file = path.join(GRAPH_CONTROLS, name);
                return hardCodedEnglish(
                    path.join("graph-controls", name),
                    fs.readFileSync(file, "utf-8"),
                );
            });
        expect(found).toEqual([]);
    });

    it("draw no hard-coded English", () => {
        const found = fs
            .readdirSync(RENDERERS)
            .filter((name) => name.endsWith(".tsx"))
            .flatMap((name) => {
                const file = path.join(RENDERERS, name);
                return hardCodedEnglish(file, fs.readFileSync(file, "utf-8"));
            });
        expect(found).toEqual([]);
    });

    it("leave none in the rest of the prototype", () => {
        const readAbove = (name: string) =>
            name.startsWith("editor" + path.sep) ||
            name.startsWith(
                path.join("renderers", "doenet", "graph-controls"),
            ) ||
            (path.dirname(name) === path.join("renderers", "doenet") &&
                name.endsWith(".tsx"));
        const found = fs
            .readdirSync(SRC, { recursive: true, encoding: "utf-8" })
            .filter(
                (name) =>
                    /\.tsx?$/.test(name) &&
                    !name.endsWith(".d.ts") &&
                    !readAbove(name),
            )
            .flatMap((name) =>
                hardCodedEnglish(
                    name,
                    fs.readFileSync(path.join(SRC, name), "utf-8"),
                ),
            );
        expect(found).toEqual([]);
    });

    it("finds sentences given to other attributes or returned", () => {
        const found = hardCodedEnglish(
            "probe.tsx",
            `const A = () => <Button label={x ?? "Check Work"} data-test="Next Variant" className="Big Box" kind="primary" />;
            function m(e) {
                if (!e) return t("k", undefined, "Fine as it is.");
                return e.message || "The document could not be loaded.";
            }`,
        );
        expect(found).toEqual([
            "probe.tsx:1: Check Work",
            "probe.tsx:4: The document could not be loaded.",
        ]);
    });

    it("finds English in JSX text, worded attributes and JSX strings", () => {
        const found = hardCodedEnglish(
            "probe.tsx",
            `const A = () => (
                <div title="Zoom In" aria-label={open ? "Hide" : t("k", undefined, "Show")}>
                    Drag from here {label ?? "Next"} {t("x", undefined, "Fine")}
                    &ldquo;ℝ&rdquo;
                </div>
            );`,
        );
        expect(found).toEqual([
            "probe.tsx:2: Zoom In",
            "probe.tsx:2: Hide",
            "probe.tsx:3: Drag from here",
            "probe.tsx:3: Next",
        ]);
    });
});
