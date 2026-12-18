import React from "react";
import { useCoreAction } from "../../utils/use-core-action";
import { BasicComponentWithPassthroughChildren } from "../types";
import { useAppSelector } from "../../state/hooks";
import { renderingOnServerSelector } from "../../state/redux-slices/global";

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
    const sendAction = useCoreAction(node);
    const { open, canBeClosed, sectionName, hide } = node.data.props;

    const onToggle = (e: React.SyntheticEvent<HTMLDetailsElement>) => {
        const nowOpen = e.currentTarget.open;
        if (nowOpen === open || (!nowOpen && !canBeClosed)) {
            return;
        }
        sendAction(nowOpen ? "revealSolution" : "closeSolution");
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
