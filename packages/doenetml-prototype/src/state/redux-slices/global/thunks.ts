import { globalActions } from ".";
import { createLoggingAsyncThunk } from "../../hooks";
import { _globalReducerActions } from "./slice";

export const globalThunks = {
    /**
     * Follow the host's `darkMode` setting, as `DoenetViewer` does: "dark"
     * and "light" pin the theme, and anything else ("system", or the
     * prototype's old "auto") follows the OS's preference as it changes.
     */
    watchForDarkModePreferenceChange: createLoggingAsyncThunk(
        "global/watchForDarkModePreferenceChange",
        async (setting: string | undefined, { dispatch, extra }) => {
            extra.stopWatchingSystemTheme?.();
            extra.stopWatchingSystemTheme = undefined;
            if (setting === "dark" || setting === "light") {
                dispatch(globalThunks.setDarkMode(setting === "dark"));
                return;
            }
            if (typeof window !== "undefined" && window.matchMedia) {
                const mediaQuery = window.matchMedia(
                    "(prefers-color-scheme: dark)",
                );
                const listener = () => {
                    dispatch(globalThunks.setDarkMode(mediaQuery.matches));
                };
                mediaQuery.addEventListener("change", listener);
                extra.stopWatchingSystemTheme = () =>
                    mediaQuery.removeEventListener("change", listener);
                dispatch(globalThunks.setDarkMode(mediaQuery.matches));
            }
        },
    ),
    setDarkMode: createLoggingAsyncThunk(
        "global/setDarkMode",
        async (darkMode: boolean, { dispatch }) => {
            document.querySelector("html")?.classList.toggle("dark", darkMode);
            dispatch(_globalReducerActions._setDarkMode(darkMode));
        },
    ),
};
