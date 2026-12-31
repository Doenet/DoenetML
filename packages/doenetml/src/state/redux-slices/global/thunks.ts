import { createLoggingAsyncThunk } from "../../hooks";
import { _globalReducerActions } from "./slice";

export const globalThunks = {
    setDarkMode: createLoggingAsyncThunk(
        "global/setDarkMode",
        async (darkMode: boolean, { dispatch }) => {
            document.querySelector("html")?.classList.toggle("dark", darkMode);
            dispatch(_globalReducerActions._setDarkMode(darkMode));
        },
    ),
};
