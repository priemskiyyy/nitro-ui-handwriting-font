import { useColorScheme } from "nitro-ui-renderer";

import { PALETTES } from "constants/PALETTES";

/** The demo's colours for the appearance the phone is in, re-rendering when it switches. */
export const usePalette = () => PALETTES[useColorScheme()];
