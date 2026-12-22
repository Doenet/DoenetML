import React from "react";
import type { Action } from "@doenet/doenetml-worker";
import { FontAwesomeIcon } from "@fortawesome/react-fontawesome";
import type { IconProp } from "@fortawesome/fontawesome-svg-core";
import { faLightbulb as lightOff } from "@fortawesome/free-solid-svg-icons";
import { faLightbulb as lightOn } from "@fortawesome/free-regular-svg-icons";
import { BasicComponentWithPassthroughChildren } from "../types";
import { useAppDispatch } from "../../state/hooks";
import { coreActions } from "../../state/redux-slices/core";
import { suffixedId } from "../utils";
import { useContentT } from "../../i18n";
import { ClickToToggle, DisclosureButton } from "./_disclosure";
import "../../../../doenetml/src/Viewer/renderers/hint.css";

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
 * Hint renders a disclosure that shows its children when opened, drawn as
 * `DoenetViewer`'s `hint.tsx` draws it (#2927): an `<aside>` holding a
 * native button (`DisclosureButton`) with a lightbulb, its title (else
 * "Hint") and "(click to open)", then its content in `<id>_content` while
 * it is open. Whether it is open is the core's (ADR 0084).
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
    const contentId = suffixedId(htmlId, "_content");

    const dispatch = useAppDispatch();
    const toggle = () => {
        const action: Action = {
            component: "hint",
            componentIdx: id,
            actionName: "toggle",
            args: { open: !open },
        };
        dispatch(coreActions.dispatchAction(action));
    };

    return (
        <aside id={htmlId}>
            <DisclosureButton
                className="hint-title"
                style={{
                    margin: open ? "12px 4px 0px 4px" : "12px 4px 12px 4px",
                    borderBottomLeftRadius: open ? "0px" : "5px",
                    borderBottomRightRadius: open ? "0px" : "5px",
                }}
                data-test="hint-heading"
                open={open}
                contentId={contentId}
                onClick={toggle}
            >
                {" "}
                <FontAwesomeIcon
                    icon={(open ? lightOn : lightOff) as IconProp}
                />{" "}
                {heading} <ClickToToggle open={open} />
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
                {open ? content : null}
            </span>
        </aside>
    );
};
