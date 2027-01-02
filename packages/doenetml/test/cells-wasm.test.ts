// @vitest-environment jsdom
/**
 * The cells core's wasm compiled once in the page for every document's worker
 * (`src/cells-wasm.ts`), and where the page finds it for the worker in force
 * (`doenetGlobalConfig.doenetCellsWasmUrl`).
 */
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.hoisted(() => {
    URL.createObjectURL = () => "blob:stub";
    URL.revokeObjectURL = () => {};
});

const { compileCellsWasm, compilePageCellsWasm, shareCompiledWasm } =
    await import("../src/cells-wasm");
const { doenetGlobalConfig, recordCellsWasmUrl, setCellsWorkerUrl } =
    await import("../src/global-config");

// The smallest valid wasm module: the magic number and version 1.
const EMPTY_WASM = new Uint8Array([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0]);

describe("the page's compiled cells wasm", () => {
    let fetchMock: ReturnType<typeof vi.fn>;
    beforeEach(() => {
        fetchMock = vi.fn(
            async () =>
                new Response(EMPTY_WASM, {
                    headers: { "content-type": "application/wasm" },
                }),
        );
        vi.stubGlobal("fetch", fetchMock);
    });
    afterEach(() => vi.unstubAllGlobals());

    it("is compiled once for each URL", async () => {
        const url = "https://cdn.example/a/cells_wasm_bg.wasm";
        const [one, two] = await Promise.all([
            compileCellsWasm(url),
            compileCellsWasm(url),
        ]);
        expect(one).toBeInstanceOf(WebAssembly.Module);
        expect(two).toBe(one);
        expect(await compileCellsWasm(url)).toBe(one);
        expect(fetchMock).toHaveBeenCalledTimes(1);
    });

    it("is tried again after a failure", async () => {
        const url = "https://cdn.example/b/cells_wasm_bg.wasm";
        fetchMock.mockResolvedValueOnce(new Response("", { status: 404 }));
        await expect(compileCellsWasm(url)).rejects.toThrow("404");
        expect(await compileCellsWasm(url)).toBeInstanceOf(WebAssembly.Module);
    });

    it("is given to a worker, which takes it", async () => {
        const setWasmModule = vi.fn(
            async (_module: WebAssembly.Module) => true,
        );
        expect(
            await shareCompiledWasm(
                { setWasmModule },
                "https://cdn.example/c/cells_wasm_bg.wasm",
            ),
        ).toBe(true);
        expect(setWasmModule.mock.calls[0][0]).toBeInstanceOf(
            WebAssembly.Module,
        );
    });

    it("leaves the worker to fetch its own on any failure, without throwing", async () => {
        const setWasmModule = vi.fn(
            async (_module: WebAssembly.Module) => true,
        );
        // No URL; no setWasmModule; a worker too late to take it.
        expect(await shareCompiledWasm({ setWasmModule }, null)).toBe(false);
        expect(
            await shareCompiledWasm({}, "https://cdn.example/d/x.wasm"),
        ).toBe(false);
        expect(
            await shareCompiledWasm(
                { setWasmModule: async () => false },
                "https://cdn.example/d/x.wasm",
            ),
        ).toBe(false);
        // A fetch that fails, and a download the handshake gave up on.
        fetchMock.mockRejectedValueOnce(new TypeError("offline"));
        expect(
            await shareCompiledWasm(
                { setWasmModule },
                "https://cdn.example/e/x.wasm",
            ),
        ).toBe(false);
        expect(
            await shareCompiledWasm(
                { setWasmModule },
                "https://cdn.example/f/x.wasm",
                async () => {
                    throw Error("took too long");
                },
            ),
        ).toBe(false);
        // A worker whose call fails.
        expect(
            await shareCompiledWasm(
                {
                    setWasmModule: async () => {
                        throw Error("gone");
                    },
                },
                "https://cdn.example/g/x.wasm",
            ),
        ).toBe(false);
        expect(setWasmModule).not.toHaveBeenCalled();
    });
});

describe("where the page finds the cells wasm", () => {
    it("is beside a worker URL that has a place", () => {
        doenetGlobalConfig.doenetCellsWorkerUrl =
            "https://host.example/doenetml-worker/index.js";
        expect(doenetGlobalConfig.doenetCellsWasmUrl).toBe(
            "https://host.example/doenetml-worker/cells_wasm_bg.wasm",
        );
    });

    it("is unknown for a blob: worker nobody recorded a wasm for", () => {
        doenetGlobalConfig.doenetCellsWorkerUrl = "blob:https://host/123";
        expect(doenetGlobalConfig.doenetCellsWasmUrl).toBeNull();
    });

    it("is the recorded one for the worker it was recorded with, as the single-file entry's inline wasm", () => {
        recordCellsWasmUrl(
            "blob:https://host/inline",
            "data:application/wasm;base64,AGFzbQEAAAA=",
        );
        doenetGlobalConfig.doenetCellsWorkerUrl = "blob:https://host/inline";
        expect(doenetGlobalConfig.doenetCellsWasmUrl).toBe(
            "data:application/wasm;base64,AGFzbQEAAAA=",
        );
        // Another worker chosen since: not that wasm.
        doenetGlobalConfig.doenetCellsWorkerUrl = "blob:https://host/other";
        expect(doenetGlobalConfig.doenetCellsWasmUrl).toBeNull();
    });

    it("is the real URL behind a cross-origin worker's bootstrap", () => {
        setCellsWorkerUrl(
            "https://cdn.example/npm/@doenet/standalone@0.8.0/doenetml-worker/index.js",
        );
        expect(doenetGlobalConfig.doenetCellsWorkerUrl).toMatch(/^blob:/);
        expect(doenetGlobalConfig.doenetCellsWasmUrl).toBe(
            "https://cdn.example/npm/@doenet/standalone@0.8.0/doenetml-worker/cells_wasm_bg.wasm",
        );
    });

    it("is known to another copy of the package on the page", async () => {
        const wasmUrl =
            "https://cdn.example/npm/@doenet/doenetml@0.8.0/doenetml-worker/cells_wasm_bg.wasm";
        setCellsWorkerUrl(new URL("index.js", wasmUrl).href);
        vi.resetModules();
        const second = await import("../src/global-config");
        expect(second.recordCellsWasmUrl).not.toBe(recordCellsWasmUrl);
        expect(second.hostProvidedCellsWorkerUrl).toBe(true);
        expect(second.doenetGlobalConfig.doenetCellsWorkerUrl).toMatch(
            /^blob:/,
        );
        expect(second.doenetGlobalConfig.doenetCellsWasmUrl).toBe(wasmUrl);
    });

    it("is none at all without a cells worker", () => {
        doenetGlobalConfig.doenetCellsWorkerUrl = null;
        expect(doenetGlobalConfig.doenetCellsWasmUrl).toBeNull();
    });
});

describe("the cells wasm shared by the page's same-origin realms", () => {
    afterEach(() => {
        delete (window as any).__doenetCellsWasmModules;
        vi.unstubAllGlobals();
    });

    it("is the module another realm compiled, kept on the topmost window", async () => {
        const fetchMock = vi.fn();
        vi.stubGlobal("fetch", fetchMock);
        const other = await WebAssembly.compile(EMPTY_WASM);
        // As another iframe's realm left it (a Map of its own realm).
        (window as any).__doenetCellsWasmModules = new Map([
            ["https://cdn.example/h/x.wasm", other],
        ]);
        expect(await compilePageCellsWasm("https://cdn.example/h/x.wasm")).toBe(
            other,
        );
        expect(fetchMock).not.toHaveBeenCalled();
    });

    it("keeps this realm's compile there for the others", async () => {
        vi.stubGlobal(
            "fetch",
            vi.fn(async () => new Response(EMPTY_WASM)),
        );
        const module = await compilePageCellsWasm(
            "https://cdn.example/i/x.wasm",
        );
        expect(
            (window as any).__doenetCellsWasmModules.get(
                "https://cdn.example/i/x.wasm",
            ),
        ).toBe(module);
    });

    it("is another realm's compile under way, for viewers that start together", async () => {
        const fetchMock = vi.fn();
        vi.stubGlobal("fetch", fetchMock);
        const module = await WebAssembly.compile(EMPTY_WASM);
        let settle!: (m: WebAssembly.Module) => void;
        const pending = new Promise<WebAssembly.Module>((r) => (settle = r));
        (window as any).__doenetCellsWasmModules = new Map([
            ["https://cdn.example/j/x.wasm", pending],
        ]);
        const waiting = compilePageCellsWasm("https://cdn.example/j/x.wasm");
        settle(module);
        expect(await waiting).toBe(module);
        expect(fetchMock).not.toHaveBeenCalled();
    });

    it("is this realm's own when another's never settles (its iframe removed), kept for the others", async () => {
        vi.stubGlobal(
            "fetch",
            vi.fn(async () => new Response(EMPTY_WASM)),
        );
        (window as any).__doenetCellsWasmModules = new Map([
            ["https://cdn.example/k/x.wasm", new Promise(() => {})],
        ]);
        const module = await compilePageCellsWasm(
            "https://cdn.example/k/x.wasm",
            20,
        );
        expect(module).toBeInstanceOf(WebAssembly.Module);
        expect(
            (window as any).__doenetCellsWasmModules.get(
                "https://cdn.example/k/x.wasm",
            ),
        ).toBe(module);
    });

    it("keeps nothing for a compile that failed", async () => {
        vi.stubGlobal(
            "fetch",
            vi.fn(async () => new Response("", { status: 500 })),
        );
        await expect(
            compilePageCellsWasm("https://cdn.example/l/x.wasm"),
        ).rejects.toThrow("500");
        expect(
            (window as any).__doenetCellsWasmModules.has(
                "https://cdn.example/l/x.wasm",
            ),
        ).toBe(false);
    });
});
