import {
    Connection,
    Diagnostic,
    DiagnosticSeverity,
} from "vscode-languageserver/browser";
import { extractDastErrors } from "@doenet/parser";
import {
    DocumentInfo,
    DoenetDocumentSettings,
    config,
    defaultSettings,
    documentSettings,
    documents,
} from "../globals";
import {
    AutoCompleter,
    DOENET_LSP_METHODS,
    RustResolverAdapter,
    dedupeLspDiagnostics,
} from "@doenet/lsp-tools";
import { doenetSchema } from "@doenet/static-assets/schema";
import { TextDocument } from "vscode-languageserver-textdocument";
import { getRustCore, type SpawnedRustCore } from "../rust-core";
import { getCellsResolver } from "../cells-core";

const TAKES_INDEX_COMPONENT_TYPES: ReadonlySet<string> = new Set(
    doenetSchema.elements
        .filter((schemaElement) => schemaElement?.takesIndex)
        .map((schemaElement) => schemaElement.name),
);

/**
 * Map a DAST node's `error_type` to the LSP severity the editor renders.
 * Used in `validateTextDocument` so deprecation warnings stay yellow and
 * info notices stay blue.  The `"error"` key handles both an explicit
 * `error_type: "error"` and the absent-field default the caller resolves
 * with `?? "error"`.
 */
const DAST_ERROR_TYPE_TO_LSP_SEVERITY: Record<
    "error" | "warning" | "info",
    DiagnosticSeverity
> = {
    error: DiagnosticSeverity.Error,
    warning: DiagnosticSeverity.Warning,
    info: DiagnosticSeverity.Information,
};

export function addValidationSupport(
    connection: Connection,
    documentInfo: DocumentInfo,
) {
    connection.onDidChangeConfiguration((change) => {
        if (config.hasConfigurationCapability) {
            // Reset all cached document settings
            documentSettings.clear();
        } else {
            config.globalSettings = <DoenetDocumentSettings>(
                (change.settings.doenet || defaultSettings)
            );
        }

        // Revalidate all open text documents
        documents.all().forEach(validateTextDocument);
    });

    // The viewer's diagnostics for a document the editor hasn't opened here
    // yet. A viewer whose core starts quickly (its compiled wasm shared by
    // the page) reports before the editor's first `didOpen` arrives; they
    // were dropped then, and the editor showed none of them until the
    // viewer reported again. They are kept and applied when the document
    // opens: they describe the source it opens with.
    const pendingAdditionalDiagnostics = new Map<string, Diagnostic[]>();

    connection.onRequest(
        DOENET_LSP_METHODS.setAdditionalDiagnostics,
        (params: { uri: string; additionalDiagnostics: Diagnostic[] }) => {
            const { uri, additionalDiagnostics } = params;
            const info = documentInfo.get(uri);
            if (!info) {
                pendingAdditionalDiagnostics.set(uri, additionalDiagnostics);
                return;
            }
            info.additionalDiagnostics = additionalDiagnostics;

            const textDocument = documents.get(uri);
            if (!textDocument) {
                connection.sendDiagnostics({
                    uri,
                    diagnostics: info.additionalDiagnostics,
                });
                return;
            }

            validateTextDocument(textDocument).catch(() => undefined);
        },
    );

    // The content of a text document has changed. This event is emitted
    // when the text document first opened or when its content has changed.
    documents.onDidChangeContent(async (change) => {
        const uri = change.document.uri;
        let info = documentInfo.get(uri);
        // The viewer's diagnostics that arrived before the document opened.
        let pending: Diagnostic[] | undefined;
        if (!info) {
            pending = pendingAdditionalDiagnostics.get(uri);
            pendingAdditionalDiagnostics.delete(uri);
            const autoCompleter = new AutoCompleter();
            info = {
                autoCompleter,
                additionalDiagnostics: [],
                rustState: "uninitialized",
            };
            documentInfo.set(uri, info);
        }
        info.autoCompleter.setSource(change.document.getText());
        // Additional diagnostics may no longer be relevant after the contents
        // of the file changes, except the ones that came before it opened.
        info.additionalDiagnostics.length = 0;
        if (pending) {
            info.additionalDiagnostics.push(...pending);
        }

        // Queue the rust-adapter source sync *now*, before this async handler
        // yields.  `updateSource` synchronously appends to the adapter's sync
        // chain, so a completion request processed during the yield below
        // already sees this change in the chain it awaits — without this, a
        // `$ref.` member completion can resolve against stale rust state.
        const rustSync = info.rustAdapter?.updateSource(
            info.autoCompleter.sourceObj,
        );

        if (info.rustState === "uninitialized") {
            // Fire-and-forget rust-core sub-worker bootstrap.  Diagnostics
            // should not wait for the worker to spin up.  The bootstrap is
            // also exposed as `rustReady` so a completion request that races
            // the boot can await it instead of being answered too early.
            info.rustState = "initializing";
            const capturedInfo = info;
            capturedInfo.rustReady = (async () => {
                let spawned: SpawnedRustCore | null = null;
                try {
                    // The cells core, through the core API, when the host
                    // gives its WebAssembly; otherwise the worker of
                    // `doenetWorkerUrl`.
                    if (config.cellsWasmUrl) {
                        const resolver = await getCellsResolver(
                            config.cellsWasmUrl,
                        );
                        if (resolver) {
                            spawned = {
                                core: resolver,
                                terminate: () => resolver.dispose(),
                            };
                            capturedInfo.coreDiagnostics = () =>
                                resolver.analyzedSource() ===
                                capturedInfo.autoCompleter.sourceObj.source
                                    ? resolver.diagnostics()
                                    : [];
                        }
                    } else {
                        spawned = await getRustCore(config.doenetWorkerUrl);
                    }
                    const currentInfo = documentInfo.get(uri);
                    // Document was closed (or replaced) while we were spawning
                    // the worker — release it and bail.
                    if (!currentInfo || currentInfo !== capturedInfo) {
                        spawned?.terminate();
                        return;
                    }
                    if (!spawned) {
                        capturedInfo.rustState = "unavailable";
                        capturedInfo.coreDiagnostics = undefined;
                        return;
                    }
                    // One adapter per document keeps rust-side state aligned
                    // with this document's AutoCompleter mappings.
                    const adapter = new RustResolverAdapter(
                        capturedInfo.autoCompleter.sourceObj,
                        {
                            core: spawned.core,
                            takesIndexComponentTypes:
                                TAKES_INDEX_COMPONENT_TYPES,
                        },
                    );
                    await adapter.init();
                    capturedInfo.rustCore = spawned.core;
                    capturedInfo.rustAdapter = adapter;
                    capturedInfo.rustCoreTerminate = spawned.terminate;
                    capturedInfo.autoCompleter.setRustResolverAdapter(adapter);
                    capturedInfo.rustState = "ready";
                    const latestDocument = documents.get(uri);
                    if (latestDocument) {
                        await validateTextDocument(latestDocument);
                    }
                } catch (error) {
                    spawned?.terminate();
                    capturedInfo.coreDiagnostics = undefined;
                    console.warn(
                        "Rust autocomplete unavailable; completions disabled for this document.",
                        error,
                    );
                    const currentInfo = documentInfo.get(uri);
                    if (currentInfo === capturedInfo) {
                        capturedInfo.rustState = "unavailable";
                    }
                }
            })();
        }

        // Diagnostics are derived from the JS-side DAST and must not wait on
        // the rust worker, so compute them before the rust sync settles.
        await validateTextDocument(change.document);

        // `updateSource` (queued above) resolves without rejecting — the
        // adapter logs and disables itself on a sync failure — so awaiting it
        // here just keeps the handler ordered.
        await rustSync;

        // The cells core's diagnostics are of the source it last analyzed,
        // which the sync just brought up to date: send them.
        if (rustSync && info.coreDiagnostics) {
            const latestDocument = documents.get(uri);
            if (latestDocument) {
                await validateTextDocument(latestDocument);
            }
        }
    });

    // Release per-document validation/autocomplete state when a document closes.
    documents.onDidClose((event) => {
        const info = documentInfo.get(event.document.uri);
        info?.rustCoreTerminate?.();
        documentInfo.delete(event.document.uri);
        pendingAdditionalDiagnostics.delete(event.document.uri);
    });

    async function validateTextDocument(
        textDocument: TextDocument,
    ): Promise<void> {
        // In this simple example we get the settings for every validate run.
        const info = documentInfo.get(textDocument.uri);
        if (!info) {
            return;
        }
        const errors = extractDastErrors(info.autoCompleter.sourceObj.dast);
        const diagnostics: Diagnostic[] = errors.map((error) => {
            // Honor the DAST node's `error_type`: deprecation notices
            // from `dast-normalize/deprecations.ts` are the canonical
            // source of `error_type: "warning"`.  Without this mapping
            // every DAST error rendered as a red error squiggle even
            // when the producing layer chose `warning`/`info`.  An
            // omitted `error_type` defaults to `Error` (matching the
            // worker's `convertNormalizedDast`, which only takes the
            // `_error`-component branch when the field isn't
            // `"warning"`/`"info"`).
            const severity =
                DAST_ERROR_TYPE_TO_LSP_SEVERITY[error.error_type ?? "error"];
            const diagnostic: Diagnostic = {
                message: error.message,
                severity,
                range: {
                    start: textDocument.positionAt(
                        error.position?.start?.offset || 0,
                    ),
                    end: textDocument.positionAt(
                        error.position?.end?.offset || 0,
                    ),
                },
                // The stable name of the situation, when the parser gave it
                // one (#1549), and the arguments that fill the message in.
                // The server renders nothing — `message` above is the English
                // the parser wrote — so these are here for what reads them
                // downstream: `dedupeLspDiagnostics` needs both to recognize
                // this record and the worker's re-rendered echo of it as one
                // diagnostic, and `code` is where a client looks for the name
                // to show or to link (#1548).
                ...(error.code === undefined ? {} : { code: error.code }),
                ...(error.args === undefined
                    ? {}
                    : { data: { args: error.args } }),
            };
            if (config.hasDiagnosticRelatedInformationCapability) {
                diagnostic.relatedInformation = [];
            }
            return diagnostic;
        });

        const schemaErrors = await info.autoCompleter.getSchemaViolations();
        diagnostics.push(...schemaErrors);

        // What the cells core finds wrong with the source, as a load would
        // report it: its errors and warnings. (Info and accessibility notes
        // are the editor's to show, behind its own toggles.)
        for (const record of info.coreDiagnostics?.() ?? []) {
            if (record.type !== "error" && record.type !== "warning") {
                continue;
            }
            diagnostics.push({
                message: record.message,
                severity:
                    record.type === "error"
                        ? DiagnosticSeverity.Error
                        : DiagnosticSeverity.Warning,
                range: {
                    start: textDocument.positionAt(
                        record.position?.start?.offset ?? 0,
                    ),
                    end: textDocument.positionAt(
                        record.position?.end?.offset ?? 0,
                    ),
                },
                ...(record.code === undefined ? {} : { code: record.code }),
                ...(record.args === undefined
                    ? {}
                    : { data: { args: record.args } }),
            });
        }

        // Dedupe within each severity+range pair before sending. Two
        // records collapse when they agree on their message, or — for
        // a diagnostic that carries a stable code — when they agree on
        // that code and the arguments filling it in, which is how two
        // renderings of one diagnostic in different languages still
        // recognize each other. The worker's `_error`-component
        // pipeline re-surfaces every parser DAST error as a runtime
        // diagnostic and pushes it back through
        // `additionalDiagnostics`, so without this pass the editor's
        // hover renders the same record twice (the Diagnostics tab
        // already dedupes via Core's `DiagnosticsManager`).
        //
        // The worker's copies go first because the dedupe keeps the first of
        // each pair, and of the two copies of a parser error only the worker's
        // has been through `DocViewer` and rendered in the reader's language.
        // Keeping the server's copy instead would leave the hover in English
        // while the Diagnostics tab beside it showed the same error
        // translated. Nothing downstream depends on the order — clients sort
        // diagnostics by position — so this decides only which of two
        // renderings of one error survives.
        const deduped = dedupeLspDiagnostics([
            ...info.additionalDiagnostics,
            ...diagnostics,
        ]);

        // Send the computed diagnostics to VSCode.
        connection.sendDiagnostics({
            uri: textDocument.uri,
            diagnostics: deduped,
        });
    }
}
