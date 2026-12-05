import { createContext, useContext } from 'react';

/** Whether the page is shown to someone who may see it without changing what it shows. */
export const ViewOnly = createContext(false);

export function useViewOnly() {
    return useContext(ViewOnly);
}
