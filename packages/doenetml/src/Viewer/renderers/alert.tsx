import React, { useContext } from "react";
import useDoenetRenderer, {
    UseDoenetRendererProps,
} from "../useDoenetRenderer";
import { addCommasForCompositeRanges } from "./utils/composites";
import { textRendererStyle } from "@doenet/utils";
import { DocContext } from "../DocViewer";

interface AlertSVs {
    [key: string]: any;
    hidden: boolean;
    _compositeReplacementActiveRange?: any;
}

export default React.memo(function Alert(props: UseDoenetRendererProps) {
    let { id, SVs, children } = useDoenetRenderer<AlertSVs>(props);

    // Its words in the style the core sends, where it sends one (#4227).
    const { darkMode: textDarkMode } = useContext(DocContext) || {};
    const textStyle = SVs.selectedStyle
        ? textRendererStyle(textDarkMode ?? "light", SVs.selectedStyle)
        : undefined;

    if (SVs.hidden) {
        return null;
    }

    if (SVs._compositeReplacementActiveRange) {
        children = addCommasForCompositeRanges({
            children,
            compositeReplacementActiveRange:
                SVs._compositeReplacementActiveRange,
            startInd: 0,
            endInd: children.length - 1,
        });
    }

    return (
        <strong id={id} style={textStyle}>
            {children}
        </strong>
    );
});
