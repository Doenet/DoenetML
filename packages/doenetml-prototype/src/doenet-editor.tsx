import React from "react";
import {
    DoenetEditor as LegacyDoenetEditor,
    type DoenetEditorHandle,
} from "@doenet/doenetml";
import { DoenetML } from "./DoenetML";

/**
 * The props of `@doenet/doenetml`'s `DoenetEditor`, but the viewer, which
 * is always the prototype's `DoenetML`.
 */
export type DoenetEditorProps = Omit<
    React.ComponentPropsWithoutRef<typeof LegacyDoenetEditor>,
    "viewerComponent"
>;

export type { DoenetEditorHandle };

/**
 * The legacy editor (`@doenet/doenetml`'s `DoenetEditor`: source editor,
 * diagnostics, responses and accessibility panels, context help, variant
 * picker) around the prototype's `DoenetML`, which runs the document on
 * the cells core. It takes every prop of the legacy `DoenetEditor` but
 * `viewerComponent`, and its ref (`DoenetEditorHandle`).
 *
 * This is the stopgap from #3967, in place of a full editor of the
 * prototype's own (`EditorViewer`). It is called `DoenetEditor` because,
 * when the prototype becomes `@doenet/doenetml` (0.8), this is the name
 * hosts (`@doenet/standalone`'s `renderDoenetEditorToContainer`) call.
 *
 * `@doenet/doenetml` is external to this library's build, and its
 * stylesheet is not imported here: the host loads
 * `@doenet/doenetml/style.css` beside this library's `style.css`, as it
 * already does to show the legacy editor.
 */
export const DoenetEditor = React.forwardRef<
    DoenetEditorHandle,
    DoenetEditorProps
>(function DoenetEditor(props, ref) {
    return (
        <LegacyDoenetEditor {...props} ref={ref} viewerComponent={DoenetML} />
    );
});
