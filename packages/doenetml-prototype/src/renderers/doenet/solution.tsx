import React from "react";
import type { Action } from "@doenet/doenetml-worker";
import { BasicComponentWithPassthroughChildren } from "../types";
import { useAppDispatch, useAppSelector } from "../../state/hooks";
import { renderingOnServerSelector } from "../../state/redux-slices/global";
import { coreActions } from "../../state/redux-slices/core";
import classNames from "classnames";
import { DisclosureButton } from "./_disclosure";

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
 * (`revealSolution`), and closes again when it may be. Its heading is a
 * native button (`#<id>_button`), as in `DoenetViewer`.
 */
export const Solution: BasicComponentWithPassthroughChildren<SolutionData> = ({
    node,
    children,
    htmlId,
}) => {
    const onServer = useAppSelector(renderingOnServerSelector);
    const dispatch = useAppDispatch();
    const id = node.data.id;
    const { open, canBeClosed, sectionName, hide } = node.data.props;

    const toggle = () => {
        // Revealed by the core, which records it (`revealSolution`), and
        // closed again only where it may be.
        if (onServer || (open && !canBeClosed)) {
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
    const contentId = htmlId ? `${htmlId}_content` : undefined;
    return (
        <div className={classNames("solution", { open })} id={htmlId}>
            <DisclosureButton
                id={htmlId ? `${htmlId}_button` : undefined}
                className="solution-heading"
                open={open}
                contentId={contentId}
                onToggle={toggle}
            >
                {sectionName}
            </DisclosureButton>
            {open ? (
                <div className="solution-content" id={contentId}>
                    {children}
                </div>
            ) : null}
        </div>
    );
};
