# DoenetML

Semantic markup for building interactive web activities.
[Read more about Doenet](https://www.doenet.org)

```xml
<p>Drag the point to the 4th quadrant.</p>
<graph>
    <point xs='2 3'/>
</graph>
```

## Install

```bash
npm install @doenet/doenetml react react-dom math-expressions
```

```tsx
import { DoenetViewer } from "@doenet/doenetml/doenetml-inline-worker.js";
import "@doenet/doenetml/style.css";

export function App() {
    return <DoenetViewer doenetML="<p>1+1 = <number>1+1</number></p>" />;
}
```

That is all, in a Vite app too, if `@doenet/doenetml` and `math-expressions` are
in the app's own `node_modules`. If they are in a folder above the app, as in a
workspace with several apps, Vite's development server also needs these lines in
the app's `vite.config.js`, or no document starts there. `vite build` works
without them.

```js
export default {
    optimizeDeps: {
        exclude: ["math-expressions"],
        include: ["math-expressions > mathjs"],
    },
};
```

Documents run in a web worker, with a WebAssembly file beside it. The entries
differ in where the two come from:

| Entry                         | The worker                                                                                       |
| ----------------------------- | ------------------------------------------------------------------------------------------------ |
| `doenetml-inline-worker.js`   | Is in the entry itself, 12.5 MB. Nothing to serve.                                               |
| `doenetml-external-worker.js` | Loads from `doenetml-worker/` beside the entry, or from where `setExternalCoreWorkerUrl` says.   |
| `@doenet/doenetml`            | Loads from `/doenetml-worker/` on your site: copy the package's `doenetml-worker/` folder there. |

A bundler puts the external entry in a file of your app's and leaves
`doenetml-worker/` behind. Copy the package's `doenetml-worker/` folder beside
that file (in a Vite app, into `dist/assets/`), or serve it from anywhere and
call `setExternalCoreWorkerUrl` with the absolute URL of a file in it,
`…/doenetml-worker/index.js`, before drawing a document. With webpack, always
call it: webpack writes the entry's address on the build machine into the app.

To load neither React nor a bundler, use
[`@doenet/standalone`](https://www.npmjs.com/package/@doenet/standalone).

## DoenetEditor

### Programmatic control of the diagnostics panel

`<DoenetEditor>` exposes a ref handle (`DoenetEditorHandle`) so embedding apps
can open or close the diagnostics/responses panel and switch between its tabs
(`"errors" | "warnings" | "info" | "accessibility" | "responses" | "help"`).
Each call is independent, so re-clicking a link after the user has closed the
panel reopens it without consumer state management.

```tsx
import { useRef } from "react";
import {
    DoenetEditor,
    type DoenetEditorHandle,
} from "@doenet/doenetml/doenetml-inline-worker.js";

function App() {
    const editorRef = useRef<DoenetEditorHandle>(null);
    return (
        <>
            <button
                onClick={() =>
                    editorRef.current?.openDiagnosticsTab("accessibility")
                }
            >
                Show accessibility violations
            </button>
            <button
                onClick={() => editorRef.current?.closeDiagnosticsPanel()}
            >
                Close panel
            </button>
            <DoenetEditor ref={editorRef} doenetML="..." />
        </>
    );
}
```

For the "open with the panel already on a tab on first paint" case, set
`initialOpenTab`. Reactive changes after mount are ignored — use the ref
handle for runtime control.

```tsx
<DoenetEditor doenetML="..." initialOpenTab="accessibility" />
```

If the editor may be lazy-mounted (e.g., the link is in a different panel of
your app from the editor embed), combine the two: pass `initialOpenTab` on
first mount, then use the ref handle on subsequent clicks.

```tsx
// `DiagnosticsTabId` is a type, exported beside `DoenetEditorHandle`.
const [showEditor, setShowEditor] = useState(false);
const [pendingTab, setPendingTab] = useState<
    DiagnosticsTabId | undefined
>(undefined);
const editorRef = useRef<DoenetEditorHandle>(null);

function onLinkClick(tab: DiagnosticsTabId) {
    if (showEditor && editorRef.current) {
        editorRef.current.openDiagnosticsTab(tab);
    } else {
        setShowEditor(true);
        setPendingTab(tab);
    }
}

return (
    showEditor && (
        <DoenetEditor
            ref={editorRef}
            doenetML="..."
            initialOpenTab={pendingTab}
        />
    )
);
```

### Programmatically updating the rendered view

The same ref handle exposes `updateRenderedView()`, the programmatic
equivalent of clicking the editor's "Update" button. Use it to flush any
pending edits to the viewer so the next `diagnosticsSummaryCallback`
reflects the current editor buffer rather than stale state. If the source
hasn't changed and the document hasn't been interacted with, the call is a
no-op (matching the visually-disabled button). When `showViewer={false}`,
the call is ignored with a `console.warn`.

```tsx
function App() {
    const editorRef = useRef<DoenetEditorHandle>(null);
    return (
        <>
            <button onClick={() => editorRef.current?.updateRenderedView()}>
                Update viewer
            </button>
            <DoenetEditor
                ref={editorRef}
                doenetML="..."
                diagnosticsSummaryCallback={(summary, doenetML) => {
                    // `doenetML` here is the source the viewer rendered against,
                    // so you can correlate the summary with what the user typed
                    // before pressing your "Update" trigger.
                }}
            />
        </>
    );
}
```
