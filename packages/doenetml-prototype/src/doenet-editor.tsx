import React from "react";
import {
    DoenetEditor as Editor,
    type DoenetEditorHandle,
    type DoenetEditorProps as EditorProps,
    type EditorHostProps,
} from "@doenet/doenetml-editor";
import { DoenetML } from "./DoenetML";
import { doenetGlobalConfig } from "./global-config";

declare const DOENETML_VERSION: string;

/**
 * The props of `@doenet/doenetml`'s `DoenetEditor`, but the viewer, which
 * is always the prototype's `DoenetML`.
 */
export type DoenetEditorProps = Omit<
    EditorProps,
    keyof EditorHostProps | "frame"
>;

export type { DoenetEditorHandle };

/** The editor's language server runs the cells core, as the viewer does. */
const getLanguageServerCore = () => ({
    cellsWasmUrl: doenetGlobalConfig.doenetCellsWasmUrl ?? undefined,
});

/**
 * The editor both viewers share (`@doenet/doenetml-editor`: source editor,
 * diagnostics, responses and accessibility panels, context help, variant
 * picker) around the prototype's `DoenetML`, which runs the document on
 * the cells core. It takes every prop of `@doenet/doenetml`'s `DoenetEditor`
 * but `viewerComponent`, and its ref (`DoenetEditorHandle`).
 *
 * This is the stopgap from #3967, in place of a full editor of the
 * prototype's own (`EditorViewer`). It is called `DoenetEditor` because,
 * when the prototype becomes `@doenet/doenetml` (0.8), this is the name
 * hosts (`@doenet/standalone`'s `renderDoenetEditorToContainer`) call.
 *
 * The editor's stylesheet is not imported here: the host loads
 * `@doenet/doenetml-editor/style.css` beside this library's `style.css`.
 */
export const DoenetEditor = React.forwardRef<
    DoenetEditorHandle,
    DoenetEditorProps
>(function DoenetEditor(
    {
        addVirtualKeyboard = true,
        externalVirtualKeyboardProvided = false,
        ...props
    },
    ref,
) {
    // One virtual keyboard, the prototype viewer's, which its math inputs
    // type with. The editor draws none of its own: it has a keyboard only
    // in a `frame`, and is given none here, because two would share the
    // page's one tray. The one drawn second would take it over, and the
    // first one's keys, taken away while MathJax is still starting, made
    // its MathJax typeset `null` and throw an uncaught "Typesetting failed".
    const Viewer = React.useMemo(
        () =>
            function EditorViewerDoenetML(
                viewerProps: React.ComponentProps<typeof DoenetML>,
            ) {
                return (
                    <DoenetML
                        {...viewerProps}
                        addVirtualKeyboard={addVirtualKeyboard}
                        externalVirtualKeyboardProvided={
                            externalVirtualKeyboardProvided
                        }
                    />
                );
            },
        [addVirtualKeyboard, externalVirtualKeyboardProvided],
    );
    return (
        <Editor
            {...props}
            ref={ref}
            addVirtualKeyboard={false}
            viewerComponent={Viewer}
            getLanguageServerCore={getLanguageServerCore}
            doenetmlVersion={DOENETML_VERSION}
        />
    );
});
