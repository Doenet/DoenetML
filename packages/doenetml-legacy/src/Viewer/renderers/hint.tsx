import React, { useRef } from "react";
import useDoenetRenderer, {
    UseDoenetRendererProps,
} from "../useDoenetRenderer";
import { FontAwesomeIcon } from "@fortawesome/react-fontawesome";
import { faLightbulb as lightOff } from "@fortawesome/free-solid-svg-icons";
import { faLightbulb as lightOn } from "@fortawesome/free-regular-svg-icons";
import { useRecordVisibilityChanges } from "../../utils/visibility";

import { addCommasForCompositeRanges } from "./utils/composites";
import { useChromeLangDir, useT } from "../../utils/i18n";
import { clickToToggleLabel } from "./utils/disclosure";
import { DisclosureButton } from "./utils/DisclosureButton";
import "@doenet/doenetml-editor/styles/renderers/hint.css";
import { NoClickTargetContext } from "./utils/ClickTarget";

interface HintSVs {
    [key: string]: any;
    showHints: boolean;
    open: boolean;
    title: string;
    titleChildName?: string;
    _compositeReplacementActiveRange?: any;
}

export default React.memo(function Hint(props: UseDoenetRendererProps) {
    let { id, SVs, children, actions, callAction } =
        useDoenetRenderer<HintSVs>(props);

    const t = useT();

    const ref = useRef(null);
    const contentId = id + "_content";

    useRecordVisibilityChanges(ref, callAction, actions);

    if (!SVs.showHints) {
        return null;
    }

    let title;
    let removedChildInd = null;
    // BADBADBAD: need to redo how getting the title child
    // getting it using the internal guts of componentInstructions
    // is just asking for trouble
    if (SVs.titleChildName) {
        for (let [ind, child] of children.entries()) {
            //child might be null or a string
            if (
                (child as any)?.props?.componentInstructions?.componentIdx ===
                SVs.titleChildName
            ) {
                title = children[ind];
                children.splice(ind, 1); // remove title
                removedChildInd = ind;
                break;
            }
        }
    }

    if (!title) {
        title = SVs.title;
    }

    //let twirlIcon = <FontAwesomeIcon icon={twirlIsClosed} />;
    let icon = <FontAwesomeIcon icon={lightOff} />;
    let info = null;
    let infoBlockStyle: React.CSSProperties = { display: "none" };
    let onClickFunction = () => {
        callAction({
            action: actions.revealHint,
        });
    };

    const openCloseText = clickToToggleLabel(t, SVs.open);
    // The heading is mixed: `title` is the author's and follows the document,
    // while "(click to open)" is the reader's. Only the chrome half
    // re-declares itself, and only where the two directions disagree.
    const chromeLangDir = useChromeLangDir();

    if (SVs.open) {
        if (SVs._compositeReplacementActiveRange) {
            children = addCommasForCompositeRanges({
                children,
                compositeReplacementActiveRange:
                    SVs._compositeReplacementActiveRange,
                startInd: 0,
                endInd: children.length - 1,
                removedInd: removedChildInd,
            });
        }

        // twirlIcon = <FontAwesomeIcon icon={twirlIsOpen} />;
        icon = <FontAwesomeIcon icon={lightOn} />;
        info = children;
        infoBlockStyle = {
            display: "block",
            margin: "0px 4px 12px 4px",
            padding: "6px",
            border: "2px solid var(--canvasText)",
            borderTop: "0px",
            borderBottomLeftRadius: "5px",
            borderBottomRightRadius: "5px",
            backgroundColor: "var(--canvas)",
        };
        onClickFunction = () => {
            callAction({
                action: actions.closeHint,
            });
        };
    }

    return (
        <aside id={id} key={id} ref={ref}>
            {/* A native button (`DisclosureButton`): Enter and Space fire its `click`, and
                `aria-expanded` carries the state, so the "(click to open)"
                words are hidden from its accessible name. */}
            <DisclosureButton
                className="hint-title"
                style={{
                    margin: SVs.open ? "12px 4px 0px 4px" : "12px 4px 12px 4px",
                    borderBottomLeftRadius: SVs.open ? "0px" : "5px",
                    borderBottomRightRadius: SVs.open ? "0px" : "5px",
                }}
                data-test="hint-heading"
                open={SVs.open}
                contentId={contentId}
                onClick={onClickFunction}
            >
                {" "}
                {icon}{" "}
                <NoClickTargetContext.Provider value={true}>
                    {title}
                </NoClickTargetContext.Provider>{" "}
                <span {...chromeLangDir} aria-hidden="true">
                    {openCloseText}
                </span>
            </DisclosureButton>
            <span id={contentId} style={infoBlockStyle}>
                {info}
            </span>
        </aside>
    );
});
