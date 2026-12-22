// @vitest-environment jsdom
/**
 * The `doenetml-external-worker` entry (`src/index-external-worker.ts`),
 * `@doenet/doenetml`'s by name: the workers load from the
 * `doenetml-worker/` directory beside the bundle, and where the bundle's
 * URL has no "beside" (a `blob:` URL), from the origin root of the
 * document's base URL, as the old entry resolves it.
 */
import { describe, expect, it, vi } from "vitest";

// jsdom has no `URL.createObjectURL`, which the entry's imports call on
// load.
vi.hoisted(() => {
    URL.createObjectURL ??= () => "blob:stub";
});

const { workerUrlBesideBundle } = await import("../src/index-external-worker");

describe("the external-worker entry's worker URL", () => {
    it("is beside the bundle", () => {
        expect(
            workerUrlBesideBundle(
                "https://cdn.example/npm/@doenet/doenetml@0.8.0/doenetml-external-worker.js",
                "https://host.example/page.html",
            ),
        ).toBe(
            "https://cdn.example/npm/@doenet/doenetml@0.8.0/doenetml-worker/index.js",
        );
    });

    it("is at the base URL's origin root for a bundle with no URL of its own", () => {
        // A srcdoc iframe's document has the embedding page's base URL.
        expect(
            workerUrlBesideBundle(
                "blob:https://host.example/1234-5678",
                "https://host.example/docs/page.html",
            ),
        ).toBe("https://host.example/doenetml-worker/index.js");
    });

    it("is null when neither resolves", () => {
        expect(workerUrlBesideBundle("blob:x", "about:srcdoc")).toBe(null);
        expect(workerUrlBesideBundle("blob:x", undefined)).toBe(null);
    });
});
