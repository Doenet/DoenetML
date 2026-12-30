// @vitest-environment jsdom
/**
 * The `doenetml-external-worker` entry (`src/index-external-worker.ts`),
 * `@doenet/doenetml`'s by name: the worker loads from the
 * `doenetml-worker/` directory beside the bundle, and where the bundle's
 * URL has no "beside" (a `blob:` URL), from the origin root of the
 * document's base URL, as the old entry resolves it.
 */
import { describe, expect, it, vi } from "vitest";

// jsdom has neither of these, which the entry calls for a cross-origin
// worker.
vi.hoisted(() => {
    URL.createObjectURL ??= () => "blob:stub";
    URL.revokeObjectURL ??= () => {};
});

const { setExternalCoreWorkerUrl, workerUrlBesideBundle } =
    await import("../src/index-external-worker");
const { doenetGlobalConfig } = await import("../src/global-config");

describe("the external-worker entry's worker URL", () => {
    it("is beside the bundle", () => {
        expect(
            workerUrlBesideBundle(
                "https://cdn.example/npm/@doenet/doenetml@0.8.0/doenetml-external-worker.js",
                "https://host.example/page.html",
            ),
        ).toBe(
            "https://cdn.example/npm/@doenet/doenetml@0.8.0/doenetml-worker/cells-worker.js",
        );
    });

    it("is at the base URL's origin root for a bundle with no URL of its own", () => {
        // A srcdoc iframe's document has the embedding page's base URL.
        expect(
            workerUrlBesideBundle(
                "blob:https://host.example/1234-5678",
                "https://host.example/docs/page.html",
            ),
        ).toBe("https://host.example/doenetml-worker/cells-worker.js");
    });

    it("is null when neither resolves", () => {
        expect(workerUrlBesideBundle("blob:x", "about:srcdoc")).toBe(null);
        expect(workerUrlBesideBundle("blob:x", undefined)).toBe(null);
    });
});

describe("setExternalCoreWorkerUrl", () => {
    it("loads the cells worker beside the URL, and leaves the page's JavaScript worker alone", () => {
        const shared = (globalThis as any).doenetGlobalConfig;
        shared.doenetWorkerUrl = "https://host.example/0.7/index.js";
        const directory = new URL("/0.8/doenetml-worker/", self.location.href);
        setExternalCoreWorkerUrl(new URL("index.js", directory).href);
        expect(doenetGlobalConfig.doenetCellsWorkerUrl).toBe(
            new URL("cells-worker.js", directory).href,
        );
        expect(doenetGlobalConfig.doenetCellsWasmUrl).toBe(
            new URL("cells_wasm_bg.wasm", directory).href,
        );
        expect(shared.doenetWorkerUrl).toBe(
            "https://host.example/0.7/index.js",
        );
        delete shared.doenetWorkerUrl;
    });
});
