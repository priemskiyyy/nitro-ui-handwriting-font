import type { HandwrittenFont } from "nitro-ui-handwriting-font";

// Between a number and its unit, and within a step, so a line breaks only between steps.
const NO_BREAK = " ";

const step = (name: string, milliseconds: number) =>
  `${name}${NO_BREAK}${milliseconds.toFixed(0)}${NO_BREAK}ms`;

/** What the font is, and how long each step of making it took, for the font card's footnote. */
export const describeFont = ({
  glyphCount,
  byteCount,
  missingCharacters,
  timings,
}: HandwrittenFont) => ({
  summary: `${glyphCount.toString()}${NO_BREAK}letters · ${(byteCount / 1024).toFixed(1)}${NO_BREAK}KB · made${NO_BREAK}in${NO_BREAK}${(timings.totalMilliseconds / 1000).toFixed(2)}${NO_BREAK}s`,
  timings: [
    step("decode", timings.decodeMilliseconds),
    step("page", timings.findMilliseconds),
    step("trace", timings.traceMilliseconds),
    step("fontc", timings.buildMilliseconds),
  ].join(" · "),
  missing:
    missingCharacters === ""
      ? undefined
      : `Nothing written for ${Array.from(missingCharacters).join(" ")}`,
});
