import React from "react";
import { SubmitAllButton } from "./_check-work";
import { BasicComponentWithPassthroughChildren } from "../types";
import { Element } from "../element";
import type { DivisionPropsInText, XrefLabel } from "@doenet/doenetml-worker";
import { Header } from "./_header";

import classNames from "classnames";
import type { Action } from "@doenet/doenetml-worker";
import { useAppDispatch, useAppSelector } from "../../state/hooks";
import { darkModeSelector } from "../../state/redux-slices/global";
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
        /** The heading's color when it is boxed or collapsible, by its
         * progress (#3350), in the light theme and the dark one. */
        titleColor?: string;
        titleColorDarkMode?: string;
        /** The element `DoenetViewer` draws it in. */
        containerTag?: "section" | "article" | "aside" | "div";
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
    const darkMode = useAppSelector(darkModeSelector);
    const { titleColor, titleColorDarkMode } = node.data.props;
    const headingColor =
        darkMode && titleColorDarkMode != null
            ? titleColorDarkMode
            : titleColor;

    const title =
        titleElmId != null ? (
            <Element id={titleElmId} ancestors={ancestors} />
        ) : (
            ""
        );

    // The container element will be `<details>` or `<aside>` as needed.
    const ContainerElement: React.FC<
        React.HTMLAttributes<HTMLElement> & {
            open?: boolean;
            ref?: typeof visibilityRef;
        }
    > = React.useCallback(
        (props) => {
            if (collapsible) {
                return <details {...props} />;
            }
            if (elmType === "aside") {
                return <aside {...props} />;
            }
            return <section {...props} />;
        },
        [collapsible, elmType],
    );

    // Neither boxed nor collapsible: as `DoenetViewer` draws it, its
    // container (the view's `containerTag`) holding its heading, then its
    // content. The heading is its title, or else its name and number
    // ("Section 1").
    if (!boxed) {
        const Container = node.data.props.containerTag ?? "section";
        const headingText =
            titleElmId != null
                ? title
                : `${xrefLabel?.label ?? ""} ${codeNumber ?? ""}`.trim();
        const level = Math.min(
            Math.max(node.data.props.divisionDepth ?? 1, 0),
            5,
        );
        const Heading = `h${level + 1}` as "h1";
        return (
            <Container
                id={htmlId}
                ref={visibilityRef as any}
                style={{ margin: "12px 0" }}
            >
                {headingText !== "" ? (
                    <Heading id={htmlId ? `${htmlId}_title` : undefined}>
                        {headingText}
                    </Heading>
                ) : null}
                {children}
                <SubmitAllButton node={node as any} htmlId={htmlId} />
            </Container>
        );
    }

    return (
        <ContainerElement
            // Make this tag appear like an `<aside>` to screen readers.
            role="complementary"
            className={classNames("division", elmType, {
                collapsible: node.data.props.collapsible,
                boxed,
            })}
            ref={visibilityRef}
            id={htmlId}
            open={open || !collapsible}
        >
            <summary
                onClick={(e) => {
                    // Whether it is open is the core's (ADR 0084): a click
                    // asks the core, which redraws it open or closed.
                    e.preventDefault();
                    if (!collapsible) return;
                    const action: Action = {
                        component: elmType,
                        actionName: open ? "closeSection" : "revealSection",
                        componentIdx: node.data.id,
                        args: {},
                    };
                    dispatch(coreActions.dispatchAction(action));
                }}
                className="summary"
                style={
                    boxed && headingColor
                        ? { backgroundColor: headingColor }
                        : undefined
                }
            >
                <Header depth={node.data.props.divisionDepth}>
                    <span className="title-prefix">{displayName}</span>{" "}
                    <span className="title">{title}</span>
                </Header>
            </summary>
            <div className="content">
                {children}
                <SubmitAllButton node={node as any} htmlId={htmlId} />
            </div>
        </ContainerElement>
    );
};
