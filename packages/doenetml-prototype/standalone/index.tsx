/**
 * The prototype viewer, on the cells core, for a host page: the API of
 * `@doenet/standalone` (`renderDoenetViewerToContainer`,
 * `renderDoenetEditorToContainer`, the style-palette globals), drawn with
 * the prototype's `DoenetML` and, in a chunk of its own loaded when an
 * editor is first drawn (`./editor`), its `DoenetEditor`. Built as an ES
 * module (`vite.standalone.config.ts`) with `doenetml-worker/cells-worker.js` and
 * the cells core's WebAssembly beside it, and a stylesheet whose every rule
 * is scoped to the containers the bundle draws into, so the host page is
 * not restyled. `@doenet/doenetml-iframe` loads it as its `standaloneUrl`.
 */
import React from "react";
import ReactDOM from "react-dom/client";
import { getStylePalette, getStylePalettes } from "@doenet/utils";
// The viewer itself, not `../src/index`: that also exports `DoenetEditor`,
// the legacy editor around the viewer, which brings all of
// `@doenet/doenetml` with it (its stylesheets are side effects), the JS
// core's viewer and worker included. The editor is `./editor`'s chunk.
import "../src/styles/index.css";
import "@doenet/ui-components/style.css";
import "./portals.css";
import { DoenetML } from "../src/DoenetML";
import type { EditorViewer as EagerEditorViewer } from "../src/editor/editor-viewer";
import type { DoenetEditorHandle } from "../src/doenet-editor";
import type { DiagnosticsTabId } from "@doenet/doenetml";
import { doenetGlobalConfig, recordCellsWasmUrl } from "../src/global-config";
import { ResizeWatcher } from "../../standalone/src/resize-watcher";
import { KEYBOARD_KEYS_PROTOCOL } from "@doenet/virtual-keyboard";

// Injected by vite.
declare const DOENETML_VERSION: string;
declare const CELLS_WORKER_FILE: string;
declare const CELLS_WASM_FILE: string;

/** The cells core's worker and wasm in the bundle's `doenetml-worker/`:
 * in the directory the build names by their content
 * (`vite.standalone.config.ts`), so a host can serve them `immutable`;
 * at its top outside the build. */
const WORKER_FILE =
    typeof CELLS_WORKER_FILE === "string"
        ? CELLS_WORKER_FILE
        : "cells-worker.js";
const WASM_FILE =
    typeof CELLS_WASM_FILE === "string"
        ? CELLS_WASM_FILE
        : "cells_wasm_bg.wasm";

export { React, ReactDOM, DoenetML };

/** The editor around a viewer, in a chunk of its own with CodeMirror, the
 * language server and the downloads (about 2.3 MB the eager chunk would
 * otherwise carry for every page that only shows documents), loaded when
 * one is first drawn. */
const LazyEditorViewer = React.lazy(() =>
    import("../src/editor/editor-viewer").then((m) => ({
        default: m.EditorViewer,
    })),
);

/** `EditorViewer` (`../src/editor/editor-viewer`), drawn once its chunk has
 * loaded. */
export function EditorViewer(
    props: React.ComponentProps<typeof EagerEditorViewer>,
) {
    return (
        <React.Suspense fallback={null}>
            <LazyEditorViewer {...props} />
        </React.Suspense>
    );
}
export { getStylePalettes, getStylePalette };
export const version: string = DOENETML_VERSION;

/** The class every container the bundle draws into gets: the bundle's
 * stylesheet reaches nothing outside an element that has it. */
export const CONTAINER_CLASS = "doenet-standalone";

/** The cells core's worker beside this script (`file`, in its
 * `doenetml-worker/`); `null` where the script's own URL is unknown. */
export function cellsWorkerUrlBeside(
    scriptUrl: string | undefined,
    file: string = WORKER_FILE,
) {
    if (!scriptUrl) return null;
    try {
        return new URL(`./doenetml-worker/${file}`, scriptUrl).href;
    } catch {
        return null;
    }
}

/**
 * A URL `new Worker` accepts for the worker at `url`: itself on this page's
 * origin; otherwise a same-origin bootstrap that records the real URL
 * (`__doenetWorkerScriptUrl`, so the worker fetches its WebAssembly from
 * beside it) and imports it, since a page cannot start a worker from
 * another origin.
 */
export function workerUrlForPage(url: string, pageUrl: string): string {
    if (new URL(url).origin === new URL(pageUrl, url).origin) return url;
    return URL.createObjectURL(
        new Blob(
            [
                `self.__doenetWorkerScriptUrl = ${JSON.stringify(url)};\n`,
                `importScripts(${JSON.stringify(url)});\n`,
            ],
            { type: "application/javascript" },
        ),
    );
}

/**
 * This script's URL: the script being run, or, where that is not known (as
 * in a module script, which the iframe wrapper loads it as), the page's
 * script whose URL names this bundle.
 */
export function bundleScriptUrl(doc: Document): string | undefined {
    const current = doc.currentScript as HTMLScriptElement | null;
    if (current?.src) return current.src;
    const scripts = [...doc.querySelectorAll("script[src]")].map(
        (s) => (s as HTMLScriptElement).src,
    );
    return scripts
        .reverse()
        .find((src) => /doenet-standalone[^/]*\.js(\?|#|$)/.test(src));
}

const scriptUrl =
    typeof document !== "undefined" ? bundleScriptUrl(document) : undefined;
const besideScript = cellsWorkerUrlBeside(scriptUrl);
if (besideScript && typeof window !== "undefined") {
    const workerUrl = workerUrlForPage(besideScript, window.location.href);
    doenetGlobalConfig.doenetCellsWorkerUrl = workerUrl;
    // The wasm the page compiles for its documents (`doenetCellsWasmUrl`),
    // beside the worker, where a worker left to fetch its own fetches it,
    // also behind a cross-origin bootstrap.
    const wasmUrl = cellsWorkerUrlBeside(scriptUrl, WASM_FILE);
    if (wasmUrl) recordCellsWasmUrl(workerUrl, wasmUrl);
}

/** The DoenetML of `container`: `source`, or its
 * `<script type="text/doenetml">` child's. */
function sourceOf(container: Element, source: string | undefined) {
    if (!(container instanceof Element)) {
        throw new Error("Container must be an DOM element");
    }
    if (source) return source;
    const script = container.querySelector('script[type="text/doenetml"]');
    if (!script) {
        throw new Error(
            'If doenetMlSource is not provided, a <script type="text/doenetml"> child containing the DoenetML source code must be present',
        );
    }
    return script.innerHTML;
}

/** The container's `data-doenet-*` attributes, by camel-cased name, with
 * "true" and "false" as booleans. */
function dataAttributes(container: Element): Record<string, any> {
    const attrs: Record<string, any> = {};
    for (const attr of container.attributes) {
        if (!attr.name.startsWith("data-doenet")) continue;
        const name = attr.name
            .replace(/^data-doenet-/, "")
            .replace(/-([a-z])/g, (g) => g[1].toUpperCase());
        attrs[name] =
            attr.value === "true"
                ? true
                : attr.value === "false"
                  ? false
                  : attr.value;
    }
    return attrs;
}

/**
 * A container's `data-doenet-*` attributes (`dataAttributes`) sorted as
 * `@doenet/standalone` sorts them: the viewer props among them, whether to
 * send resize events, and the rest, which are flags (`maxNumAttempts` as a
 * number, or `null` for none).
 */
export function viewerAttributes(attrs: Record<string, any>): {
    props: {
        addVirtualKeyboard?: boolean;
        mathjaxUrl?: string;
        useExistingMathjax?: boolean;
        documentLocale?: string;
        uiLocale?: string;
    };
    flags: Record<string, any>;
    sendResizeEvents?: boolean;
} {
    const {
        addVirtualKeyboard,
        sendResizeEvents,
        mathjaxUrl,
        useExistingMathjax,
        documentLocale,
        uiLocale,
        ...flags
    } = attrs;
    if (typeof flags.maxNumAttempts === "string") {
        const cap = Number(flags.maxNumAttempts);
        flags.maxNumAttempts =
            flags.maxNumAttempts.trim() === "" || Number.isNaN(cap)
                ? null
                : cap;
    }
    // Only the attributes the container has, so a prop's own default holds
    // for the rest.
    const props = Object.fromEntries(
        Object.entries({
            addVirtualKeyboard,
            mathjaxUrl,
            useExistingMathjax,
            documentLocale,
            uiLocale,
        }).filter(([, value]) => value !== undefined),
    );
    return { props, flags, sendResizeEvents };
}

const roots = new WeakMap<Element, ReactDOM.Root>();
const resizeWatchers = new WeakMap<Element, ResizeWatcher>();

/** The React root drawing into `container`, made once: a repeat call
 * renders in place. */
function rootOf(container: Element) {
    container.classList.add(CONTAINER_CLASS);
    let root = roots.get(container);
    if (!root) {
        root = ReactDOM.createRoot(container);
        roots.set(container, root);
    }
    return root;
}

/**
 * Render the viewer into `container`, as `@doenet/standalone` does: the
 * flags from its `data-doenet-*` attributes and `config.flags`, the rest of
 * `config` as the viewer's props. Repeat calls with one container render in
 * place.
 */
export function renderDoenetViewerToContainer(
    container: Element,
    doenetMLSource?: string,
    config?: Record<string, any>,
) {
    const source = sourceOf(container, doenetMLSource);
    const {
        props: attributeProps,
        flags,
        sendResizeEvents,
    } = viewerAttributes(dataAttributes(container));
    const { flags: configFlags, initializedCallback, ...props } = config ?? {};
    Object.assign(flags, configFlags);

    let resizeWatcher = resizeWatchers.get(container);
    if (sendResizeEvents && !resizeWatcher) {
        resizeWatcher = new ResizeWatcher();
        resizeWatcher.watch(container as HTMLElement);
        resizeWatchers.set(container, resizeWatcher);
    }

    rootOf(container).render(
        <DoenetML
            {...attributeProps}
            {...props}
            doenetML={source}
            flags={flags}
            initializedCallback={(arg) => {
                // Heights go to the host once the document is drawn, not
                // while it is still empty (#1434).
                resizeWatcher?.markReady();
                initializedCallback?.(arg);
            }}
        />,
    );
}

/** The editor's handle (`DoenetEditorHandle`), as `@doenet/standalone`
 * returns it. */
export type StandaloneEditorHandle = Pick<
    DoenetEditorHandle,
    "openDiagnosticsTab" | "closeDiagnosticsPanel" | "updateRenderedView"
>;

/** The editor, a chunk of its own (`./editor`), loaded when one is first
 * drawn, and drawn once its stylesheet has loaded. */
const LazyDoenetEditor = React.lazy(() =>
    import("./editor").then(async (editor) => {
        await editor.stylesheetLoaded;
        return editor;
    }),
);

/**
 * The handle of the editor drawn into each container, one per container
 * across repeat calls, as `@doenet/standalone` keeps it: its calls go to
 * the editor once it is drawn, and wait for it until then (the editor's
 * chunk is still loading, or React has not committed yet).
 */
type EditorHandleEntry = {
    mounted: DoenetEditorHandle | null;
    pending: ((h: DoenetEditorHandle) => void)[];
    handle: StandaloneEditorHandle;
    ref: (h: DoenetEditorHandle | null) => void;
};
const editorHandles = new WeakMap<Element, EditorHandleEntry>();

function editorHandleOf(container: Element) {
    let entry = editorHandles.get(container);
    if (!entry) {
        const e: EditorHandleEntry = {
            mounted: null,
            pending: [],
            handle: null as unknown as StandaloneEditorHandle,
            ref: (h: DoenetEditorHandle | null) => {
                e.mounted = h;
                if (h) {
                    for (const action of e.pending.splice(0)) action(h);
                } else {
                    e.pending.length = 0;
                }
            },
        };
        const call = (action: (h: DoenetEditorHandle) => void) => {
            if (e.mounted) action(e.mounted);
            else e.pending.push(action);
        };
        e.handle = {
            openDiagnosticsTab: (tabId: DiagnosticsTabId) =>
                call((h) => h.openDiagnosticsTab(tabId)),
            closeDiagnosticsPanel: () => call((h) => h.closeDiagnosticsPanel()),
            updateRenderedView: () => call((h) => h.updateRenderedView()),
        };
        editorHandles.set(container, e);
        entry = e;
    }
    return entry;
}

/**
 * Render the editor, with the viewer beside it, into `container`, as
 * `@doenet/standalone` does: the prototype's `DoenetEditor` (the legacy
 * editor around the prototype's viewer), given the container's
 * `addVirtualKeyboard`, MathJax and locale attributes and then `config` as
 * its props, and return its handle (`StandaloneEditorHandle`). Repeat calls
 * with one container render in place and return the same handle.
 */
export function renderDoenetEditorToContainer(
    container: Element,
    doenetMLSource?: string,
    config?: Record<string, any>,
): StandaloneEditorHandle {
    const source = sourceOf(container, doenetMLSource);
    // The editor takes no flags, so only these attributes count.
    const {
        addVirtualKeyboard,
        mathjaxUrl,
        useExistingMathjax,
        documentLocale,
        uiLocale,
    } = dataAttributes(container);
    const entry = editorHandleOf(container);
    rootOf(container).render(
        <React.Suspense fallback={null}>
            <LazyDoenetEditor
                ref={entry.ref}
                doenetML={source}
                addVirtualKeyboard={addVirtualKeyboard}
                mathjaxUrl={mathjaxUrl}
                useExistingMathjax={useExistingMathjax}
                documentLocale={documentLocale}
                uiLocale={uiLocale}
                {...config}
            />
        </React.Suspense>,
    );
    return entry.handle;
}

// The globals a page that loads this bundle by URL calls, as
// `@doenet/standalone` installs them.
if (typeof window !== "undefined") {
    const target = window as unknown as Record<string, unknown>;
    target.renderDoenetViewerToContainer = renderDoenetViewerToContainer;
    target.renderDoenetEditorToContainer = renderDoenetEditorToContainer;
    target.getDoenetStylePalettes = getStylePalettes;
    target.getDoenetStylePalette = getStylePalette;
    // The keyboard keys protocol this bundle's viewer speaks: embedded by
    // doenetml-iframe, it tells the page's tray whether its document wants
    // the keys (`IframeKeysMessage`), so the page loads MathJax for them
    // only when they are needed.
    target.doenetKeyboardKeys = KEYBOARD_KEYS_PROTOCOL;
}
