// @vitest-environment jsdom
import React from "react";
import { describe, expect, it } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import { EN_CHROME_TRANSLATOR } from "@doenet/i18n";
import { getMediaLicenseDisplay } from "@doenet/utils";
import { renderImageAttribution } from "../src/renderers/doenet/_image-attribution";

/** The attribution's text, as a reader sees it. */
function text(args: Partial<Parameters<typeof renderImageAttribution>[0]>) {
    const node = renderImageAttribution({
        t: EN_CHROME_TRANSLATOR,
        idPrefix: "im",
        ...args,
    });
    if (!node) return null;
    const div = document.createElement("div");
    div.innerHTML = renderToStaticMarkup(<>{node}</>);
    return div.textContent;
}

const label = (code: string) => getMediaLicenseDisplay(code)!.label;

describe("an image's attribution, in DoenetViewer's English", () => {
    it("is nothing with no author and no license", () => {
        expect(text({})).toBeNull();
    });

    it("credits an author alone", () => {
        expect(text({ authorName: "A. Author" })).toBe("Image by A. Author.");
    });

    it("names a titled work, its author and a Creative Commons license", () => {
        expect(
            text({
                imageName: "Sunset",
                authorName: "A. Author",
                licenseCodes: ["CC-BY-SA"],
            }),
        ).toBe(
            `\u201CSunset\u201D by A. Author is licensed under a ${label("CC-BY-SA")} license.`,
        );
    });

    it("joins a dual license with or", () => {
        expect(text({ licenseCodes: ["CC-BY", "GFDL"] })).toBe(
            `Image is licensed under a ${label("CC-BY")} license or the ${label("GFDL")}.`,
        );
    });

    it("puts a public-domain work in the public domain", () => {
        expect(text({ licenseCodes: ["CC0"] })).toBe(
            `Image is in the public domain (${label("CC0")}).`,
        );
    });

    it("links the work, the author and the license", () => {
        const node = renderImageAttribution({
            t: EN_CHROME_TRANSLATOR,
            idPrefix: "im",
            originalUrl: "http://example.com/original",
            authorName: "A. Author",
            authorUrl: "http://example.com/author",
            licenseCodes: ["CC-BY"],
        });
        const html = renderToStaticMarkup(<>{node}</>);
        expect(html).toContain('href="http://example.com/original"');
        expect(html).toContain('href="http://example.com/author"');
        expect(html).toContain('id="im-attribution"');
        expect(html).not.toMatch(/[\uE000\uE001]/);
    });
});
