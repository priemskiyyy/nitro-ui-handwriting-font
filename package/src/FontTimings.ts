/** How long each step of making a font took, in milliseconds. */
export type FontTimings = {
  /** Decoding the photo, upright and no bigger than 12 megapixels. 0 for a photo the maker didn't choose itself. */
  decodeMilliseconds: number;
  /** Finding the template in the photo, from the call to the scan coming back. */
  findMilliseconds: number;
  /** Tracing every box, from the first to the last. */
  traceMilliseconds: number;
  /** The slowest box to trace, as the scan's thread timed it. */
  slowestBoxMilliseconds: number;
  /** Writing the font's source and compiling it with fontc, as the scan's thread timed it. */
  buildMilliseconds: number;
  /** From the photo taken or picked to the font registered with NitroUI: every step above, and the hops between. */
  totalMilliseconds: number;
};
