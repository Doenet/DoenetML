import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { useAppSelector } from "../../state/hooks";
import { renderingOnServerSelector } from "../../state/redux-slices/global";
import { useCore } from "./_core";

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
 * (`revealSolution`), and closes again when it may be.
 */
export const Solution: BasicComponentWithPassthroughChildren<SolutionData> = ({
    node,
    children,
    htmlId,
}) => {
    const onServer = useAppSelector(renderingOnServerSelector);
    const core = useCore();
    const id = node.data.id;
    const { open, canBeClosed, sectionName, hide } = node.data.props;

    const onToggle = (e: React.SyntheticEvent<HTMLDetailsElement>) => {
        const nowOpen = e.currentTarget.open;
        if (nowOpen === open || (!nowOpen && !canBeClosed)) {
            return;
        }
        // Opening asks the host first when the flags say so; closing is
        // a request for `open`.
        if (nowOpen) {
            core.revealSolution(id);
        } else {
            core.requestProp(id, "open", false);
        }
    };

    if (hide) {
        return null;
    }
    return (
        <details
            className="solution"
            id={htmlId}
            open={open}
            onToggle={onServer ? undefined : onToggle}
        >
            <summary>{sectionName}</summary>
            {open ? children : null}
        </details>
    );
};
