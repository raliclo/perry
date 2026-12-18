package com.perry.app

import android.view.SurfaceHolder

/**
 * Reports a BloomView `SurfaceView`'s surface lifecycle to native code.
 *
 * The native side caches one `ANativeWindow*` per BloomView. Once
 * `surfaceDestroyed` returns, that window belongs to a dead buffer queue, so
 * the cache entry is dropped here and `bloomViewGetNativeHandle` returns 0
 * until the next `surfaceCreated`, after which it returns a fresh window.
 */
class PerryBloomSurfaceCallback(private val widgetHandle: Long) : SurfaceHolder.Callback {
    override fun surfaceCreated(holder: SurfaceHolder) {}

    override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) {}

    override fun surfaceDestroyed(holder: SurfaceHolder) {
        PerryBridge.nativeBloomSurfaceDestroyed(widgetHandle)
    }
}
