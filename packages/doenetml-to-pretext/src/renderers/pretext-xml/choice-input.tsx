import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { TEXT_FILLIN_CHARACTERS } from "./fillin-width";
import { useInputLabel } from "./use-input-label";
import { InParagraphContext } from "./paragraph-context";

type ChoiceInputData = {
    props: {
        /** Whether the choice at each display position is hidden. A hidden
         * choice isn't among the children. */
        choicesHidden: boolean[];
        /** For each display position, the place (from 1) of its choice, hidden
         * ones counted. */
        choiceOrder: number[];
        /** The display positions, from 1, of the choices selected. */
        selectedIndices: number[];
        selectMultiple: boolean;
        label: string;
        labelElementId?: number;
        inline: boolean;
    };
};

export const ChoiceInput: BasicComponentWithPassthroughChildren<
    ChoiceInputData
> = ({ node, children }) => {
    // The children are the <choice> elements. We render using checkboxes if selectMultiple is true, otherwise radios.
    const {
        selectMultiple,
        choiceOrder,
        choicesHidden,
        selectedIndices,
        label,
        labelElementId,
        inline,
    } = node.data.props;
    const displayLabel = useInputLabel(label, labelElementId);
    const inParagraph = React.useContext(InParagraphContext);
    const childrenArray: React.ReactNode[] = Array.isArray(children)
        ? children
        : [children];
    const choices = shownChoices(
        childrenArray,
        choiceOrder,
        choicesHidden,
        selectedIndices,
    );

    // If the choiceInput is inline, then the selected choice is shown without any icon.
    // If there is no selected choice, a fillin is shown instead.
    if (inline) {
        const selectedChoices = choices
            .filter(({ isSelected }) => isSelected)
            .map(({ child }) => child);
        return (
            <React.Fragment>
                {displayLabel}
                {selectedChoices.length > 0 ? (
                    selectedChoices.length === 1 ? (
                        <em>{selectedChoices[0]}</em>
                    ) : (
                        selectedChoices.map((choice, i) => (
                            <React.Fragment key={i}>
                                {choice}
                                {i < selectedChoices.length - 1 ? ", " : ""}
                            </React.Fragment>
                        ))
                    )
                ) : (
                    <fillin characters={TEXT_FILLIN_CHARACTERS} />
                )}
            </React.Fragment>
        );
    }

    const selectedIcon = selectMultiple ? "☑" : "⦿";
    const unselectedIcon = selectMultiple ? "☐" : "◯";
    const list = (
        <ol>
            {choices.map(({ child, isSelected }, i) => (
                <li key={i}>
                    {(isSelected ? selectedIcon : unselectedIcon) + " "}
                    {child}
                </li>
            ))}
        </ol>
    );
    if (displayLabel == null) {
        return list;
    }
    // The label heads the list: in a paragraph of its own, or, where the list is already
    // inside a paragraph, written into that one.
    return (
        <React.Fragment>
            {inParagraph ? displayLabel : <p>{displayLabel}</p>}
            {list}
        </React.Fragment>
    );
};

/**
 * The choices that are shown, in the order they are displayed. `children` holds
 * only the choices that aren't hidden, while the other three count the hidden
 * ones too, so a child is found by its place less the hidden ones before it.
 */
function shownChoices(
    children: React.ReactNode[],
    choiceOrder: number[] | undefined,
    choicesHidden: boolean[] | undefined,
    selectedIndices: number[] | undefined,
): { child: React.ReactNode; isSelected: boolean }[] {
    const hidden = choicesHidden ?? [];
    const order = choiceOrder ?? children.map((_, i) => i + 1);
    return order.flatMap((place, i) => {
        if (hidden[i]) {
            return [];
        }
        const hiddenBefore = order.filter(
            (other, j) => other < place && hidden[j],
        ).length;
        const child = children[place - 1 - hiddenBefore];
        return child == null
            ? []
            : [
                  {
                      child,
                      isSelected: selectedIndices?.includes(i + 1) ?? false,
                  },
              ];
    });
}
