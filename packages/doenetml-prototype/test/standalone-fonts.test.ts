/**
 * The check of the standalone bundle's fonts that CI runs on the built
 * stylesheet (`scripts/check-standalone-size.mjs`): it fails on a stylesheet
 * that leaves out a face of the text's font, or names a file that isn't there.
 */
import { describe, expect, it } from "vitest";
import { fontFaces, fontProblems } from "../scripts/check-standalone-size.mjs";

const wanted = fontFaces(`
@font-face {
    font-family: "Open Sans";
    font-style: normal;
    font-weight: normal;
    src: url("./fonts/files/regular.woff2") format("woff2");
}
@font-face {
    font-family: "Open Sans";
    font-style: italic;
    font-weight: 700;
    src: url("./fonts/files/700italic.woff2") format("woff2");
}`);
const regular = `@font-face{font-family:Open Sans;font-style:normal;font-weight:400;src:url(./fonts/files/regular.woff2) format("woff2")}`;
const boldItalic = `@font-face{font-family:Open Sans;font-style:italic;font-weight:700;src:url(./fonts/files/700italic.woff2) format("woff2")}`;

describe("the check of the standalone bundle's fonts", () => {
    it("passes a minified stylesheet with every face and file", () => {
        expect(
            fontProblems(
                regular + boldItalic + "p{margin:0}",
                wanted,
                () => true,
            ),
        ).toEqual([]);
    });

    it("reports a face the stylesheet doesn't declare", () => {
        expect(fontProblems(regular, wanted, () => true)).toEqual([
            "style.css has no @font-face for Open Sans 700 italic, so text in it is drawn in a fallback font",
        ]);
    });

    it("reports a file that isn't there, and takes an inlined font as it is", () => {
        const inlined = `@font-face{font-family:Symbola;src:local("Symbola"),url(data:font/woff2;base64,d09G)}`;
        expect(
            fontProblems(
                regular + boldItalic + inlined,
                wanted,
                (file: string) => !file.includes("700italic"),
            ),
        ).toEqual([
            "style.css loads Open Sans 700 italic from ./fonts/files/700italic.woff2, which is not beside it",
        ]);
    });
});
