/**
 * Focused unit tests for `features/validate.ts` async timing behavior.
 *
 * The primary goal is to guarantee that diagnostics are emitted immediately on
 * document change and are not blocked by Rust core initialization. Once Rust
 * becomes ready, validation should run again with updated state.
 *
 * This file uses lightweight mocks instead of full LSP worker integration so
 * the event-ordering contract is explicit and stable.
 */
import { beforeEach, describe, expect, it, vi } from "vitest";
import { TextDocument } from "vscode-languageserver-textdocument";

type ChangeHandler = (change: { document: TextDocument }) => void;
type CloseHandler = (event: { document: TextDocument }) => void;

let onDidChangeContentHandler: ChangeHandler | undefined;
let onDidCloseHandler: CloseHandler | undefined;
let activeDocument: TextDocument | undefined;

const documentsMock = {
    onDidChangeContent: vi.fn((handler: ChangeHandler) => {
        onDidChangeContentHandler = handler;
    }),
    onDidClose: vi.fn((handler: CloseHandler) => {
        onDidCloseHandler = handler;
    }),
    all: vi.fn(() => []),
    get: vi.fn((uri: string) =>
        activeDocument?.uri === uri ? activeDocument : undefined,
    ),
};

const configMock = {
    hasConfigurationCapability: false,
    hasWorkspaceFolderCapability: false,
    hasDiagnosticRelatedInformationCapability: false,
    globalSettings: { formatMode: "doenet" as const },
};

const documentSettingsMock = new Map();

type Deferred<T> = {
    promise: Promise<T>;
    resolve: (value: T) => void;
    reject: (error: unknown) => void;
};

function createDeferred<T>(): Deferred<T> {
    let resolve!: (value: T) => void;
    let reject!: (error: unknown) => void;
    const promise = new Promise<T>((res, rej) => {
        resolve = res;
        reject = rej;
    });
    return { promise, resolve, reject };
}

let rustCoreDeferred = createDeferred<unknown>();
const getRustCoreMock = vi.fn(() => rustCoreDeferred.promise);

vi.mock("../src/globals", () => ({
    config: configMock,
    defaultSettings: { formatMode: "doenet" },
    documentSettings: documentSettingsMock,
    documents: documentsMock,
}));

vi.mock("../src/rust-core", () => ({
    getRustCore: () => getRustCoreMock(),
}));

/**
 * What `extractDastErrors` returns for the next validation run.
 *
 * Mutable so a test can hand the server a parser error to forward without
 * standing up a real parse; reset in `beforeEach`.
 */
let dastErrors: any[] = [];

vi.mock("@doenet/parser", () => ({
    extractDastErrors: () => dastErrors,
}));

vi.mock("@doenet/static-assets/schema", () => ({
    doenetSchema: {
        elements: [],
    },
}));

vi.mock("@doenet/lsp-tools", () => {
    class AutoCompleter {
        sourceObj: any;

        constructor(_source?: unknown, _schema?: unknown, options?: any) {
            this.sourceObj = options?.sourceObj ?? { dast: {} };
        }

        setSource(_source: string) {}

        setRustResolverAdapter(_adapter: unknown) {}

        async getSchemaViolations() {
            return [];
        }
    }

    class RustResolverAdapter {
        constructor(_sourceObj: unknown, _options?: unknown) {}

        init() {}

        updateSource(_sourceObj: unknown) {}

        getDerivedRepeatNames(_offset: number) {
            return [];
        }
    }

    return {
        AutoCompleter,
        RustResolverAdapter,
        // Mirror the real export so `validate.ts` can register its
        // `setAdditionalDiagnostics` handler under the same method name
        // the worker-side client sends.  Kept in sync by hand because
        // the mock deliberately doesn't pull in the real module.
        DOENET_LSP_METHODS: {
            setAdditionalDiagnostics: "doenet/setAdditionalDiagnostics",
            contextHelp: "doenet/contextHelp",
            contextHelpForCompletion: "doenet/contextHelpForCompletion",
        },
        // `validate.ts` calls `dedupeLspDiagnostics` before sending; the
        // mock returns the input unchanged so the tests assert on the
        // raw merge order without re-implementing the dedupe.
        dedupeLspDiagnostics: (diagnostics: unknown[]) => diagnostics,
    };
});

async function flushMicrotasks() {
    await Promise.resolve();
    await Promise.resolve();
}

/** The last `sendDiagnostics` call's argument. */
function lastSent(sendDiagnostics: ReturnType<typeof vi.fn>): any {
    const calls = sendDiagnostics.mock.calls;
    return calls[calls.length - 1]![0];
}

/** Yield to a macrotask so every pending microtask chain has settled. */
function settle() {
    return new Promise((resolve) => setTimeout(resolve, 0));
}

describe("addValidationSupport", () => {
    beforeEach(() => {
        onDidChangeContentHandler = undefined;
        onDidCloseHandler = undefined;
        activeDocument = undefined;
        documentsMock.onDidChangeContent.mockClear();
        documentsMock.onDidClose.mockClear();
        documentsMock.all.mockClear();
        documentsMock.get.mockClear();
        getRustCoreMock.mockClear();
        dastErrors = [];
        rustCoreDeferred = createDeferred<unknown>();
        getRustCoreMock.mockImplementation(() => rustCoreDeferred.promise);
    });

    it("sends diagnostics immediately before Rust init resolves, then revalidates when ready", async () => {
        const { addValidationSupport } =
            await import("../src/features/validate");

        const uri = "file:///diag-timing.doenet";
        const autoCompleter = {
            sourceObj: { dast: {} },
            setSource: vi.fn(),
            setRustResolverAdapter: vi.fn(),
            getSchemaViolations: vi.fn(async () => []),
        };
        const documentInfo = new Map([
            [
                uri,
                {
                    autoCompleter,
                    additionalDiagnostics: [],
                    rustState: "uninitialized" as const,
                    rustAdapter: undefined,
                },
            ],
        ]);

        const sendDiagnostics = vi.fn();
        const connection = {
            onDidChangeConfiguration: vi.fn(),
            onRequest: vi.fn(),
            sendDiagnostics,
        };

        addValidationSupport(connection as any, documentInfo as any);

        activeDocument = TextDocument.create(
            uri,
            "doenet",
            1,
            "<graph></graph>",
        );

        onDidChangeContentHandler!({ document: activeDocument });

        // Validation should run immediately, without waiting for Rust init.
        // `getSchemaViolations` is async (it awaits the per-instance module
        // attribute precompute), so the sendDiagnostics call lands one
        // microtask after the synchronous handler entry.  The handler
        // doesn't await the rust init though, so this still resolves
        // independently of `getRustCoreMock` settling.
        await flushMicrotasks();
        expect(sendDiagnostics).toHaveBeenCalledTimes(1);
        expect(getRustCoreMock).toHaveBeenCalledTimes(1);
        expect(documentInfo.get(uri)?.rustState).toBe("initializing");

        rustCoreDeferred.resolve({});
        await flushMicrotasks();

        // Once Rust is ready, validate is run again on the latest document.
        expect(documentInfo.get(uri)?.rustState).toBe("ready");
        expect(sendDiagnostics).toHaveBeenCalledTimes(2);
    });

    it("terminates the rust core if the document closes during init", async () => {
        const { addValidationSupport } =
            await import("../src/features/validate");

        const uri = "file:///close-during-init.doenet";
        const autoCompleter = {
            sourceObj: { dast: {} },
            setSource: vi.fn(),
            setRustResolverAdapter: vi.fn(),
            getSchemaViolations: vi.fn(async () => []),
        };
        const documentInfo = new Map([
            [
                uri,
                {
                    autoCompleter,
                    additionalDiagnostics: [],
                    rustState: "uninitialized" as const,
                    rustAdapter: undefined,
                },
            ],
        ]);

        const connection = {
            onDidChangeConfiguration: vi.fn(),
            onRequest: vi.fn(),
            sendDiagnostics: vi.fn(),
        };

        addValidationSupport(connection as any, documentInfo as any);

        activeDocument = TextDocument.create(uri, "doenet", 1, "<graph />");

        // Kick off rust init, then close the document before `getRustCore`
        // resolves.
        onDidChangeContentHandler!({ document: activeDocument });
        expect(documentInfo.get(uri)?.rustState).toBe("initializing");

        onDidCloseHandler!({ document: activeDocument });
        expect(documentInfo.has(uri)).toBe(false);

        // The spawned worker finally comes up — the bootstrap must release it
        // rather than wire it onto the removed document.
        const terminate = vi.fn();
        rustCoreDeferred.resolve({ core: {}, terminate });
        await settle();

        expect(terminate).toHaveBeenCalledTimes(1);
        expect(documentInfo.has(uri)).toBe(false);
    });

    it("spawns an independent rust core per document", async () => {
        const { addValidationSupport } =
            await import("../src/features/validate");

        // Each spawn resolves to a distinct core instance.
        getRustCoreMock.mockImplementation(() =>
            Promise.resolve({ core: { id: Symbol() }, terminate: vi.fn() }),
        );

        const makeEntry = () => ({
            autoCompleter: {
                sourceObj: { dast: {} },
                setSource: vi.fn(),
                setRustResolverAdapter: vi.fn(),
                getSchemaViolations: vi.fn(async () => []),
            },
            additionalDiagnostics: [],
            rustState: "uninitialized" as const,
            rustAdapter: undefined,
        });

        const uriA = "file:///doc-a.doenet";
        const uriB = "file:///doc-b.doenet";
        const documentInfo = new Map([
            [uriA, makeEntry()],
            [uriB, makeEntry()],
        ]);

        const connection = {
            onDidChangeConfiguration: vi.fn(),
            onRequest: vi.fn(),
            sendDiagnostics: vi.fn(),
        };

        addValidationSupport(connection as any, documentInfo as any);

        const docA = TextDocument.create(uriA, "doenet", 1, "<graph />");
        const docB = TextDocument.create(uriB, "doenet", 1, "<graph />");

        activeDocument = docA;
        onDidChangeContentHandler!({ document: docA });
        activeDocument = docB;
        onDidChangeContentHandler!({ document: docB });

        await settle();

        expect(getRustCoreMock).toHaveBeenCalledTimes(2);
        const coreA = documentInfo.get(uriA)?.rustCore;
        const coreB = documentInfo.get(uriB)?.rustCore;
        expect(coreA).toBeDefined();
        expect(coreB).toBeDefined();
        // Per-document cores are how the LSP keeps rust resolver state from
        // bleeding between open documents.
        expect(coreA).not.toBe(coreB);
    });

    it("forwards a parser error's code and arguments, behind the worker's copy", async () => {
        const { addValidationSupport } =
            await import("../src/features/validate");

        const uri = "file:///coded.doenet";
        // A coded parser error, as `@doenet/parser` now produces them: the
        // English it wrote, plus the name of the situation and the values
        // filling the message in.
        dastErrors = [
            {
                type: "error",
                message: "Invalid DoenetML: Error in tag `<p>`",
                code: "doenet-e0009",
                args: { tagName: "p" },
                position: {
                    start: { line: 1, column: 1, offset: 0 },
                    end: { line: 1, column: 4, offset: 3 },
                },
            },
        ];
        // The worker's echo of the same error, already rendered in the
        // reader's language by `DocViewer`.
        const workerEcho = {
            message: "DoenetML no válido: error en la etiqueta `<p>`",
            severity: 1,
            code: "doenet-e0009",
            data: { args: { tagName: "p" } },
            range: {
                start: { line: 0, character: 0 },
                end: { line: 0, character: 3 },
            },
        };

        const autoCompleter = {
            sourceObj: { dast: {} },
            setSource: vi.fn(),
            setRustResolverAdapter: vi.fn(),
            getSchemaViolations: vi.fn(async () => []),
        };
        const documentInfo = new Map([
            [
                uri,
                {
                    autoCompleter,
                    additionalDiagnostics: [workerEcho],
                    rustState: "ready" as const,
                    rustAdapter: undefined,
                },
            ],
        ]);

        const sendDiagnostics = vi.fn();
        const connection = {
            onDidChangeConfiguration: vi.fn(),
            onRequest: vi.fn(),
            sendDiagnostics,
        };

        addValidationSupport(connection as any, documentInfo as any);

        activeDocument = TextDocument.create(uri, "doenet", 1, "<p>");
        onDidChangeContentHandler!({ document: activeDocument });
        await settle();

        const sent = sendDiagnostics.mock.calls.at(-1)![0].diagnostics;
        // `dedupeLspDiagnostics` is mocked to a pass-through here, so this
        // asserts the merge order the real dedupe then acts on rather than the
        // dedupe itself (which `@doenet/lsp-tools` tests on its own). The
        // worker's copy comes first, so it is the one the dedupe keeps and the
        // hover shows the translated text.
        //
        // `onDidChangeContent` clears `additionalDiagnostics` before
        // validating — an echo of the previous revision says nothing about
        // this one — so what is asserted here is the order, not that a
        // just-edited document still carries the worker's copy.
        expect(sent.map((d: any) => d.code)).toEqual(["doenet-e0009"]);

        // Deliver the worker's copy the way the viewer does, and both are
        // present, in the order that keeps the rendered one.
        const setAdditionalDiagnostics = connection.onRequest.mock.calls.find(
            ([method]: [string]) =>
                method === "doenet/setAdditionalDiagnostics",
        )![1];
        setAdditionalDiagnostics({
            uri,
            additionalDiagnostics: [workerEcho],
        });
        await settle();

        const merged = sendDiagnostics.mock.calls.at(-1)![0].diagnostics;
        expect(merged).toHaveLength(2);
        expect(merged[0].message).toBe(workerEcho.message);
        // The server's own copy carries the code and the arguments, which is
        // what lets the real dedupe recognize it as the same diagnostic as the
        // worker's copy even though the two messages are in different
        // languages.
        expect(merged[1]).toMatchObject({
            message: "Invalid DoenetML: Error in tag `<p>`",
            code: "doenet-e0009",
            data: { args: { tagName: "p" } },
        });
    });

    it("keeps the viewer's diagnostics that arrive before the document opens", async () => {
        const { addValidationSupport } =
            await import("../src/features/validate");

        const uri = "file:///early-viewer-diagnostics.doenet";
        const viewerDiagnostic = {
            message: "Style definition 108 has insufficient contrast",
            severity: 2,
            code: "doenet-a0007",
            range: {
                start: { line: 0, character: 0 },
                end: { line: 0, character: 16 },
            },
        };

        const documentInfo = new Map();
        const sendDiagnostics = vi.fn();
        const connection = {
            onDidChangeConfiguration: vi.fn(),
            onRequest: vi.fn(),
            sendDiagnostics,
        };

        addValidationSupport(connection as any, documentInfo as any);

        const setAdditionalDiagnostics = connection.onRequest.mock.calls.find(
            ([method]: any[]) => method === "doenet/setAdditionalDiagnostics",
        )![1];

        // The viewer reports before the editor's first didOpen.
        setAdditionalDiagnostics({
            uri,
            additionalDiagnostics: [viewerDiagnostic],
        });
        await settle();

        activeDocument = TextDocument.create(
            uri,
            "doenet",
            1,
            '<styleDefinition styleNumber="108" />',
        );
        onDidChangeContentHandler!({ document: activeDocument });
        await settle();

        const sent = lastSent(sendDiagnostics);
        expect(sent.uri).toBe(uri);
        expect(sent.diagnostics.map((d: any) => d.code)).toContain(
            "doenet-a0007",
        );

        // An edit after the open clears them as before: they described the
        // source the document opened with.
        activeDocument = TextDocument.create(uri, "doenet", 2, "<p/>");
        onDidChangeContentHandler!({ document: activeDocument });
        await settle();
        expect(
            lastSent(sendDiagnostics).diagnostics.map((d: any) => d.code),
        ).not.toContain("doenet-a0007");
    });

    it("drops the early diagnostics of a document that closes", async () => {
        const { addValidationSupport } =
            await import("../src/features/validate");

        const uri = "file:///closed-early.doenet";
        const documentInfo = new Map();
        const sendDiagnostics = vi.fn();
        const connection = {
            onDidChangeConfiguration: vi.fn(),
            onRequest: vi.fn(),
            sendDiagnostics,
        };
        addValidationSupport(connection as any, documentInfo as any);
        const setAdditionalDiagnostics = connection.onRequest.mock.calls.find(
            ([method]: any[]) => method === "doenet/setAdditionalDiagnostics",
        )![1];

        setAdditionalDiagnostics({
            uri,
            additionalDiagnostics: [
                {
                    message: "stale",
                    severity: 2,
                    code: "doenet-a0007",
                    range: {
                        start: { line: 0, character: 0 },
                        end: { line: 0, character: 1 },
                    },
                },
            ],
        });
        activeDocument = TextDocument.create(uri, "doenet", 1, "<p/>");
        onDidCloseHandler!({ document: activeDocument });

        onDidChangeContentHandler!({ document: activeDocument });
        await settle();
        expect(
            lastSent(sendDiagnostics).diagnostics.map((d: any) => d.code),
        ).not.toContain("doenet-a0007");
    });
});
