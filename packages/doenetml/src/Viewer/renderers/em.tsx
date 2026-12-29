import React, { useContext } from "react";
import useDoenetRenderer, {
    UseDoenetRendererProps,
} from "../useDoenetRenderer";
import { MarkupSVsBase, renderMarkupBody } from "./utils/markupRenderer";
import { textRendererStyle } from "@doenet/utils";
import { DocContext } from "../DocViewer";

interface EmSVs extends MarkupSVsBase {
    [key: string]: any;
}

export default React.memo(function Em(props: UseDoenetRendererProps) {
    const { id, SVs, children } = useDoenetRenderer<EmSVs>(props);

    // Its words in the style the core sends, where it sends one (#4227).
    const { darkMode: textDarkMode } = useContext(DocContext) || {};
    const textStyle = SVs.selectedStyle
        ? textRendererStyle(textDarkMode ?? "light", SVs.selectedStyle)
        : undefined;

    const body = renderMarkupBody({ SVs, children });
    if (body === null) {
        return null;
    }
    return (
        <em id={id} style={textStyle}>
            {body}
        </em>
    );
});
