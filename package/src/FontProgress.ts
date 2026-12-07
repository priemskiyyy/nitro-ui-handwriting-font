/**
 * Where making a font from a photo has got to. `TRACING` says how many of the template's boxes are traced, and which
 * character was traced last, for a progress line; `READY` comes once the font is registered and ready to show.
 */
export type FontProgress =
  | { status: "IDLE" }
  | { status: "FINDING" }
  | {
      status: "TRACING";
      tracedCount: number;
      boxCount: number;
      character?: string;
    }
  | { status: "BUILDING" }
  | { status: "READY" }
  | { status: "FAILED"; message: string };
