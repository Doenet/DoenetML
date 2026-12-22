/**
 * No hard-coded English in what the renderers draw (#2930): their words go
 * through `@doenet/i18n` (`useT`, `useContentT` in `src/i18n.tsx`), whose
 * keys `npm run lint:i18n` checks against the catalogs.
 *
 * Read off each renderer's syntax tree: the text of JSX, a string written
 * as a JSX child (`{"Next"}`, `{label ?? "Next"}`), and the attributes that
 * name or describe an element (`aria-label`, `title`, …), wherever their
 * value is literal English. A string inside a translator call is its
 * English fallback and passes.
 */
import { describe, expect, it } from "vitest";
import * as fs from "node:fs";
import * as path from "node:path";
import ts from "typescript";

const RENDERERS = path.join(__dirname, "../src/renderers/doenet");
/** The prototype's own editor (`EditorViewer`) and its parts. */
const EDITOR = path.join(__dirname, "../src/editor");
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
    const check = (expr: ts.Expression) => {
        for (const literal of literalStrings(expr)) {
            const text = textOf(literal);
            if (!WORDS.test(text) || insideTranslatorCall(literal)) continue;
            report(literal, text);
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
        } else if (
            ts.isJsxAttribute(node) &&
            WORDED_ATTRIBUTES.has(node.name.getText()) &&
            node.initializer
        ) {
            if (ts.isStringLiteral(node.initializer)) {
                check(node.initializer);
            } else if (
                ts.isJsxExpression(node.initializer) &&
                node.initializer.expression
            ) {
                check(node.initializer.expression);
            }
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
