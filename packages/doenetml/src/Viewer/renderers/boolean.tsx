import React, { useContext } from "react";
import useDoenetRenderer, {
    UseDoenetRendererProps,
} from "../useDoenetRenderer";
import { textRendererStyle } from "@doenet/utils";
import { DocContext } from "../DocViewer";

interface BooleanSVs {
    [key: string]: any;
    hidden: boolean;
    text: string;
}

export default React.memo(function Boolean(props: UseDoenetRendererProps) {
    let { id, SVs } = useDoenetRenderer<BooleanSVs>(props, false);

    // Its words in the style the core sends, where it sends one (#4227).
    const { darkMode: textDarkMode } = useContext(DocContext) || {};
    const textStyle = SVs.selectedStyle
        ? textRendererStyle(textDarkMode ?? "light", SVs.selectedStyle)
        : undefined;

    if (SVs.hidden) {
        return null;
    }

    return (
        <span id={id} style={textStyle}>
            {SVs.text}
        </span>
    );
});
