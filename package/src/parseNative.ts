import { z } from "zod";

import type { FontFile, TracedBox } from "./Scan.nitro";

const MILLISECONDS_SCHEMA = z.number().nonnegative();

const TRACED_BOX_SCHEMA = z.object({
  index: z.int().nonnegative(),
  hasInk: z.boolean(),
  milliseconds: MILLISECONDS_SCHEMA,
});

const FONT_FILE_SCHEMA = z.object({
  path: z.string().min(1),
  byteCount: z.int().positive(),
  glyphCount: z.int().positive(),
  milliseconds: MILLISECONDS_SCHEMA,
});

/** A traced box as the module reports it, checked, so a bug in the module shows as a failure, not a wrong count. */
export const parseTracedBox = (box: TracedBox): TracedBox =>
  TRACED_BOX_SCHEMA.parse(box);

/** A font file as the module reports it, checked. */
export const parseFontFile = (file: FontFile): FontFile =>
  FONT_FILE_SCHEMA.parse(file);
