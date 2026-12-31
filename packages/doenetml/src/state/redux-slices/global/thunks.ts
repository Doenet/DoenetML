import { createLoggingAsyncThunk } from "../../hooks";
import { _globalReducerActions } from "./slice";

export const globalThunks = {
    setDarkMode: createLoggingAsyncThunk(
        "global/setDarkMode",
        async (darkMode: boolean, { dispatch }) => {
            dispatch(_globalReducerActions._setDarkMode(darkMode));
        },
    ),
};
