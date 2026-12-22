import React from "react";
import type { Action } from "@doenet/doenetml-worker";
import {
    BasicComponent,
    BasicComponentWithPassthroughChildren,
} from "../types";
import { useAppDispatch } from "../../state/hooks";
import { coreActions } from "../../state/redux-slices/core";

import "./_button.css";
import "./paginator.css";

type PaginatorData = {
    props: {
        /** The page shown, from 1. */
        currentPage: number;
        numPages: number;
    };
};

/**
 * A paginator: a block showing one of its children, a page, at a time. The
 * core sends the page shown alone (the current core's
 * `childIndicesToRender`); text between pages is not a page and is not
 * drawn.
 */
export const Paginator: BasicComponentWithPassthroughChildren<
    PaginatorData
> = ({ children, htmlId }) => {
    const pages = React.Children.toArray(children).filter(
        (child) => typeof child !== "string",
    );
    return (
        <div className="paginator" id={htmlId}>
            {pages}
        </div>
    );
};

type PaginatorControlsData = {
    props: {
        currentPage: number;
        numPages: number;
        disabled: boolean;
        /** The labels as the author wrote them; null for the defaults. */
        previousLabel: string | null;
        nextLabel: string | null;
        pageLabel: string | null;
    };
};

/**
 * A paginator's previous and next buttons, with the page they are on
 * between them ("Page 2 of 3"), as the current viewer draws them. Each
 * button asks for the page before or after the current one (`setPage`).
 */
export const PaginatorControls: BasicComponent<PaginatorControlsData> = ({
    node,
    htmlId,
}) => {
    const dispatch = useAppDispatch();
    const {
        currentPage,
        numPages,
        disabled,
        previousLabel,
        nextLabel,
        pageLabel,
    } = node.data.props;

    const setPage = React.useCallback(
        (number: number) => {
            const action: Action = {
                component: node.name,
                componentIdx: node.data.id,
                actionName: "setPage",
                args: { number },
            };
            dispatch(coreActions.dispatchAction(action));
        },
        [dispatch, node.name, node.data.id],
    );

    return (
        <div className="paginator-controls" id={htmlId}>
            <button
                type="button"
                className="button action-button"
                id={htmlId ? `${htmlId}_previous` : undefined}
                disabled={disabled || !(currentPage > 1)}
                onClick={() => setPage(currentPage - 1)}
            >
                {previousLabel ?? "Previous"}
            </button>{" "}
            <span className="paginator-status">
                {`${pageLabel ?? "Page"} ${currentPage} of ${numPages}`}
            </span>{" "}
            <button
                type="button"
                className="button action-button"
                id={htmlId ? `${htmlId}_next` : undefined}
                disabled={disabled || !(currentPage < numPages)}
                onClick={() => setPage(currentPage + 1)}
            >
                {nextLabel ?? "Next"}
            </button>
        </div>
    );
};
