import React from "react";
import type { Action } from "@doenet/doenetml-worker";
import { BasicComponent } from "../types";
import { useAppDispatch, useAppSelector } from "../../state/hooks";
import { coreActions } from "../../state/redux-slices/core";
import {
    darkModeSelector,
    renderingOnServerSelector,
} from "../../state/redux-slices/global";
import { doenetGlobalConfig } from "../../global-config";
import "./code-editor.css";

// The editor is loaded when a document first draws one, so a document
// without one does not load it.
const CodeMirror = React.lazy(() =>
    import("@doenet/codemirror").then((m) => ({ default: m.CodeMirror })),
);
// The results are a document of their own, drawn by `DoenetML` in a store
// of its own; loaded with the first code editor that shows them.
const DoenetML = React.lazy(() =>
    import("../../DoenetML").then((m) => ({ default: m.DoenetML })),
);

type CodeEditorData = {
    props: {
        /** The edit in progress, else the value. */
        immediateValue: string;
        /** The committed value. */
        value: string;
        /** CSS sizes. */
        width: string;
        height: string;
        readOnly: boolean;
        /** Whether the author asked for the DoenetML's results beside it. */
        showResults: boolean;
        showFormatter: boolean;
        resultsLocation: "bottom" | "start" | "end";
    };
};

/** How long typing pauses before the edit is committed, as the current
 * viewer's editor waits. */
const COMMIT_DELAY_MS = 3000;

/**
 * CodeEditor: a DoenetML editor (`@doenet/codemirror`). Each change is the
 * edit in progress (`updateImmediateValue`); it is committed
 * (`updateValue`) when the editor loses focus or typing pauses for three
 * seconds, as the current viewer does. With `showResults`, the committed
 * value is drawn beside it (`resultsLocation`) as a document of its own,
 * with its own store and worker, its ids prefixed by the editor's
 * (`<id>::`), as the current viewer's `EditorViewer` draws it.
 */
export const CodeEditor: BasicComponent<CodeEditorData> = ({
    node,
    htmlId,
}) => {
    const dispatch = useAppDispatch();
    const onServer = useAppSelector(renderingOnServerSelector);
    const darkMode = useAppSelector(darkModeSelector);
    const {
        immediateValue,
        value,
        width,
        height,
        readOnly,
        showResults,
        resultsLocation,
    } = node.data.props;
    const id = node.data.id;

    // What the editor holds: the core's edit, unless it is one the student
    // typed (the core's answer to a keystroke may arrive after the next),
    // which the editor already shows or has moved past.
    const [text, setText] = React.useState(immediateValue);
    const sent = React.useRef(immediateValue);
    const typed = React.useRef(new Set<string>());
    React.useEffect(() => {
        if (typed.current.has(immediateValue)) {
            if (immediateValue === sent.current) typed.current.clear();
            return;
        }
        typed.current.clear();
        sent.current = immediateValue;
        setText(immediateValue);
    }, [immediateValue]);

    const timer = React.useRef<number | null>(null);
    const pending = React.useRef(false);
    const commit = React.useCallback(() => {
        if (timer.current !== null) {
            window.clearTimeout(timer.current);
            timer.current = null;
        }
        if (!pending.current) return;
        pending.current = false;
        const action: Action = {
            component: "codeEditor",
            componentIdx: id,
            actionName: "updateValue",
            args: {},
        };
        dispatch(coreActions.dispatchAction(action));
    }, [dispatch, id]);
    React.useEffect(() => commit, [commit]);

    const onChange = React.useCallback(
        (source: string) => {
            if (source === sent.current) return;
            sent.current = source;
            typed.current.add(source);
            setText(source);
            pending.current = true;
            const action: Action = {
                component: "codeEditor",
                componentIdx: id,
                actionName: "updateImmediateValue",
                args: { text: source },
            };
            dispatch(coreActions.dispatchAction(action));
            if (timer.current !== null) window.clearTimeout(timer.current);
            timer.current = window.setTimeout(commit, COMMIT_DELAY_MS);
        },
        [dispatch, id, commit],
    );

    const plain = (
        <pre className="code-editor-plain" style={{ height }}>
            {text}
        </pre>
    );
    const editor = onServer ? (
        plain
    ) : (
        <React.Suspense fallback={plain}>
            <CodeMirror
                value={text}
                onChange={onChange}
                onBlur={commit}
                readOnly={readOnly}
                darkMode={darkMode ? "dark" : "light"}
                doenetWorkerUrl={doenetGlobalConfig.doenetWorkerUrl}
            />
        </React.Suspense>
    );
    const results =
        showResults && !onServer ? (
            <div className="code-editor-results">
                <React.Suspense fallback={null}>
                    <DoenetML
                        doenetML={value}
                        activityId={`${htmlId ?? id}`}
                        prefixForIds={`${htmlId ?? `doenet-id-${id}`}::`}
                        darkMode={darkMode ? "dark" : "light"}
                    />
                </React.Suspense>
            </div>
        ) : null;
    const beside = showResults && resultsLocation !== "bottom";

    return (
        <div
            className={`code-editor${beside ? ` code-editor-${resultsLocation}` : ""}`}
            id={htmlId}
            style={{ width }}
        >
            <div className="code-editor-source" style={{ height }}>
                {editor}
            </div>
            {results}
        </div>
    );
};
