import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const hoisted = vi.hoisted(() => ({
    readFile: vi.fn(),
    joinPath: vi.fn(),
    registerCommand: vi.fn(() => ({ dispose: vi.fn() })),
    executeCommand: vi.fn(async () => {}),
    asCompletionParams: vi.fn(
        (_document: unknown, _position: unknown, context: unknown) => ({
            textDocument: { uri: "file:///test.doenet" },
            position: { line: 0, character: 0 },
            context,
        }),
    ),
    asCompletionResult: vi.fn(async (result: unknown) => result),
    handleFailedRequest: vi.fn(() => null),
    onDidChangeTextDocument: vi.fn(() => ({ dispose: vi.fn() })),
    onDidSaveTextDocument: vi.fn(() => ({ dispose: vi.fn() })),
    onDidChangeActiveTextEditor: vi.fn(() => ({ dispose: vi.fn() })),
    onDidChangeTextEditorSelection: vi.fn(() => ({ dispose: vi.fn() })),
    start: vi.fn(async () => {}),
    stop: vi.fn(async () => {}),
    sendRequest: vi.fn(),
    languageClientCalls: [] as {
        options: unknown;
        worker: unknown;
    }[],
}));

vi.mock("vscode", () => ({
    workspace: {
        fs: {
            readFile: hoisted.readFile,
        },
        onDidChangeTextDocument: hoisted.onDidChangeTextDocument,
        onDidSaveTextDocument: hoisted.onDidSaveTextDocument,
    },
    commands: {
        registerCommand: hoisted.registerCommand,
        executeCommand: hoisted.executeCommand,
    },
    CompletionTriggerKind: {
        Invoke: 0,
        TriggerCharacter: 1,
        TriggerForIncompleteCompletions: 2,
    },
    Uri: {
        joinPath: hoisted.joinPath,
    },
    Range: class MockRange {
        constructor(
            public start: unknown,
            public end: unknown,
        ) {}
    },
    Selection: class MockSelection {
        constructor(
            public anchor: unknown,
            public active: unknown,
        ) {}
    },
    TextEditorRevealType: { InCenterIfOutsideViewport: 2 },
    window: {
        activeTextEditor: undefined,
        visibleTextEditors: [] as unknown[],
        onDidChangeActiveTextEditor: hoisted.onDidChangeActiveTextEditor,
        onDidChangeTextEditorSelection: hoisted.onDidChangeTextEditorSelection,
    },
}));

vi.mock("vscode-languageclient/browser", () => {
    class MockLanguageClient {
        constructor(
            _id: string,
            _name: string,
            options: unknown,
            worker: unknown,
        ) {
            hoisted.languageClientCalls.push({ options, worker });
        }

        start = hoisted.start;
        stop = hoisted.stop;
        sendRequest = hoisted.sendRequest;
        code2ProtocolConverter = {
            asCompletionParams: hoisted.asCompletionParams,
        };
        protocol2CodeConverter = {
            asCompletionResult: hoisted.asCompletionResult,
        };
        handleFailedRequest = hoisted.handleFailedRequest;
    }

    return {
        LanguageClient: MockLanguageClient,
        CompletionRequest: { type: "textDocument/completion" },
    };
});

class FakeWorker {
    static instances: FakeWorker[] = [];

    constructor(public url: string) {
        FakeWorker.instances.push(this);
    }
}

function makeUri(path: string) {
    return {
        path,
        toString(_skipEncoding?: boolean) {
            return `vscode-file://${path}`;
        },
    };
}

function createContext() {
    return {
        extensionUri: makeUri("/extension"),
        subscriptions: [] as unknown[],
    };
}

function makeSubarrayBytes(text: string) {
    const full = new Uint8Array(text.length + 4);
    full.fill(33);
    full.set(new TextEncoder().encode(text), 2);
    return full.subarray(2, 2 + text.length);
}

function stubUrlStatics(
    createObjectURL: (blob: Blob) => string,
    revokeObjectURL: (url: string) => void,
) {
    const UrlWithBlobStatics = class extends URL {};
    UrlWithBlobStatics.createObjectURL = createObjectURL;
    UrlWithBlobStatics.revokeObjectURL = revokeObjectURL;
    vi.stubGlobal("URL", UrlWithBlobStatics);
}

/**
 * The bundled worker reads back cleanly and its blob URL is
 * `blob:doenet-worker`, for tests that are not about either.
 */
function stubBundledWorker() {
    hoisted.readFile.mockResolvedValue(
        makeSubarrayBytes('console.log("worker");'),
    );
    stubUrlStatics(() => "blob:doenet-worker", vi.fn());
}

beforeEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
    vi.resetModules();
    // The extension keeps module-level state (the blob URL, the pending
    // Ctrl+Space flag), so every test imports it afresh against clean mocks.
    // Resetting returns each `hoisted` mock to the implementation it was
    // created with.
    vi.resetAllMocks();
    FakeWorker.instances = [];
    hoisted.languageClientCalls.length = 0;
    hoisted.joinPath.mockImplementation(
        (...parts: Array<{ path?: string } | string>) =>
            makeUri(
                parts
                    .map((part) =>
                        typeof part === "string"
                            ? part
                            : (part.path ?? String(part)),
                    )
                    .join("/"),
            ),
    );
    vi.stubGlobal("Worker", FakeWorker);
});

afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
});

describe("Doenet vscode extension", () => {
    it("passes the bundled worker to the language server and revokes the blob URL on deactivate", async () => {
        const expectedSource = 'console.log("worker");';
        hoisted.readFile.mockResolvedValue(makeSubarrayBytes(expectedSource));

        const createObjectURL = vi.fn((blob: Blob) => {
            expect(blob.type).toBe("application/javascript");
            return "blob:doenet-worker";
        });
        const revokeObjectURL = vi.fn();
        stubUrlStatics(createObjectURL, revokeObjectURL);

        const { activate, deactivate } = await import("../src/extension/index");
        const context = createContext();
        await activate(context as any);

        expect(hoisted.readFile).toHaveBeenCalledWith(
            expect.objectContaining({
                path: expect.stringContaining("build/doenetml-worker/index.js"),
            }),
        );
        expect(await createObjectURL.mock.calls[0][0].text()).toBe(
            expectedSource,
        );
        expect(hoisted.languageClientCalls).toHaveLength(1);
        expect(hoisted.languageClientCalls[0]?.options).toMatchObject({
            initializationOptions: {
                doenetWorkerUrl: "blob:doenet-worker",
            },
        });
        expect(FakeWorker.instances[0]?.url).toContain(
            "build/language-server/index.js",
        );

        await deactivate();
        expect(hoisted.stop).toHaveBeenCalledTimes(1);
        expect(revokeObjectURL).toHaveBeenCalledWith("blob:doenet-worker");
    });

    it("hands the language server the cells core's WebAssembly as a data: URL", async () => {
        const wasm = new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0]);
        hoisted.readFile.mockImplementation(async (uri: { path: string }) =>
            uri.path.endsWith("cells_wasm_bg.wasm")
                ? wasm
                : makeSubarrayBytes('console.log("worker");'),
        );
        stubUrlStatics(() => "blob:doenet-worker", vi.fn());

        const { activate } = await import("../src/extension/index");
        await activate(createContext() as any);

        expect(hoisted.readFile).toHaveBeenCalledWith(
            expect.objectContaining({
                path: expect.stringContaining(
                    "build/doenetml-worker/cells_wasm_bg.wasm",
                ),
            }),
        );
        expect(hoisted.languageClientCalls[0]?.options).toMatchObject({
            initializationOptions: {
                doenetWorkerUrl: "blob:doenet-worker",
                cellsWasmUrl: "data:application/wasm;base64,AGFzbQEAAAA=",
            },
        });
    });

    it("waits for the language client to finish starting before activate resolves", async () => {
        stubBundledWorker();

        let resolveStart: (() => void) | undefined;
        hoisted.start.mockImplementation(
            () =>
                new Promise<void>((resolve) => {
                    resolveStart = resolve;
                }),
        );

        const { activate } = await import("../src/extension/index");
        let activateResolved = false;
        const activatePromise = activate(createContext() as any).then(() => {
            activateResolved = true;
        });

        await vi.waitFor(() => {
            expect(hoisted.start).toHaveBeenCalledTimes(1);
        });
        expect(activateResolved).toBe(false);

        resolveStart?.();
        await activatePromise;
        expect(activateResolved).toBe(true);
    });

    it("revokes the worker blob URL when activation fails after reading the worker", async () => {
        hoisted.readFile.mockResolvedValue(
            makeSubarrayBytes('console.log("worker");'),
        );
        const createObjectURL = vi.fn(() => "blob:doenet-worker");
        const revokeObjectURL = vi.fn();
        stubUrlStatics(createObjectURL, revokeObjectURL);
        hoisted.start.mockRejectedValue(new Error("start failed"));

        const { activate } = await import("../src/extension/index");

        await expect(activate(createContext() as any)).rejects.toThrow(
            "start failed",
        );
        expect(revokeObjectURL).toHaveBeenCalledWith("blob:doenet-worker");
    });

    it("starts the client without initializationOptions when the bundled worker cannot be read", async () => {
        hoisted.readFile.mockRejectedValue(new Error("missing worker"));
        const createObjectURL = vi.fn();
        const revokeObjectURL = vi.fn();
        stubUrlStatics(createObjectURL, revokeObjectURL);
        const warn = vi.spyOn(console, "warn").mockImplementation(() => {});

        const { activate, deactivate } = await import("../src/extension/index");
        await activate(createContext() as any);

        expect(createObjectURL).not.toHaveBeenCalled();
        expect(hoisted.languageClientCalls[0]?.options).toMatchObject({
            initializationOptions: undefined,
        });
        expect(warn).toHaveBeenCalledWith(
            "[DoenetML] Could not load doenetml-worker for LSP rust resolver:",
            expect.any(Error),
        );

        await deactivate();
        expect(revokeObjectURL).not.toHaveBeenCalled();
    });

    it("registers the language server for Doenet documents on every filesystem", async () => {
        stubBundledWorker();

        const { activate } = await import("../src/extension/index");
        await activate(createContext() as any);

        const options = hoisted.languageClientCalls[0]?.options as {
            documentSelector: unknown;
        };
        // A `scheme` here would leave the server silent on vscode.dev and
        // github.dev, whose files arrive as `vscode-vfs:`.
        expect(options.documentSelector).toEqual([{ language: "doenet" }]);
    });

    it("survives the active editor going away", async () => {
        stubBundledWorker();

        const { activate } = await import("../src/extension/index");
        await activate(createContext() as any);

        const onActiveEditorChanged = hoisted.onDidChangeActiveTextEditor.mock
            .calls[0][0] as (editor: unknown) => void;
        expect(() => onActiveEditorChanged(undefined)).not.toThrow();
    });
});

describe("explicit completion invocation", () => {
    const DOC = {
        uri: { toString: () => "file:///test.doenet" },
        languageId: "doenet",
        version: 3,
    };
    const OTHER_DOC = {
        ...DOC,
        uri: { toString: () => "file:///other.doenet" },
    };
    const POSITION = { line: 0, character: 0 };
    const AUTO = { triggerKind: 0 };
    const TYPED_CHARACTER = { triggerKind: 1, triggerCharacter: "<" };
    const INCOMPLETE_REFRESH = { triggerKind: 2 };
    const LIVE = { isCancellationRequested: false };

    /**
     * Activate the extension and return the completion path's moving parts:
     * `complete()` runs the middleware the language client was configured
     * with, `next` is the default handler that middleware falls back to, and
     * `triggerSuggest` is the command Ctrl+Space is bound to.
     */
    async function activateForCompletion() {
        stubBundledWorker();

        const vscode = (await import("vscode")) as any;
        vscode.window.activeTextEditor = { document: DOC };

        const { activate } = await import("../src/extension/index");
        await activate(createContext() as any);

        const { middleware } = hoisted.languageClientCalls[0]?.options as {
            middleware: { provideCompletionItem: Function };
        };
        const triggerSuggest = hoisted.registerCommand.mock.calls.find(
            (call) => call[0] === "doenet.triggerSuggest",
        )?.[1] as () => Promise<void>;
        const next = vi.fn();

        function complete(
            context: unknown,
            {
                document = DOC,
                token = LIVE,
            }: { document?: unknown; token?: unknown } = {},
        ) {
            return middleware.provideCompletionItem(
                document,
                POSITION,
                context,
                token,
                next,
            );
        }

        return { complete, next, triggerSuggest, vscode };
    }

    /** The `context` of the completion request the middleware sent. */
    function sentContext() {
        return (hoisted.sendRequest.mock.calls[0]?.[1] as { context: unknown })
            ?.context;
    }

    it("marks the request Ctrl+Space produced as explicit", async () => {
        const { complete, next, triggerSuggest } =
            await activateForCompletion();
        hoisted.sendRequest.mockResolvedValue([{ label: "point" }]);

        await triggerSuggest();
        // The command hands the widget itself over to VS Code's own.
        expect(hoisted.executeCommand).toHaveBeenCalledWith(
            "editor.action.triggerSuggest",
        );

        const result = await complete(AUTO);

        expect(next).not.toHaveBeenCalled();
        expect(sentContext()).toMatchObject({ explicit: true });
        expect(result).toEqual([{ label: "point" }]);
    });

    it("leaves a request the user did not ask for to the default handler", async () => {
        const { complete, next } = await activateForCompletion();
        next.mockResolvedValue([{ label: "graph" }]);

        const result = await complete(AUTO);

        expect(next).toHaveBeenCalledTimes(1);
        expect(hoisted.sendRequest).not.toHaveBeenCalled();
        expect(result).toEqual([{ label: "graph" }]);
    });

    it("keeps the refreshes of an explicit list explicit", async () => {
        const { complete, next, triggerSuggest } =
            await activateForCompletion();
        hoisted.sendRequest.mockResolvedValue([]);

        await triggerSuggest();
        await complete(AUTO);
        // An `isIncomplete` list makes VS Code re-ask as the user types. The
        // element menu would empty out on the first keystroke if these
        // follow-ups lost the flag.
        await complete(INCOMPLETE_REFRESH);

        expect(next).not.toHaveBeenCalled();
        expect(hoisted.sendRequest).toHaveBeenCalledTimes(2);
    });

    it("does not carry explicitness into the next completion session", async () => {
        const { complete, next, triggerSuggest } =
            await activateForCompletion();
        hoisted.sendRequest.mockResolvedValue([]);

        await triggerSuggest();
        await complete(AUTO);
        hoisted.sendRequest.mockClear();

        // Typing `<` starts a session of its own, and so does the quick
        // suggestion that follows it.
        await complete(TYPED_CHARACTER);
        await complete(INCOMPLETE_REFRESH);

        expect(hoisted.sendRequest).not.toHaveBeenCalled();
        expect(next).toHaveBeenCalledTimes(2);
    });

    it("keeps Ctrl+Space bound when the language server fails to start", async () => {
        stubBundledWorker();
        hoisted.start.mockRejectedValue(new Error("start failed"));

        const { activate } = await import("../src/extension/index");
        await expect(activate(createContext() as any)).rejects.toThrow(
            "start failed",
        );

        // Without the command the keybinding resolves to nothing and
        // Ctrl+Space reports an unknown command.
        expect(
            hoisted.registerCommand.mock.calls.map((call) => call[0]),
        ).toContain("doenet.triggerSuggest");
    });

    it("expires a flag whose keystroke never produced a request", async () => {
        const { complete, next, triggerSuggest } =
            await activateForCompletion();

        await triggerSuggest();
        // The user typed instead, so the request that eventually arrives is a
        // quick suggestion against a document that has moved on.
        await complete(AUTO, {
            document: { ...DOC, version: DOC.version + 1 },
        });

        expect(hoisted.sendRequest).not.toHaveBeenCalled();
        expect(next).toHaveBeenCalledTimes(1);
    });

    it("does not mark a request in another document explicit", async () => {
        const { complete, next, triggerSuggest } =
            await activateForCompletion();

        await triggerSuggest();
        // Same version, different file: a suggestion raised in a second editor
        // is not the one Ctrl+Space asked for.
        await complete(AUTO, { document: OTHER_DOC });

        expect(hoisted.sendRequest).not.toHaveBeenCalled();
        expect(next).toHaveBeenCalledTimes(1);
    });

    it("does not extend an explicit session into another document", async () => {
        const { complete, next, triggerSuggest } =
            await activateForCompletion();
        hoisted.sendRequest.mockResolvedValue([]);

        await triggerSuggest();
        await complete(AUTO);
        // An `isIncomplete` refresh raised in a second editor belongs to that
        // editor's own session, whatever this document's session is doing.
        await complete(INCOMPLETE_REFRESH, { document: OTHER_DOC });

        expect(hoisted.sendRequest).toHaveBeenCalledTimes(1);
        expect(next).toHaveBeenCalledTimes(1);
    });

    it("drops a pending flag when the next keystroke lands outside a Doenet document", async () => {
        const { complete, next, triggerSuggest, vscode } =
            await activateForCompletion();

        await triggerSuggest();
        vscode.window.activeTextEditor = {
            document: { ...DOC, languageId: "markdown" },
        };
        // The widget still opens; it is only the marking that is dropped.
        await triggerSuggest();
        expect(hoisted.executeCommand).toHaveBeenCalledTimes(2);

        await complete(AUTO);

        expect(hoisted.sendRequest).not.toHaveBeenCalled();
        expect(next).toHaveBeenCalledTimes(1);
    });

    it("hands a rejected request to the client's own error handling", async () => {
        const { complete, triggerSuggest } = await activateForCompletion();
        const failure = new Error("content modified");
        hoisted.sendRequest.mockRejectedValue(failure);

        await triggerSuggest();
        // Going around `next` means going around the rejection handling it
        // carries: a request cancelled by the next keystroke must not surface
        // as an unhandled error.
        const result = await complete(AUTO);

        expect(hoisted.handleFailedRequest).toHaveBeenCalledWith(
            "textDocument/completion",
            LIVE,
            failure,
            null,
        );
        expect(result).toBeNull();
    });

    it("answers a cancelled request with nothing", async () => {
        const { complete, triggerSuggest } = await activateForCompletion();
        const token = { isCancellationRequested: false };
        hoisted.sendRequest.mockImplementation(async () => {
            token.isCancellationRequested = true;
            return [{ label: "point" }];
        });

        await triggerSuggest();
        const result = await complete(AUTO, { token });

        expect(result).toBeNull();
        expect(hoisted.asCompletionResult).not.toHaveBeenCalled();
    });
});
