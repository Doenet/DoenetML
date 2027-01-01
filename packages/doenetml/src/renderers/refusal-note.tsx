import React from "react";
import { createPortal } from "react-dom";
import { useAppStore } from "../state/hooks";
import { refusalNotes } from "../state/refusal-notes";
import { GraphErrorsContext } from "./doenet/_graph-errors";
import "./error.css";

/**
 * What the document refused of the reader's last action at element `id`
 * (an Enter that changed nothing, a change too large to make): a short
 * note after the element, announced politely, gone after a few seconds.
 * In a graph it is shown after the graph, where its error boxes go.
 */
export function RefusalNote({ id }: { id: number }) {
    const store = useAppStore();
    const notes = store.instance ? refusalNotes(store.instance) : undefined;
    const subscribe = React.useCallback(
        (wake: () => void) => notes?.subscribe(id, wake) ?? (() => {}),
        [notes, id],
    );
    const read = React.useCallback(() => notes?.get(id), [notes, id]);
    const note = React.useSyncExternalStore(subscribe, read, read);
    const graphErrors = React.useContext(GraphErrorsContext);
    const register = graphErrors?.register;
    const shown = note !== undefined;
    React.useEffect(() => {
        if (shown && register) return register();
    }, [shown, register]);
    if (!note) return null;
    const content = (
        <span
            className="doenet-refusal-note"
            role="status"
            data-refusal-reason={note.reason}
            data-refusal-code={note.code || undefined}
        >
            {note.message}
        </span>
    );
    if (graphErrors) {
        return graphErrors.box ? createPortal(content, graphErrors.box) : null;
    }
    return content;
}
