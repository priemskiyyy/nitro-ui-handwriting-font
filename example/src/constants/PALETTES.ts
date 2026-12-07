import type { ColorSchemeName } from "nitro-ui-renderer";

const LIGHT = {
  DESK: "#f4f1ea",
  DESK_CLEAR: "rgba(244, 241, 234, 0)",
  CARD: "#fffdf8",
  INK: "#1d1c22",
  INK_SOFT: "#79756c",
  INK_FAINT: "#c9c3b6",
  HAIRLINE: "#e6e0d3",
  TRACK: "#ebe6db",
  PEN: "#1f3b82",
  ON_PEN: "#ffffff",
  ERROR: "#8a3a2b",
  ERROR_BACKGROUND: "#f6e5dd",
  SHADOW: "rgba(60, 48, 30, 0.10)",
};

/** The demo's colours in the phone's light and dark appearance: paper and a fountain pen's blue-black ink. */
export const PALETTES = {
  light: LIGHT,
  dark: {
    DESK: "#131217",
    DESK_CLEAR: "rgba(19, 18, 23, 0)",
    CARD: "#1c1b21",
    INK: "#f1eee6",
    INK_SOFT: "#9a968c",
    INK_FAINT: "#46434c",
    HAIRLINE: "#2a2830",
    TRACK: "#25232b",
    PEN: "#a9bdf2",
    ON_PEN: "#0f1730",
    ERROR: "#f0b4a6",
    ERROR_BACKGROUND: "#3a201b",
    SHADOW: "rgba(0, 0, 0, 0.45)",
  },
} satisfies Record<ColorSchemeName, typeof LIGHT>;
