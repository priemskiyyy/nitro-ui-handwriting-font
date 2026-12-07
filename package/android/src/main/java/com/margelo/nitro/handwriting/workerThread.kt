package com.margelo.nitro.handwriting

import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.ThreadPoolExecutor
import java.util.concurrent.TimeUnit

private const val IDLE_SECONDS = 30L

/** fontc recurses deeper than a default thread's stack allows. */
private const val STACK_SIZE = 8L * 1024 * 1024

/** A thread that runs jobs one at a time, and ends once it's idle, so a scan JavaScript lets go of leaves none behind. */
internal fun workerThread(name: String): ThreadPoolExecutor =
  ThreadPoolExecutor(1, 1, IDLE_SECONDS, TimeUnit.SECONDS, LinkedBlockingQueue()) { job ->
      Thread(null, job, name, STACK_SIZE)
    }
    .apply { allowCoreThreadTimeOut(true) }
