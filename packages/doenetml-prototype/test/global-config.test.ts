import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

// The prototype adopts the page-wide `window.doenetGlobalConfig` rather than
// replacing it, so it shares the page with `@doenet/doenetml` (whose editor
// it runs inside) and with a host that configured the workers beforehand.
// Each test evaluates the module fresh against a controlled global.

async function importGlobalConfig(existing?: object) {
    vi.resetModules();
    delete (globalThis as any).doenetGlobalConfig;
    if (existing !== undefined) {
        (globalThis as any).doenetGlobalConfig = existing;
    }
    return await import("../src/global-config");
}

describe("prototype global-config", () => {
    beforeEach(() => {
        (globalThis as any).window = globalThis;
        // The node environment has no page; give it one to compare origins
        // against.
        vi.stubGlobal("self", globalThis);
        vi.stubGlobal("location", {
            href: "https://page.example.org/a/b",
            origin: "https://page.example.org",
        });
    });
    afterEach(() => {
        delete (globalThis as any).doenetGlobalConfig;
        vi.unstubAllGlobals();
    });

    it("fills in the cells worker URL when none was set", async () => {
        const { doenetGlobalConfig, hostProvidedCellsWorkerUrl } =
            await importGlobalConfig();
        expect(hostProvidedCellsWorkerUrl).toBe(false);
        expect(doenetGlobalConfig.doenetCellsWorkerUrl).toMatch(
            /\/doenetml-worker\/cells-worker\.js$/,
        );
        expect(
            (globalThis as any).doenetGlobalConfig.doenetCellsWorkerUrl,
        ).toBe(doenetGlobalConfig.doenetCellsWorkerUrl);
    });

    it("adopts an existing object and keeps a host's cells worker URL", async () => {
        const existing: Record<string, unknown> = {
            doenetCellsWorkerUrl: "https://example.org/w/cells-worker.js",
            coreBootMaxAttempts: 1,
        };
        const { doenetGlobalConfig, hostProvidedCellsWorkerUrl } =
            await importGlobalConfig(existing);
        expect((globalThis as any).doenetGlobalConfig).toBe(existing);
        expect(hostProvidedCellsWorkerUrl).toBe(true);
        expect(doenetGlobalConfig.doenetCellsWorkerUrl).toBe(
            "https://example.org/w/cells-worker.js",
        );
        expect(existing.coreBootMaxAttempts).toBe(1);
    });

    it("does not write a default JavaScript worker URL to the shared object", async () => {
        // `@doenet/doenetml` reads a `doenetWorkerUrl` already there as the
        // host's choice and would skip resolving its own.
        const existing: Record<string, unknown> = {};
        const { doenetGlobalConfig } = await importGlobalConfig(existing);
        expect("doenetWorkerUrl" in existing).toBe(false);
        expect(doenetGlobalConfig.doenetWorkerUrl).toMatch(
            /\/doenetml-worker\/index\.js$/,
        );
        existing.doenetWorkerUrl = "https://example.org/w/index.js";
        expect(doenetGlobalConfig.doenetWorkerUrl).toBe(
            "https://example.org/w/index.js",
        );
    });

    it("setCellsWorkerUrl uses a same-origin URL directly", async () => {
        const { doenetGlobalConfig, setCellsWorkerUrl } =
            await importGlobalConfig();
        const url = new URL("/pinned/cells-worker.js", self.location.href).href;
        setCellsWorkerUrl(url);
        expect(doenetGlobalConfig.doenetCellsWorkerUrl).toBe(url);
    });

    it("setCellsWorkerUrl wraps a cross-origin URL in a bootstrap that records it", async () => {
        const { doenetGlobalConfig, setCellsWorkerUrl } =
            await importGlobalConfig();
        const blobs: Blob[] = [];
        const create = vi
            .spyOn(URL, "createObjectURL")
            .mockImplementation((b) => {
                blobs.push(b as Blob);
                return `blob:bootstrap-${blobs.length}`;
            });
        const revoke = vi
            .spyOn(URL, "revokeObjectURL")
            .mockImplementation(() => {});
        try {
            const url = "https://cdn.example.net/x@1.0.0/cells-worker.js";
            setCellsWorkerUrl(url);
            expect(doenetGlobalConfig.doenetCellsWorkerUrl).toBe(
                "blob:bootstrap-1",
            );
            const text = await blobs[0].text();
            expect(text).toContain(
                `self.__doenetWorkerScriptUrl = ${JSON.stringify(url)}`,
            );
            expect(text).toContain(`importScripts(${JSON.stringify(url)})`);
            // A second call revokes the first bootstrap.
            setCellsWorkerUrl(
                "https://cdn.example.net/x@1.0.1/cells-worker.js",
            );
            expect(revoke).toHaveBeenCalledWith("blob:bootstrap-1");
        } finally {
            create.mockRestore();
            revoke.mockRestore();
        }
    });
});
