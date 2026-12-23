import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { _ServerSafeMath } from "./_server-safe-math";
import { ResolvedStyleDefinition } from "@doenet/utils";
import { useTextRendererStyle } from "../../utils/use-renderer-style";
import { useContentT } from "../../i18n";
import { MathSlot, MathSlotProvider, useMathSlots } from "./_math-slots";
import "../../../../doenetml/src/Viewer/renderers/math.css";
import { useElementId } from "../utils";
import { Blank, BLANK_TEXT } from "./_blank";

/**
 * `<m>` and the math-valued types: the LaTeX the core sends in `latex`,
 * typeset. A type the cells bridge has no contract for is sent with its
 * children and no props, so without `latex` the children are typeset. An
 * `<m>` with inputs written in it sends a `latexTemplate` and its
 * `embeddedInputs`, and is drawn with each input over a slot of the
 * expression, as `DoenetViewer` draws it; so is a display (`<me>`,
 * `<md>`), whose rows place the inputs written in them (`MathRow`).
 */
type MData = {
    props: {
        latex?: string;
        selectedStyle: ResolvedStyleDefinition;
        renderMode?: "inline" | "display" | "numbered" | "align";
        equationTag?: string;
        latexTemplate?: string;
        embeddedInputs?: number[];
    };
};

export const M: BasicComponentWithPassthroughChildren<MData> = ({
    node,
    children,
    htmlId,
}) => {
    const style = useTextRendererStyle(node.data.props.selectedStyle);
    const id = useElementId(htmlId);
    // A math whose value is missing (the core's `＿`) is drawn as
    // `DoenetViewer`'s blank, as `Number` draws a missing number.
    if (node.data.props.latex === BLANK_TEXT) {
        return <Blank id={htmlId} />;
    }
    const { latexTemplate, embeddedInputs } = node.data.props;
    // Construct a suitable `renderMode` prop for `_ServerSafeMath`
    const renderMode =
        node.data.props.renderMode === "numbered"
            ? { numbered: node.data.props.equationTag ?? "" }
            : node.data.props.renderMode;
    if (latexTemplate != null && embeddedInputs?.length) {
        return (
            <MathWithEmbeddedInputs
                htmlId={id}
                style={style}
                template={latexTemplate}
                embeddedInputs={embeddedInputs}
                renderMode={renderMode}
            >
                {children}
            </MathWithEmbeddedInputs>
        );
    }

    return (
        <span id={htmlId} style={style}>
            <_ServerSafeMath
                latex={node.data.props.latex}
                renderMode={renderMode}
            >
                {children}
            </_ServerSafeMath>
        </span>
    );
};

/**
 * An expression with live inputs in it, as `DoenetViewer`'s
 * `MathWithEmbeddedInputs` draws it: the root with the expression typeset
 * around each input's measured box, and a layer with each input over its box.
 */
function MathWithEmbeddedInputs({
    htmlId,
    style,
    template,
    embeddedInputs,
    renderMode,
    children,
}: {
    htmlId: string;
    style: React.CSSProperties | undefined;
    template: string;
    embeddedInputs: number[];
    renderMode?: React.ComponentProps<typeof _ServerSafeMath>["renderMode"];
    children: React.ReactNode;
}) {
    const t = useContentT();
    const describeSlot = React.useCallback(
        (ordinal: number, total: number) =>
            total > 1
                ? t(
                      "math-embedded-input-blank-ordinal",
                      { ordinal, total },
                      `blank ${ordinal} of ${total}`,
                  )
                : t("math-embedded-input-blank", undefined, "blank"),
        [t],
    );
    const {
        rootRef,
        layerRef,
        latexForTypeset,
        readPositions,
        contextValue,
        editing,
    } = useMathSlots({
        rootId: htmlId,
        template,
        embeddedInputs,
        describeSlot,
    });

    // Its children are its inputs, each an `<Element>` with its id, put
    // over their slots; or, for a display, the rows that hold them, which
    // place their own (`MathRow`, `slotsAreOwnChildren` false in
    // `DoenetViewer`).
    const slots = React.Children.toArray(children).map((child) => {
        const id = React.isValidElement<{ id?: number }>(child)
            ? child.props.id
            : undefined;
        return id != null && embeddedInputs.includes(id) ? (
            <MathSlot key={id} id={id}>
                {child}
            </MathSlot>
        ) : (
            child
        );
    });

    return (
        <MathSlotProvider value={contextValue}>
            <span
                ref={rootRef}
                id={htmlId}
                style={style}
                className="doenet-math-root"
            >
                {latexForTypeset !== null && (
                    <_ServerSafeMath
                        latex={latexForTypeset}
                        renderMode={renderMode}
                        onTypeset={readPositions}
                        immediate={editing}
                    />
                )}
                <span ref={layerRef} className="doenet-math-slot-layer">
                    {slots}
                </span>
            </span>
        </MathSlotProvider>
    );
}

/**
 * A row of a display that holds inputs: nothing of its own, the display
 * typesets it, but each of its inputs over its slot in the display's, as
 * `DoenetViewer`'s row (`typesetByParent`).
 */
export const MathRow: BasicComponentWithPassthroughChildren<{
    props: { typesetByParent?: boolean };
}> = ({ children }) => (
    <>
        {React.Children.toArray(children).map((child) => {
            const id = React.isValidElement<{ id?: number }>(child)
                ? child.props.id
                : undefined;
            return id != null ? (
                <MathSlot key={id} id={id}>
                    {child}
                </MathSlot>
            ) : (
                child
            );
        })}
    </>
);
