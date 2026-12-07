package com.margelo.nitro.handwriting

import com.margelo.nitro.core.Promise

/** Resolves with what `result` holds, or rejects with its error. */
internal fun <Value> Promise<Value>.settle(result: Result<Value>) {
  result.fold(::resolve, ::reject)
}
