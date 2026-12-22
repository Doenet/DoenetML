import React from "react";
import type { Action } from "@doenet/doenetml-worker";
import { FontAwesomeIcon } from "@fortawesome/react-fontawesome";
import type { IconProp } from "@fortawesome/fontawesome-svg-core";
import { faPuzzlePiece as puzzle } from "@fortawesome/free-solid-svg-icons";
import { BasicComponentWithPassthroughChildren } from "../types";
import { useAppDispatch } from "../../state/hooks";
import { coreActions } from "../../state/redux-slices/core";
import { suffixedId } from "../utils";
import { ClickToToggle, DisclosureButton } from "./_disclosure";
import "../../../../doenetml/src/Viewer/renderers/solution.css";

type SolutionData = {
    props: {
        /** Whether the student has revealed it; kept by the core. */
        open: boolean;
        canBeClosed: boolean;
        /** "Solution", or what the author named it. */
        sectionName: string;
        hide: boolean;
    };
};

/**
 * Solution: a disclosure the student reveals, which the core records
 * (`revealSolution`), and closes again when it may be. Drawn as
 * `DoenetViewer`'s `solution.tsx` draws it (#2927): an `<aside
 * class="solution">` holding a native button (`<id>_button`) with a
 * puzzle piece, its name and "(click to open)", then its content in
 * `<id>_content` while it is open. An open solution that can't be closed
 * keeps its button, marked disabled.
 */
export const Solution: BasicComponentWithPassthroughChildren<SolutionData> = ({
    node,
    children,
    htmlId,
}) => {
    const dispatch = useAppDispatch();
    const id = node.data.id;
    const { open, canBeClosed, sectionName, hide } = node.data.props;
    const contentId = suffixedId(htmlId, "_content");
    const cannotBeClosed = open && !canBeClosed;

    const toggle = () => {
        if (cannotBeClosed) {
            return;
        }
        const action: Action = {
            component: "solution",
            componentIdx: id,
            actionName: open ? "closeSolution" : "revealSolution",
            args: {},
        };
        dispatch(coreActions.dispatchAction(action));
    };

    if (hide) {
        return null;
    }
    return (
        <aside id={htmlId} style={{ margin: "12px 0" }} className="solution">
            <DisclosureButton
                className="solution-button"
                style={{
                    display: "block",
                    margin: open ? "12px 4px 0px 4px" : "12px 4px 12px 4px",
                    padding: "6px",
                    border: "2px solid var(--canvasText)",
                    borderTopLeftRadius: "5px",
                    borderTopRightRadius: "5px",
                    borderBottomLeftRadius: open ? "0px" : "5px",
                    borderBottomRightRadius: open ? "0px" : "5px",
                    backgroundColor: "var(--revealButtonSurface)",
                    cursor: "pointer",
                }}
                id={suffixedId(htmlId, "_button")}
                open={open}
                contentId={contentId}
                aria-disabled={cannotBeClosed ? "true" : undefined}
                onClick={toggle}
            >
                <FontAwesomeIcon
                    icon={puzzle as IconProp}
                    rotation={open ? undefined : 90}
                />{" "}
                {sectionName} <ClickToToggle open={open} />
            </DisclosureButton>
            <span
                id={contentId}
                style={
                    open
                        ? {
                              display: "block",
                              margin: "0px 4px 12px 4px",
                              padding: "6px",
                              border: "2px solid var(--canvasText)",
                              borderTop: "0px",
                              borderBottomLeftRadius: "5px",
                              borderBottomRightRadius: "5px",
                              backgroundColor: "var(--canvas)",
                          }
                        : { display: "none" }
                }
            >
                {open ? children : null}
            </span>
        </aside>
    );
};
