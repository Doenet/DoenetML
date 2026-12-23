import { ResolvedStyleDefinition, textRendererStyle } from "@doenet/utils";
import { darkModeSelector } from "../state/redux-slices/global";
import { useSelector } from "react-redux";
import { useContext } from "react";
import { ChoiceOptionContext } from "./choice-option-context";

export function useTextRendererStyle(
    style: ResolvedStyleDefinition | undefined,
) {
    const darkMode = useSelector(darkModeSelector);
    const inOption = useContext(ChoiceOptionContext);

    // Without a `selectedStyle` (the Rust core sends none for most
    // values), the text keeps the color it inherits.
    if (!style) return {};
    // In a selected option of an inline choice input, the option's color.
    if (inOption) return {};
    return textRendererStyle(darkMode ? "dark" : "light", style);
}
