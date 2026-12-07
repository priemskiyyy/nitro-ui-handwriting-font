package com.margelo.nitro.handwriting

/** What `work` gives, and how many milliseconds it took. */
internal inline fun <Result> measure(work: () -> Result): Pair<Result, Double> {
  val start = System.nanoTime()
  val result = work()
  return result to (System.nanoTime() - start) / 1_000_000.0
}
