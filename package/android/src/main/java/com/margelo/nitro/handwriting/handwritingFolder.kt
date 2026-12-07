package com.margelo.nitro.handwriting

import com.margelo.nitro.renderer.AndroidHost
import java.io.File

/** The folder in the cache that fonts, their sources and the template go in: the one the app's FileProvider shares. */
internal fun handwritingFolder(): File = File(AndroidHost.context.cacheDir, "handwriting").apply { mkdirs() }
