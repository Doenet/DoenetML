import fs from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import { compile } from "@mdx-js/mdx";
import remarkMath from "remark-math";
import { dropDoenetExpectations } from "../scripts/drop-doenet-expectations";
import { wrapDoenetExample } from "../scripts/wrap-doenet-example";

/** The page `mdx` compiled with the expectations dropped, then the examples
 * wrapped, as `next.config.mjs` orders them. `remark-math` reads `$…$` and
 * `$$…$$` as math, as the site's `latex: true` does, so a page's TeX braces
 * aren't read as JavaScript expressions. */
async function compiled(mdx: string, filePath = "page.mdx") {
    return String(
        await compile(
            { value: mdx, path: filePath },
            {
                remarkPlugins: [
                    remarkMath,
                    dropDoenetExpectations,
                    wrapDoenetExample,
                ],
            },
        ),
    );
}

describe("dropDoenetExpectations", () => {
    it("drops an example's `yaml expect` block, and only that", async () => {
        const page = [
            "# Page",
            "",
            "```doenet-example",
            '<p name="p">Hello</p>',
            "```",
            "",
            "```yaml expect",
            "expect: { shows: Hello-expectation }",
            "```",
            "",
            "<div>",
            "```doenet-example",
            "<p>Inside</p>",
            "```",
            "```yaml expect",
            "expect: { shows: Inside-expectation }",
            "```",
            "</div>",
            "",
            "```yaml",
            "kept: yaml-without-expect",
            "```",
        ].join("\n");
        const out = await compiled(page);
        expect(out).toContain("DoenetExample");
        expect(out).toContain("Hello");
        expect(out).toContain("Inside");
        expect(out).not.toContain("expectation");
        expect(out).toContain("yaml-without-expect");
    });

    it("drops the blocks from the page's source, which Nextra's Copy page button copies", async () => {
        const page = [
            "# Page",
            "",
            "```doenet-example",
            "<p>Hello</p>",
            "```",
            "",
            "```yaml expect",
            "expect: { shows: Hello }",
            "```",
            "",
            "Prose.",
            "",
            "<div>",
            "  ```doenet-example",
            "  <p>Inside</p>",
            "  ```",
            "  ```yaml expect",
            "  expect: { shows: Inside }",
            "  ```",
            "</div>",
        ].join("\n");
        let source = "";
        const keepSource = () => (_tree: unknown, file: { value: unknown }) => {
            source = String(file.value);
        };
        await compile(page, {
            remarkPlugins: [dropDoenetExpectations, keepSource],
        });
        expect(source).toBe(
            [
                "# Page",
                "",
                "```doenet-example",
                "<p>Hello</p>",
                "```",
                "",
                "Prose.",
                "",
                "<div>",
                "  ```doenet-example",
                "  <p>Inside</p>",
                "  ```",
                "</div>",
            ].join("\n"),
        );
    });

    it("cuts blocks from CRLF source and at the end of the file, and keeps the lines of what follows", async () => {
        const page = [
            "```doenet-example",
            "<p>a</p>",
            "```",
            "",
            "```yaml expect",
            "expect: { shows: a }",
            "```",
            "",
            "## After", // line 9
            "",
            "```doenet-example",
            "<p>b</p>",
            "```",
            "```yaml expect",
            "expect: { shows: b }",
            "```",
        ].join("\r\n");
        let source = "";
        let headingLine = 0;
        const keepSource =
            () =>
            (
                tree: { children: { type: string; position?: any }[] },
                file: { value: unknown },
            ) => {
                source = String(file.value);
                headingLine = tree.children.find((n) => n.type === "heading")
                    ?.position?.start?.line;
            };
        await compile(page, {
            remarkPlugins: [dropDoenetExpectations, keepSource],
        });
        expect(source).toBe(
            [
                "```doenet-example",
                "<p>a</p>",
                "```",
                "",
                "## After",
                "",
                "```doenet-example",
                "<p>b</p>",
                "```",
            ].join("\r\n"),
        );
        expect(headingLine).toBe(9);
    });

    it("throws on an expectation that doesn't follow an example", async () => {
        await expect(
            compiled("Prose.\n\n```yaml expect\nexpect: {}\n```\n", "p.mdx"),
        ).rejects.toThrow(
            "p.mdx:3: an expectation (`yaml expect`) that doesn't follow an example",
        );
        await expect(
            compiled(
                "```doenet\n<p/>\n```\n\n```yaml expect\nexpect: {}\n```\n",
                "p.mdx",
            ),
        ).rejects.toThrow("p.mdx:5: an expectation");
        await expect(
            compiled(
                "```doenet-example\n<p/>\n```\n\nProse.\n\n```yaml expect\nexpect: {}\n```\n",
                "p.mdx",
            ),
        ).rejects.toThrow("p.mdx:7: an expectation");
        // a second block after one example
        await expect(
            compiled(
                "```doenet-example\n<p/>\n```\n\n```yaml expect\nexpect: {}\n```\n\n```yaml expect\nexpect: {}\n```\n",
                "p.mdx",
            ),
        ).rejects.toThrow("p.mdx:9: an expectation");
        // outside the JSX element that holds its example
        await expect(
            compiled(
                "<Callout>\n```doenet-example\n<p/>\n```\n</Callout>\n\n```yaml expect\nexpect: {}\n```\n",
                "p.mdx",
            ),
        ).rejects.toThrow("p.mdx:7: an expectation");
    });

    it("the pages with expectations build without them", async () => {
        const content = path.resolve(import.meta.dirname, "../content");
        const pages: string[] = [];
        const walk = (dir: string) => {
            for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
                const full = path.join(dir, entry.name);
                if (entry.isDirectory()) walk(full);
                else if (
                    entry.name.endsWith(".mdx") &&
                    fs.readFileSync(full, "utf8").includes("```yaml expect")
                ) {
                    pages.push(full);
                }
            }
        };
        walk(content);
        expect(pages.length).toBeGreaterThan(0);
        for (const page of pages) {
            const out = await compiled(fs.readFileSync(page, "utf8"), page);
            expect(out, page).not.toMatch(/yaml expect|language-yaml/);
        }
    });
});
