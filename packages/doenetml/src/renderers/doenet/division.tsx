import React from "react";
import { SubmitAllButton } from "./_check-work";
import { BasicComponentWithPassthroughChildren } from "../types";
import { Element } from "../element";
import type { XrefLabel } from "@doenet/doenetml-worker";
import { cesc } from "@doenet/utils";
import { useAppSelector } from "../../state/hooks";
import { darkModeSelector } from "../../state/redux-slices/global";

import { FontAwesomeIcon } from "@fortawesome/react-fontawesome";
import type { IconProp } from "@fortawesome/fontawesome-svg-core";
import {
    faCaretDown as twirlIsOpen,
    faCaretRight as twirlIsClosed,
} from "@fortawesome/free-solid-svg-icons";
import { suffixedId, useElementId } from "../utils";
import { ClickToToggle, DisclosureButton } from "./_disclosure";

import "@doenet/doenetml-editor/styles/renderers/section.css";
import { useCoreAction } from "./_core-action";
import { DrawnDisabledContext } from "../../viewer/waiting-for-saved-work";
import { useTextRendererStyle } from "../../utils/use-renderer-style";
import type { ResolvedStyleDefinition } from "@doenet/utils";

/** What a division may be drawn as (its view's `containerTag`). */
const CONTAINER_TAGS = ["section", "article", "aside", "div"] as const;

type DivisionData = {
    props: {
        /** Its own style (`styleNumber`), which colors its words, as
         * `DoenetViewer`'s `section.tsx`. */
        selectedStyle?: ResolvedStyleDefinition;
        /**
         * The id of the title element.
         */
        title: number | null;
        titlePrefix: string;
        codeNumber: string;
        /** Its heading level, as the current core's `level`: drawn as
         * `h{divisionDepth + 1}`. */
        divisionDepth: number;
        /** Drawn as a list item (a `<problems>`' problem, a `<part>`):
         * its number hangs in the gutter. */
        isListItem?: boolean;
        /** An untitled, unboxed list item led by something: its number
         * and its content are a grid's two columns. */
        useListItemGridLayout?: boolean;
        /** A component leads it, so that component's top margin is
         * dropped. */
        firstVisibleChildAdjustedForListItem?: boolean;
        /** Where its number lines up with its lead. */
        firstChildListItemAlignment?: string;
        /**
         * Is there a toggle button to collapse this?
         */
        collapsible: boolean;
        /**
         * Is this to be rendered in a frame? (collapsible implies this.)
         */
        boxed: boolean;
        xrefLabel: XrefLabel;
        /**
         * The open state.
         */
        open: boolean;
        /** The heading's color when it is boxed or collapsible, by its
         * progress (#3350), in the light theme and the dark one. */
        titleColor?: string;
        titleColorDarkMode?: string;
        /** The element `DoenetViewer` draws it in. */
        containerTag?: "section" | "article" | "aside" | "div";
    };
};

/** The width a list item's hanging number takes, and the space after it,
 * as `DoenetViewer`'s `section.tsx`. */
const LIST_ITEM_INDENT = "2em";
const LIST_ITEM_SPACING = "0.3em";
const BOX_PADDING = "6px";

/** A hanging number: in the gutter on the side the text starts from. */
const HANGING = `
    display: inline-block;
    width: calc(${LIST_ITEM_INDENT} - ${LIST_ITEM_SPACING});
    margin-inline-start: calc(-1 * ${LIST_ITEM_INDENT});
    margin-inline-end: ${LIST_ITEM_SPACING};
    text-align: end;`;

/**
 * The rules that draw a list item's number, as `DoenetViewer`'s
 * `section.tsx`: a `::before` in a `<style>` of the document's head, so
 * no style element sits among the item's content.
 */
function useListItemNumberStyles({
    id,
    isListItem,
    boxed,
    titled,
    grid,
    baseline,
    componentLead,
    codeNumber,
}: {
    id: string | undefined;
    isListItem: boolean;
    boxed: boolean;
    titled: boolean;
    grid: boolean;
    baseline: boolean;
    componentLead: boolean;
    codeNumber: string;
}) {
    React.useLayoutEffect(() => {
        if (!isListItem || id == null) {
            return;
        }
        const content = JSON.stringify(`${codeNumber}.`);
        const escapedId = cesc(id);
        const rules: string[] = [];
        if (boxed) {
            rules.push(`#${escapedId} .${cesc(`section-heading-${id}`)}::before {
                content: ${content};
                ${
                    titled
                        ? `${HANGING}\n                flex-shrink: 0;`
                        : `position: absolute;
                inset-inline-start: 0;
                width: calc(${LIST_ITEM_INDENT} - ${LIST_ITEM_SPACING});
                text-align: end;`
                }
            }`);
        } else if (titled) {
            rules.push(`#${cesc(`${id}-heading-wrapper`)}::before {
                content: ${content};${HANGING}
                flex-shrink: 0;
            }`);
        } else if (grid) {
            const wrapper = cesc(`${id}-content-wrapper`);
            rules.push(`#${escapedId} {
                display: grid;
                grid-template-columns: ${LIST_ITEM_INDENT} minmax(0, 1fr);
                align-items: ${baseline ? "baseline" : "flex-start"};
            }
            #${escapedId}::before {
                content: ${content};
                grid-column: 1;
                text-align: end;
                padding-inline-end: ${LIST_ITEM_SPACING};
            }
            #${wrapper} {
                grid-column: 2;
                min-width: 0;
            }`);
            if (componentLead) {
                rules.push(`#${wrapper} > :first-child {
                margin-block-start: 0;
            }`);
            }
        } else {
            rules.push(`#${escapedId}::before {
                content: ${content};${HANGING}
                vertical-align: baseline;
            }`);
        }
        const style = document.createElement("style");
        style.id = `section-list-item-styles-${id}`;
        style.textContent = rules.join("\n");
        document.head.appendChild(style);
        return () => style.remove();
    }, [
        id,
        isListItem,
        boxed,
        titled,
        grid,
        baseline,
        componentLead,
        codeNumber,
    ]);
}

/** Its children without the blank text that leads them. */
function withoutLeadingBlanks(children: React.ReactNode): React.ReactNode[] {
    const list = React.Children.toArray(children);
    let start = 0;
    while (
        start < list.length &&
        typeof list[start] === "string" &&
        (list[start] as string).trim() === ""
    ) {
        start++;
    }
    return list.slice(start);
}

/**
 * Render a division element (a section, a problem, an aside, a proof…),
 * as `DoenetViewer`'s `section.tsx` draws it, in its container (the
 * view's `containerTag`):
 *
 * - plain: its heading (`<id>_title`), then its content;
 * - boxed or collapsible: a bordered box of a heading box
 *   (`section-heading-<id>`) and its content (`<id>_content` when
 *   collapsible, drawn only while open);
 * - a list item: its number hanging in the gutter, beside its heading or
 *   its first line.
 */
export const Division: BasicComponentWithPassthroughChildren<DivisionData> = ({
    children,
    node,
    visibilityRef,
    ancestors,
    htmlId,
}) => {
    const elmType = node.name;
    const send = useCoreAction(elmType, node.data.id);
    const darkMode = useAppSelector(darkModeSelector);
    const textStyle = useTextRendererStyle(node.data.props.selectedStyle);
    const {
        collapsible,
        open,
        codeNumber,
        xrefLabel,
        titleColor,
        titleColorDarkMode,
    } = node.data.props;
    const titleElmId = node.data.props.title;
    const titled = titleElmId != null;
    const boxed = Boolean(node.data.props.boxed || collapsible);
    const isListItem = Boolean(node.data.props.isListItem);
    const grid =
        isListItem && !boxed && !titled
            ? Boolean(node.data.props.useListItemGridLayout)
            : false;
    const headingColor =
        darkMode && titleColorDarkMode != null
            ? titleColorDarkMode
            : titleColor;
    const id = useElementId(htmlId);

    useListItemNumberStyles({
        id: htmlId,
        isListItem,
        boxed,
        titled,
        grid,
        baseline: node.data.props.firstChildListItemAlignment !== "flex-start",
        componentLead: Boolean(
            node.data.props.firstVisibleChildAdjustedForListItem,
        ),
        codeNumber: codeNumber ?? "",
    });

    // Only the elements a division is drawn as: another value would be no
    // element at all.
    const Container = CONTAINER_TAGS.includes(
        node.data.props.containerTag as never,
    )
        ? node.data.props.containerTag!
        : "section";
    // One below the division it is in, an aside's too (aside.depth,
    // #4149), where the JS core fixes an aside's at 3 (#4152).
    const level = Math.min(Math.max(node.data.props.divisionDepth ?? 1, 0), 5);
    const Heading = `h${level + 1}` as "h1";

    const held = React.useContext(DrawnDisabledContext);
    // Its title, else nothing for a list item (its number says it), else
    // its name and number ("Section 1").
    const headingText: React.ReactNode = titled ? (
        <>
            {node.data.props.titlePrefix}
            <Element id={titleElmId} ancestors={ancestors} />
        </>
    ) : isListItem ? (
        ""
    ) : (
        `${xrefLabel?.label ?? ""} ${codeNumber ?? ""}`.trim()
    );
    const hasHeading = headingText !== "";
    const titleId = suffixedId(htmlId, "_title");
    const contentId = suffixedId(htmlId, "_content");
    const checkWork = <SubmitAllButton node={node as any} htmlId={htmlId} />;

    if (!boxed) {
        const heading = hasHeading ? (
            <Heading id={titleId}>{headingText}</Heading>
        ) : null;
        const style: React.CSSProperties =
            isListItem && !grid
                ? {
                      margin: "12px 0",
                      position: "relative",
                      marginInlineStart: LIST_ITEM_INDENT,
                  }
                : { margin: "12px 0" };
        return (
            <Container
                id={htmlId}
                ref={visibilityRef as any}
                style={{ ...style, ...textStyle }}
            >
                {isListItem && heading ? (
                    <div
                        id={`${id}-heading-wrapper`}
                        style={{
                            display: "flex",
                            alignItems: "baseline",
                            position: "relative",
                        }}
                    >
                        {heading}
                    </div>
                ) : (
                    heading
                )}
                {grid ? (
                    <div id={`${id}-content-wrapper`}>
                        {withoutLeadingBlanks(children)}
                        {checkWork}
                    </div>
                ) : (
                    <>
                        {children}
                        {checkWork}
                    </>
                )}
            </Container>
        );
    }

    // Boxed or collapsible. A collapsible one's heading holds a native
    // button (`DisclosureButton`) with a caret, its heading and "(click to
    // open)"; the button has no handler of its own: Enter and Space make it
    // fire a `click`, which reaches the heading box's, so a click anywhere
    // in the box and a key on the button ask the core alike. Whether it is
    // open is the core's (ADR 0084).
    const toggle = () => {
        send(open ? "closeSection" : "revealSection");
    };
    const shown = !collapsible || open;
    const headingInner = collapsible ? (
        <DisclosureButton
            className="section-disclosure-button"
            open={open}
            contentId={contentId}
        >
            <FontAwesomeIcon
                icon={(open ? twirlIsOpen : twirlIsClosed) as IconProp}
            />{" "}
            {headingText} <ClickToToggle open={open} inName={!hasHeading} />
        </DisclosureButton>
    ) : (
        headingText
    );
    const heading =
        collapsible || hasHeading ? (
            <Heading
                id={titleId}
                style={{ marginBlockStart: 0, marginBlockEnd: 0 }}
            >
                {headingInner}
            </Heading>
        ) : null;
    const headingBoxStyle: React.CSSProperties = {
        padding: BOX_PADDING,
        backgroundColor: headingColor ?? "var(--sectionHeadingSurface)",
        borderTopLeftRadius: "var(--mainBorderRadius)",
        borderTopRightRadius: "var(--mainBorderRadius)",
        ...(collapsible
            ? {
                  cursor: held ? "not-allowed" : "pointer",
                  borderBottom: open ? "var(--mainBorder)" : "none",
              }
            : { borderBottom: "var(--mainBorder)" }),
        ...(isListItem &&
            (heading
                ? {
                      display: "flex",
                      alignItems: "baseline",
                      paddingInlineStart: LIST_ITEM_INDENT,
                  }
                : {
                      position: "relative",
                      paddingInlineStart: LIST_ITEM_INDENT,
                  })),
    };
    return (
        <Container
            id={htmlId}
            ref={visibilityRef as any}
            style={{ margin: "12px 0", ...textStyle }}
        >
            <div
                style={{
                    border: "var(--mainBorder)",
                    borderRadius: "var(--mainBorderRadius)",
                    marginTop: "24px",
                }}
            >
                <div
                    className={`section-heading-${id}`}
                    style={headingBoxStyle}
                    onClick={collapsible ? toggle : undefined}
                >
                    {heading ??
                        (isListItem ? (
                            <span
                                style={{
                                    minHeight: "1.5em",
                                    display: "inline-block",
                                }}
                            >
                                {"\u00a0"}
                            </span>
                        ) : null)}
                </div>
                {shown ? (
                    <div
                        id={collapsible ? contentId : undefined}
                        style={{
                            display: "block",
                            padding: BOX_PADDING,
                            ...(isListItem && {
                                paddingInlineStart: LIST_ITEM_INDENT,
                            }),
                        }}
                    >
                        {children}
                        {checkWork}
                    </div>
                ) : null}
            </div>
        </Container>
    );
};
