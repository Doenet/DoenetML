export * from "./slice";
export { followDarkModeSetting } from "./follow-dark-mode";
import { _globalReducerActions } from "./slice";
import { globalThunks } from "./thunks";

export const globalActions = { ..._globalReducerActions, ...globalThunks };
