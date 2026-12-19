import React from "react";
import { SubmitAllButton } from "./_check-work";
import { BasicComponentWithPassthroughChildren } from "../types";
import { Element } from "../element";
import type { DivisionPropsInText, XrefLabel } from "@doenet/doenetml-worker";
import { Header } from "./_header";
import { DisclosureButton } from "./_disclosure";

import classNames from "classnames";
import type { Action } from "@doenet/doenetml-worker";
import { useAppDispatch } from "../../state/hooks";
import { coreActions } from "../../state/redux-slices/core";

import "./division.css";

type DivisionData = {
    props: {
        /**
         * The id of the title element.
         */
        title: number;
        titlePrefix: string;
        codeNumber: string;
        divisionDepth: number;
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
    };
};

/**
 * Render a division element. E.g., <section>, <aside>, etc.
 * 
 * Sample code
 * -----------
 * ```
   <section boxed>
    <aside includeAutoNumber>
        <title>Title with <m>math</m></title>
        <p>
        This aside is nested inside a section. The default number does not include
        the parent number.
        </p>
    </aside>
    </section>

    <section>
    <aside includeParentNumber="true" startOpen="true">
        <p>
        This aside is nested inside a section. Rendering of the parent section
        number has been included.
        </p>
    </aside>
    <aside collapsible="false" boxed>
        <title>foo</title>
        <p>
        This aside is nested inside a section. Rendering of the parent section
        number has been included.
        </p>
    </aside>
   </section>
   ```
 */
export const Division: BasicComponentWithPassthroughChildren<DivisionData> = ({
    children,
    node,
    visibilityRef,
    ancestors,
    htmlId,
}) => {
    const elmType = node.name;
    const dispatch = useAppDispatch();
    const { collapsible, open } = node.data.props;
    const titleElmId = node.data.props.title;
    const codeNumber = node.data.props.codeNumber;
    const xrefLabel = node.data.props.xrefLabel;
    // The Rust core sends no `xrefLabel` for every division.
    const displayName = `${xrefLabel?.label ?? ""}${
        codeNumber ? ` ${codeNumber}.` : ""
    }`;
    const boxed = node.data.props.boxed || node.data.props.collapsible;

    const title =
        titleElmId != null ? (
            <Element id={titleElmId} ancestors={ancestors} />
        ) : (
            ""
        );

    // An aside is an `<aside>`, any other division a `<section>`; a
    // collapsible one opens and closes by its heading's button, as in
    // `DoenetViewer`, and holds its content only while open.
    const Tag = elmType === "aside" ? "aside" : "section";
    const shown = open || !collapsible;
    const contentId = htmlId ? `${htmlId}_content` : undefined;
    const toggle = () => {
        // Whether it is open is the core's (ADR 0084): a press asks the
        // core, which redraws it open or closed.
        if (!collapsible) return;
        const action: Action = {
            component: elmType,
            actionName: open ? "closeSection" : "revealSection",
            componentIdx: node.data.id,
            args: {},
        };
        dispatch(coreActions.dispatchAction(action));
    };
    const heading = (
        <>
            <span className="title-prefix">{displayName}</span>{" "}
            <span className="title">{title}</span>
        </>
    );

    return (
        <Tag
            // Make this tag appear like an `<aside>` to screen readers.
            role={Tag === "aside" ? undefined : "complementary"}
            className={classNames("division", elmType, {
                collapsible: node.data.props.collapsible,
                boxed,
                open: shown,
            })}
            ref={visibilityRef}
            id={htmlId}
        >
            <div
                className={classNames(
                    "summary",
                    "section-heading",
                    htmlId && `section-heading-${htmlId}`,
                )}
                // A click on the box around the button toggles it too.
                onClick={collapsible ? toggle : undefined}
            >
                <Header
                    depth={node.data.props.divisionDepth}
                    id={htmlId ? `${htmlId}_title` : undefined}
                >
                    {collapsible ? (
                        <DisclosureButton
                            open={open}
                            contentId={contentId}
                            onToggle={toggle}
                        >
                            {heading}
                        </DisclosureButton>
                    ) : (
                        heading
                    )}
                </Header>
            </div>
            {shown ? (
                <div className="content" id={contentId}>
                    {children}
                    <SubmitAllButton node={node as any} htmlId={htmlId} />
                </div>
            ) : null}
        </Tag>
    );
};
