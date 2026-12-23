//! `db.transaction(fn)`: a function that runs `fn` inside a transaction,
//! commits when it returns and rolls back when it throws. Inside an open
//! transaction it uses a savepoint instead, so only its own writes are undone.

use perry_ffi::{
    closure_capture_f64, js_array_get, js_array_length, js_function_info, set_closure_capture_f64,
    ArrayHeader, Handle, JsThis, JsValue, RawClosureHeader, TransientRootScope,
};

use crate::error::Failure;

unsafe extern "C" {
    fn js_get_exception() -> f64;
    fn js_clear_exception();
    fn js_value_is_closure(value_bits: i64) -> i32;
    /// Runs `body(ctx)` under a landing pad: 0 when it returned, 1 when a JS
    /// throw landed, with the value in the exception slot.
    fn js_trap_call(
        body: unsafe extern "C-unwind" fn(*mut core::ffi::c_void),
        ctx: *mut core::ffi::c_void,
    ) -> core::ffi::c_int;
}

/// Each variant's property name and the statement that opens it.
const VARIANTS: [(&[u8], &str); 4] = [
    (b"default", "BEGIN"),
    (b"deferred", "BEGIN DEFERRED"),
    (b"immediate", "BEGIN IMMEDIATE"),
    (b"exclusive", "BEGIN EXCLUSIVE"),
];
const SAVEPOINT: [&str; 3] = [
    "SAVEPOINT `\t_bs3.\t`",
    "RELEASE `\t_bs3.\t`",
    "ROLLBACK TO `\t_bs3.\t`",
];

fn js(value: f64) -> JsValue {
    JsValue::from_bits(value.to_bits())
}

/// The registry id of a handle value, whose tag is not a pointer's.
fn handle_id(value: JsValue) -> Handle {
    debug_assert!(value.is_handle());
    (value.bits() & 0x0000_FFFF_FFFF_FFFF) as Handle
}

fn is_function(value: f64) -> bool {
    unsafe { js_value_is_closure(value.to_bits() as i64) != 0 }
}

/// The transaction function for `function`, with `deferred`, `immediate` and
/// `exclusive` variants. Each variant carries all of them and the database.
pub(crate) unsafe fn create(db: Handle, function: f64) -> f64 {
    if !is_function(function) {
        Failure::Type("Expected first argument to be a function").throw();
    }
    unsafe {
        let scope = TransientRootScope::enter();
        let database = f64::from_bits(JsValue::from_handle(db as u64).bits());
        let function = scope.root_nanbox(function);
        let variants = [0.0, 1.0, 2.0, 3.0].map(|variant| {
            let closure = perry_ffi::alloc_closure(js_function_info!(run, 1; with_rest(0)), 3);
            set_closure_capture_f64(closure, 0, database);
            set_closure_capture_f64(closure, 1, function.get());
            set_closure_capture_f64(closure, 2, variant);
            scope.root_nanbox(f64::from_bits(JsValue::from_object_ptr(closure).bits()))
        });
        for target in &variants {
            for ((name, _), variant) in VARIANTS.iter().zip(&variants) {
                perry_ffi::runtime_set(target.get(), name, variant.get());
            }
            perry_ffi::runtime_set(target.get(), b"database", database);
        }
        variants[0].get()
    }
}

/// The body of a transaction function; `args` is its rest array.
unsafe extern "C" fn run(closure: *const RawClosureHeader, this: JsThis, args: f64) -> f64 {
    unsafe {
        let scope = TransientRootScope::enter();
        let db = handle_id(js(closure_capture_f64(closure, 0)));
        let function = scope.root_nanbox(closure_capture_f64(closure, 1));
        let begin = VARIANTS[closure_capture_f64(closure, 2) as usize].1;
        let this = scope.root_nanbox(this.as_f64());
        let args = scope.root_nanbox(args);

        let nested = crate::in_transaction(db).unwrap_or_else(|failure| failure.throw());
        let [before, after, undo] = if nested {
            SAVEPOINT
        } else {
            [begin, "COMMIT", "ROLLBACK"]
        };
        if let Err(failure) = crate::execute(db, before) {
            failure.throw();
        }
        // Owned out here: a throw out of the callback runs no destructors.
        let mut values = Vec::new();
        let returned = catch(|| {
            let array = js(args.get()).as_pointer::<ArrayHeader>();
            values.extend(
                (0..js_array_length(array)).map(|i| f64::from_bits(js_array_get(array, i).bits())),
            );
            let result =
                perry_ffi::call_value(function.get(), JsThis::from_f64(this.get()), &values);
            if !js(result).is_reference() {
                return result;
            }
            let scope = TransientRootScope::enter();
            let result = scope.root_nanbox(result);
            if is_function(perry_ffi::runtime_get(result.get(), b"then")) {
                Failure::Type("Transaction function cannot return a promise").throw();
            }
            result.get()
        });
        drop(values);
        let committed = match returned {
            Ok(value) => match crate::execute(db, after) {
                Ok(()) => return value,
                Err(failure) => Err(failure),
            },
            Err(thrown) => Ok(thrown),
        };
        // The callback can end the transaction itself, or close the database.
        if crate::in_transaction(db).unwrap_or(false) {
            let undone = crate::execute(db, undo);
            if undone.is_ok() && nested {
                let _ = crate::execute(db, after);
            }
        }
        match committed {
            Ok(thrown) => perry_ffi::throw_program_value(thrown),
            Err(failure) => failure.throw(),
        }
    }
}

/// Run `f`; `Err` holds the value it threw.
fn catch<F: FnOnce() -> f64>(f: F) -> Result<f64, f64> {
    struct Call<F> {
        f: Option<F>,
        value: f64,
    }
    unsafe extern "C-unwind" fn invoke<F: FnOnce() -> f64>(raw: *mut core::ffi::c_void) {
        let call = unsafe { &mut *raw.cast::<Call<F>>() };
        if let Some(f) = call.f.take() {
            call.value = f();
        }
    }
    let mut call = Call {
        f: Some(f),
        value: 0.0,
    };
    // SAFETY: `call` outlives the trap, which runs `invoke` once.
    unsafe {
        if js_trap_call(invoke::<F>, (&raw mut call).cast()) == 0 {
            return Ok(call.value);
        }
        let thrown = js_get_exception();
        js_clear_exception();
        Err(thrown)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_transaction_function_keeps_the_id_of_its_database() {
        for id in [1, 7, 0x1_0000] {
            assert_eq!(handle_id(JsValue::from_handle(id)), id as Handle);
        }
    }
}
