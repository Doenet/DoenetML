import { ResolvedStyleDefinition, textRendererStyle } from "@doenet/utils";
import { darkModeSelector } from "../state/redux-slices/global";
import { useSelector } from "react-redux";

export function useTextRendererStyle(
    style: ResolvedStyleDefinition | undefined,
) {
    const darkMode = useSelector(darkModeSelector);

    // Without a `selectedStyle` (the Rust core sends none for most
    // values), the text keeps the color it inherits.
    if (!style) return {};
    return textRendererStyle(darkMode ? "dark" : "light", style);
}
