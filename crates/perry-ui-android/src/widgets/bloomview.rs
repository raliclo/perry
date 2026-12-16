//! BloomView — a native render-surface host widget (issue #2395 / #5519).
//!
//! Reserves an `android.view.SurfaceView` in the Perry UI view tree for an
//! external GPU renderer (e.g. the Bloom engine) to draw into. Perry UI only
//! owns the view; `bloomViewGetNativeHandle` returns the `ANativeWindow*` of the
//! view's `Surface` (via `ANativeWindow_fromSurface`), which user TypeScript
//! hands to the engine's `attachToSurface` → `bloom_attach_native`.
//!
//! A `SurfaceView`'s `Surface` is valid only between `surfaceCreated` and
//! `surfaceDestroyed`. `get_native_handle` returns 0 outside that window, and a
//! `PerryBloomSurfaceCallback` drops the cached window on `surfaceDestroyed`, so
//! when the handle drops to 0 and turns non-zero again (e.g. the app returned
//! from the background) the host must attach again; the pointer value itself
//! may be reused.

use crate::jni_bridge;
use jni::JValue;
use std::sync::Mutex;

// NDK libandroid: turn a Java `android.view.Surface` into a native window the
// GPU backend (wgpu) can build a swapchain on.
#[link(name = "android")]
unsafe extern "C" {
    fn ANativeWindow_fromSurface(
        env: *mut jni::sys::JNIEnv,
        surface: jni::sys::jobject,
    ) -> *mut std::ffi::c_void;
    fn ANativeWindow_release(window: *mut std::ffi::c_void);
}

// `ANativeWindow_fromSurface` returns a window with a +1 reference, so creating
// one per `get_native_handle` call (the host polls it every frame until the
// surface is ready) would leak a reference each time. Cache the first window we
// build per widget handle and hand the same pointer back on later calls; the
// retained reference is released when the surface is destroyed. Keyed by the
// registry handle; a small Vec since an app has at most a handful of BloomViews.
static BLOOM_WINDOWS: Mutex<Vec<(i64, i64)>> = Mutex::new(Vec::new());

/// Create a BloomView host sized `width` × `height` dp. Returns the widget
/// handle, or 0 on JNI failure.
pub fn create(width: f64, height: f64) -> i64 {
    jni_bridge::with_env(|env| {
        let _ = jni_bridge::push_local_frame(env, 8);

        let activity = super::get_activity(env);
        let view = match env.new_object(
            jni::jni_str!("android/view/SurfaceView"),
            jni::jni_sig!("(Landroid/content/Context;)V"),
            &[JValue::Object(&activity)],
        ) {
            Ok(v) => v,
            Err(_) => {
                unsafe {
                    let _ = jni_bridge::pop_local_frame(env, &jni::objects::JObject::null());
                }
                return 0;
            }
        };

        // Let the host view take focus so the attached engine can route key/touch.
        let _ = env.call_method(
            &view,
            jni::jni_str!("setFocusable"),
            jni::jni_sig!("(Z)V"),
            &[JValue::Bool(true)],
        );
        let _ = env.call_method(
            &view,
            jni::jni_str!("setFocusableInTouchMode"),
            jni::jni_sig!("(Z)V"),
            &[JValue::Bool(true)],
        );

        let global_ref = match jni_bridge::new_global_ref(env, &view) {
            Ok(g) => g,
            Err(_) => {
                unsafe {
                    let _ = jni_bridge::pop_local_frame(env, &jni::objects::JObject::null());
                }
                return 0;
            }
        };
        unsafe {
            let _ = jni_bridge::pop_local_frame(env, &jni::objects::JObject::null());
        }

        let handle = super::register_widget(global_ref);
        add_surface_callback(env, handle);
        if width.is_finite() && width >= 1.0 {
            super::set_width(handle, width);
        }
        if height.is_finite() && height >= 1.0 {
            super::set_height(handle, height);
        }
        handle
    })
}

/// Return the `ANativeWindow*` of the BloomView's `Surface` as an integer, for
/// handing to an external GPU renderer. Returns 0 if the handle is unknown or
/// the surface isn't ready yet (not laid out / `surfaceCreated` not fired).
///
/// The `ANativeWindow*` is created once per BloomView (on the first call that
/// finds a ready surface) and cached; later calls return the same pointer, so
/// the host polling this every frame doesn't leak a window reference per call.
/// The cached reference is released on `surfaceDestroyed`; an engine that keeps
/// rendering must hold its own reference (`ANativeWindow_acquire`).
pub fn get_native_handle(handle: i64) -> i64 {
    // Return the window we already built for this view, if any.
    if let Ok(cache) = BLOOM_WINDOWS.lock() {
        if let Some(&(_, win)) = cache.iter().find(|&&(h, _)| h == handle) {
            return win;
        }
    }
    let Some(view_ref) = super::get_widget(handle) else {
        return 0;
    };
    jni_bridge::with_env(|env| {
        let _ = jni_bridge::push_local_frame(env, 8);

        let result = (|| -> Option<i64> {
            // holder = surfaceView.getHolder()
            let holder = env
                .call_method(
                    view_ref.as_obj(),
                    jni::jni_str!("getHolder"),
                    jni::jni_sig!("()Landroid/view/SurfaceHolder;"),
                    &[],
                )
                .ok()?
                .l()
                .ok()?;
            // surface = holder.getSurface()
            let surface = env
                .call_method(
                    &holder,
                    jni::jni_str!("getSurface"),
                    jni::jni_sig!("()Landroid/view/Surface;"),
                    &[],
                )
                .ok()?
                .l()
                .ok()?;
            // Bail unless the surface is backed by a live buffer queue.
            let valid = env
                .call_method(
                    &surface,
                    jni::jni_str!("isValid"),
                    jni::jni_sig!("()Z"),
                    &[],
                )
                .ok()?
                .z()
                .ok()?;
            if !valid {
                return None;
            }
            let env_raw = env.get_raw();
            let win = unsafe { ANativeWindow_fromSurface(env_raw, surface.as_raw()) };
            if win.is_null() {
                None
            } else {
                Some(win as i64)
            }
        })();

        unsafe {
            let _ = jni_bridge::pop_local_frame(env, &jni::objects::JObject::null());
        }
        // Cache the window so the next poll reuses this reference instead of
        // acquiring a fresh one (only on success — keep retrying while not ready).
        if let Some(win) = result {
            if let Ok(mut cache) = BLOOM_WINDOWS.lock() {
                if !cache.iter().any(|&(h, _)| h == handle) {
                    cache.push((handle, win));
                }
            }
            return win;
        }
        0
    })
}

/// Register a `PerryBloomSurfaceCallback` on the view's `SurfaceHolder` so the
/// cached window is dropped when the surface dies.
fn add_surface_callback(env: &mut jni::Env<'_>, handle: i64) {
    let Some(view_ref) = super::get_widget(handle) else {
        return;
    };
    let _ = jni_bridge::push_local_frame(env, 8);
    let _ = (|| -> Option<()> {
        let holder = env
            .call_method(
                view_ref.as_obj(),
                jni::jni_str!("getHolder"),
                jni::jni_sig!("()Landroid/view/SurfaceHolder;"),
                &[],
            )
            .ok()?
            .l()
            .ok()?;
        let callback = env
            .new_object(
                jni::jni_str!("com/perry/app/PerryBloomSurfaceCallback"),
                jni::jni_sig!("(J)V"),
                &[JValue::Long(handle)],
            )
            .ok()?;
        env.call_method(
            &holder,
            jni::jni_str!("addCallback"),
            jni::jni_sig!("(Landroid/view/SurfaceHolder$Callback;)V"),
            &[JValue::Object(&callback)],
        )
        .ok()?;
        Some(())
    })();
    unsafe {
        let _ = jni_bridge::pop_local_frame(env, &jni::objects::JObject::null());
    }
}

/// Remove and return the cached window for `handle`, if any.
fn take_cached_window(cache: &mut Vec<(i64, i64)>, handle: i64) -> Option<i64> {
    let idx = cache.iter().position(|&(h, _)| h == handle)?;
    Some(cache.swap_remove(idx).1)
}

/// `SurfaceHolder.Callback.surfaceDestroyed` for a BloomView, via
/// `PerryBloomSurfaceCallback`. Runs on the UI thread before the surface's
/// buffer queue is torn down.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_perry_app_PerryBridge_nativeBloomSurfaceDestroyed(
    _env: jni::EnvUnowned,
    _class: jni::objects::JClass,
    widget_handle: jni::sys::jlong,
) {
    let win = BLOOM_WINDOWS
        .lock()
        .ok()
        .and_then(|mut cache| take_cached_window(&mut cache, widget_handle as i64));
    if let Some(win) = win {
        unsafe { ANativeWindow_release(win as *mut std::ffi::c_void) };
    }
}
