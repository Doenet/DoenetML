import { readFileSync } from "node:fs";
import * as path from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

const __dirname = path.dirname(fileURLToPath(import.meta.url));

describe("preview window stylesheet", () => {
    it("makes .doenet-preview the containing block of its absolutely positioned descendants", () => {
        const css = readFileSync(
            path.join(__dirname, "..", "src", "preview-window", "App.css"),
            "utf8",
        );
        // The rule body of the `.doenet-preview` selector (not `.doenet-preview #top`).
        const match = css.match(/(^|\n)\.doenet-preview\s*\{([^}]*)\}/);
        expect(match, "no .doenet-preview rule in App.css").not.toBeNull();
        const body = match![2];
        expect(body).toMatch(/position:\s*relative/);
    });
});
