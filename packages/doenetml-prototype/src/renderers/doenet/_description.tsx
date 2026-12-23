import React from "react";
import { MdInfoOutline } from "react-icons/md";
import * as Ariakit from "@ariakit/react";
import { useAppSelector } from "../../state/hooks";
import { darkModeSelector } from "../../state/redux-slices/global";
import { useT } from "../../i18n";
import { Element } from "../element";
import "./_description.css";

/**
 * A description of an element (its `<description>`), behind an info
 * button that opens it in a popover, as the current viewer's
 * `DescriptionPopover` (`utils/Description.tsx`), with its markup and
 * classes, in the UI language.
 */
export function DescriptionPopover({
    children,
}: {
    children: React.ReactNode;
}) {
    const popover = Ariakit.usePopoverStore();
    const popoverRef = React.useRef<HTMLDivElement>(null);
    const darkMode = useAppSelector(darkModeSelector);
    const t = useT();

    return (
        <>
            <Ariakit.PopoverDisclosure
                store={popover}
                className="description-popover-button"
                title={t(
                    "description-more-information",
                    undefined,
                    "more information",
                )}
                data-test="Description Button"
            >
                <MdInfoOutline />
            </Ariakit.PopoverDisclosure>

            <Ariakit.Popover
                store={popover}
                ref={popoverRef}
                initialFocus={popoverRef}
                gutter={2}
                data-theme={darkMode ? "dark" : "light"}
                className="description-popover"
                data-test="Description"
            >
                <Ariakit.PopoverArrow />
                {children}
            </Ariakit.Popover>
        </>
    );
}

/**
 * A description of an element as a disclosure under it, as the current
 * viewer's `DescriptionAsDetails`.
 */
export function DescriptionAsDetails({
    children,
}: {
    children: React.ReactNode;
}) {
    const t = useT();
    return (
        <details className="description" data-test="Description">
            <summary
                title={t(
                    "description-more-information",
                    undefined,
                    "more information",
                )}
                data-test="Description Summary"
            >
                <MdInfoOutline />
            </summary>
            <div className="details-content">{children}</div>
        </details>
    );
}

/**
 * The `<description>` the core names in `descriptionElementId`, as
 * DoenetViewer draws an input's, an answer's or a graph's: behind an info
 * button, in a popover (a block graph's in a disclosure under it), its content in `<id>-description-content`, which
 * the control names in its `aria-details`. With none, nothing.
 */
/**
 * The `<description>` of the answer drawn around (its element's id): the
 * answer draws it, so an input in it that the core gives the same one (the
 * input the answer makes, and one the author wrote in it) does not draw
 * it again, as in `DoenetViewer`, where an answer draws its description
 * and an input only its own.
 */
export const AnswerDescriptionContext = React.createContext<number | undefined>(
    undefined,
);

export function useDescription(
    props: { descriptionElementId?: number },
    htmlId: string | undefined,
    ancestors?: string,
    /** As a disclosure under it, as DoenetViewer draws a block graph's. */
    asDetails = false,
): { descriptionId: string | undefined; description: React.ReactNode } {
    const answers = React.useContext(AnswerDescriptionContext);
    const elementId = props.descriptionElementId;
    if (elementId == null || htmlId == null || elementId === answers) {
        return { descriptionId: undefined, description: null };
    }
    const descriptionId = `${htmlId}-description-content`;
    return {
        descriptionId,
        description: asDetails ? (
            <DescriptionAsDetails>
                <div id={descriptionId}>
                    <Element id={elementId} ancestors={ancestors} />
                </div>
            </DescriptionAsDetails>
        ) : (
            <DescriptionPopover>
                <div id={descriptionId}>
                    <Element id={elementId} ancestors={ancestors} />
                </div>
            </DescriptionPopover>
        ),
    };
}

/**
 * An image's or a video's `<description>`, as the current viewer draws it:
 * in a `<div>` its owner's `aria-details` names, behind a button when the
 * owner is inline, else in a disclosure; nothing when there is no content.
 */
export function childDescription(
    content: React.ReactNode,
    ownerId: string,
    inline: boolean,
) {
    if (!content) {
        return { descriptionId: undefined, description: null };
    }
    const descriptionId = `${ownerId}-description-content`;
    const box = <div id={descriptionId}>{content}</div>;
    const Wrapper = inline ? DescriptionPopover : DescriptionAsDetails;
    return { descriptionId, description: <Wrapper>{box}</Wrapper> };
}
