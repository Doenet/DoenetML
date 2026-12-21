import { createLoggingAsyncThunk } from "../../hooks";
import { _globalReducerActions } from "./slice";

/** Stops following the OS's theme, when the document follows it. */

export const globalThunks = {
    setDarkMode: createLoggingAsyncThunk(
        "global/setDarkMode",
        async (darkMode: boolean, { dispatch }) => {
            document.querySelector("html")?.classList.toggle("dark", darkMode);
            dispatch(_globalReducerActions._setDarkMode(darkMode));
        },
    ),
};
