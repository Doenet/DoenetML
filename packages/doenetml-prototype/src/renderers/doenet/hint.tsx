import React from "react";
import type { Action } from "@doenet/doenetml-worker";
import { BasicComponentWithPassthroughChildren } from "../types";
import { useAppDispatch, useAppSelector } from "../../state/hooks";
import { renderingOnServerSelector } from "../../state/redux-slices/global";
import { coreActions } from "../../state/redux-slices/core";
import { useContentT } from "../../i18n";

type HintData = {
    props: {
        /** Whether the student has opened the hint; kept by the core. */
        open: boolean;
        /** The id of its title (its last `<title>` child), drawn in its
         * heading; none for "Hint". */
        title?: number | null;
    };
};

/**
 * Hint renders a disclosure that shows its children when opened. Its
 * heading is its title, else "Hint", as in `DoenetViewer`.
 *
 * Sample code
 * -----------
 * ```
   <hint><p>Try factoring first.</p></hint>
  ```
 */
export const Hint: BasicComponentWithPassthroughChildren<HintData> = ({
    node,
    children,
    htmlId,
}) => {
    // A hint's default title is the document's word (`hint-title` in the
    // `content` catalogs), in the document's language.
    const t = useContentT();
    const onServer = useAppSelector(renderingOnServerSelector);
    const id = node.data.id;
    const { open, title } = node.data.props;
    // Its title is drawn in its heading, not with its content.
    const titleAt =
        title == null
            ? -1
            : node.children.findIndex(
                  (c) => typeof c === "object" && c.id === title,
              );
    const childList = React.Children.toArray(children);
    const heading =
        titleAt === -1
            ? t("hint-title", undefined, "Hint")
            : childList[titleAt];
    const content =
        titleAt === -1 ? children : childList.filter((_, i) => i !== titleAt);

    const dispatch = useAppDispatch();

    const onToggle = React.useCallback(
        (e: React.SyntheticEvent<HTMLDetailsElement>) => {
            const nowOpen = e.currentTarget.open;
            if (nowOpen === open) {
                return;
            }
            const action: Action = {
                component: "hint",
                componentIdx: id,
                actionName: "toggle",
                args: { open: nowOpen },
            };
            dispatch(coreActions.dispatchAction(action));
        },
        [dispatch, id, open],
    );

    return (
        <details
            className="hint"
            id={htmlId}
            open={open}
            onToggle={onServer ? undefined : onToggle}
        >
            <summary data-test="hint-heading">{heading}</summary>
            {open ? content : null}
        </details>
    );
};
