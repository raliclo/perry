//! Classes of interpreted code: evaluation, construction, `super` and
//! private members.
//!
//! A class constructor is an interpreter closure over [`class_ctor_thunk`],
//! whose prepared function carries a [`ClassInfo`]. The runtime's construct
//! paths ask [`construct_class`] first, because a derived class has no receiver
//! before its parent returns one.
//!
//! What `super`, `new.target` and a derived constructor's `this` mean is
//! lexical, so it lives in scopes under keys no identifier can spell: an arrow
//! function or a direct eval finds it through its scope chain, also after the
//! constructor returned.
//!
//! Decorators, `accessor` fields and TypeScript-only members throw the
//! diagnostic of `bridge::throw_unsupported`.

use std::sync::atomic::{AtomicU64, Ordering};

use perry_parser::swc_ecma_ast as ast;

use super::bridge::{self, throw_unsupported};
use super::expr::{
    call_value, codegen_blocked, eval_args, eval_expr, eval_named, throw_codegen_blocked,
};
use super::interp::{self, Ctx, FnKind};
use super::{InterpBody, InterpFn, env, root_get, root_push, roots_len, roots_truncate};

/// `[[HomeObject]]` of the methods of a scope.
const HOME_KEY: &str = "perry dyn home";
/// The class constructor whose parent `super(...)` calls.
const CTOR_KEY: &str = "perry dyn constructor";
/// `this` of a derived constructor; undefined until `super(...)` returns
/// (what it returns is always an object).
const THIS_KEY: &str = "perry dyn this";
const NEW_TARGET_KEY: &str = "perry dyn new.target";
/// The class's number in the names of its private elements.
const PRIVATE_ID_KEY: &str = "perry dyn private id";
const CLASS_NAME_KEY: &str = "perry dyn class name";

/// The `this` of an activation whose own is under [`THIS_KEY`].
const UNBOUND: u64 = crate::value::TAG_HOLE;

/// What construction needs of a class, beside the constructor's code.
pub(crate) struct ClassInfo {
    derived: bool,
    /// The class has no `constructor`; a derived one passes its arguments on.
    default_ctor: bool,
    fields: Vec<InstanceField>,
    /// Some private name of the class belongs to its instances.
    instance_private: bool,
    instance_private_methods: bool,
    private_id: u64,
}

struct InstanceField {
    key: FieldKey,
    value: Option<Box<ast::Expr>>,
}

enum FieldKey {
    Name(String),
    /// The class scope holds the key, evaluated with the class.
    Computed(String),
    Private(String),
}

impl FieldKey {
    /// The key of the public field at `index` of its class.
    fn of(key: &ast::PropName, index: usize) -> Self {
        match static_key(key) {
            Some(name) => Self::Name(name),
            None => Self::Computed(computed_slot(index)),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum PrivateKind {
    Field,
    Method,
    Accessor,
}

// ── lexical records ────────────────────────────────────────────────────────

pub(super) fn define_new_target(env: f64, new_target: f64) {
    env::define(env, NEW_TARGET_KEY, new_target);
}

pub(super) fn new_target(env_idx: usize) -> f64 {
    env::lookup_internal(root_get(env_idx), NEW_TARGET_KEY).unwrap_or_else(bridge::undefined)
}

/// `this`: the frame's, or in a derived constructor what `super(...)` bound.
pub(super) fn this_value(ctx: &Ctx, env_idx: usize) -> f64 {
    let this = root_get(ctx.this_idx);
    if this.to_bits() != UNBOUND {
        return this;
    }
    match env::lookup_internal(root_get(env_idx), THIS_KEY) {
        Some(this) if !bridge::is_undefined(this) => this,
        _ => bridge::throw_reference_error(
            "Must call super constructor in derived class before accessing 'this' or returning \
             from derived constructor",
        ),
    }
}

/// A scope under `env_idx` for the methods of `home`; rooted.
pub(super) fn home_scope(env_idx: usize, home: f64) -> usize {
    let home_idx = root_push(home);
    let scope = env::env_new(root_get(env_idx));
    let scope_idx = root_push(scope);
    env::define(root_get(scope_idx), HOME_KEY, root_get(home_idx));
    scope_idx
}

/// The base of a `super` reference: the home object's prototype.
fn super_base(env_idx: usize) -> f64 {
    match env::lookup_internal(root_get(env_idx), HOME_KEY) {
        Some(home) => crate::object::js_object_get_prototype_of(home),
        None => bridge::throw_syntax_error("'super' keyword unexpected here"),
    }
}

// ── super ──────────────────────────────────────────────────────────────────

/// The parts of `super.x`, rooted: receiver, base, key.
pub(super) fn super_reference(
    ctx: &Ctx,
    prop: &ast::SuperPropExpr,
    env_idx: usize,
) -> (usize, usize, usize) {
    let this_idx = root_push(this_value(ctx, env_idx));
    let key = match &prop.prop {
        ast::SuperProp::Ident(name) => bridge::make_string(&name.sym),
        ast::SuperProp::Computed(key) => eval_expr(ctx, &key.expr, env_idx),
    };
    let key_idx = root_push(key);
    let base_idx = root_push(super_base(env_idx));
    (this_idx, base_idx, key_idx)
}

pub(super) fn super_get(this_idx: usize, base_idx: usize, key_idx: usize) -> f64 {
    let base = root_get(base_idx);
    if bridge::is_nullish(base) {
        bridge::throw_type_error(&format!(
            "Cannot read properties of null (reading '{}')",
            bridge::to_rust_string(root_get(key_idx))
        ));
    }
    crate::proxy::js_reflect_get(base, root_get(key_idx), root_get(this_idx))
}

pub(super) fn super_set(this_idx: usize, base_idx: usize, key_idx: usize, value: f64) {
    let base = root_get(base_idx);
    if bridge::is_nullish(base) {
        bridge::throw_type_error(&format!(
            "Cannot set properties of null (setting '{}')",
            bridge::to_rust_string(root_get(key_idx))
        ));
    }
    crate::proxy::js_put_value_set(base, root_get(key_idx), value, root_get(this_idx), 1);
}

/// `super.m(...)`: the inherited method on this receiver.
pub(super) fn super_method_call(
    ctx: &Ctx,
    prop: &ast::SuperPropExpr,
    args: &[ast::ExprOrSpread],
    env_idx: usize,
) -> f64 {
    let base = roots_len();
    let (this_idx, base_idx, key_idx) = super_reference(ctx, prop, env_idx);
    let callee_idx = root_push(super_get(this_idx, base_idx, key_idx));
    let result = call_value(ctx, callee_idx, this_idx, || {
        let args = eval_args(ctx, args, env_idx);
        if !crate::object::value_is_callable(root_get(callee_idx)) {
            bridge::throw_type_error(&format!(
                "(intermediate value).{} is not a function",
                bridge::to_rust_string(root_get(key_idx))
            ));
        }
        args
    });
    roots_truncate(base);
    result
}

/// `super(...)`.
pub(super) fn super_call(ctx: &Ctx, args: &[ast::ExprOrSpread], env_idx: usize) -> f64 {
    let base = roots_len();
    let Some(ctor) = env::lookup_internal(root_get(env_idx), CTOR_KEY) else {
        bridge::throw_syntax_error("'super' keyword unexpected here");
    };
    let ctor_idx = root_push(ctor);
    let parent_idx = root_push(crate::object::js_object_get_prototype_of(root_get(
        ctor_idx,
    )));
    let blocked = codegen_blocked(ctx, root_get(parent_idx));
    let args = eval_args(ctx, args, env_idx);
    if blocked {
        throw_codegen_blocked();
    }
    let result = construct_parent(ctx, ctor_idx, parent_idx, &args, env_idx);
    roots_truncate(base);
    result
}

/// Construct the parent, bind the result as `this` and run the class's field
/// initializers on it.
fn construct_parent(
    ctx: &Ctx,
    ctor_idx: usize,
    parent_idx: usize,
    args: &[f64],
    env_idx: usize,
) -> f64 {
    let parent = root_get(parent_idx);
    if !crate::object::property_ops::is_constructor_function(parent) {
        throw_no_super_constructor(ctor_idx, parent_idx);
    }
    // SAFETY: `args` is a snapshot of rooted values; nothing allocates before the call.
    let result = unsafe {
        crate::object::js_new_function_construct_with_new_target(
            parent,
            args.as_ptr(),
            args.len(),
            new_target(env_idx),
        )
    };
    let result_idx = root_push(result);
    let bound = env::lookup_internal(root_get(env_idx), THIS_KEY);
    if bound.is_some_and(|this| !bridge::is_undefined(this)) {
        bridge::throw_reference_error("Super constructor may only be called once");
    }
    env::assign_internal(root_get(env_idx), THIS_KEY, root_get(result_idx));
    init_instance(ctx, ctor_idx, result_idx);
    root_get(result_idx)
}

fn throw_no_super_constructor(ctor_idx: usize, parent_idx: usize) -> ! {
    let parent = root_get(parent_idx);
    let parent = if crate::object::value_is_callable(parent) {
        let name = bridge::get_member(parent, "name");
        match bridge::to_rust_string(name) {
            name if name.is_empty() => "null".to_string(),
            name => name,
        }
    } else {
        crate::object::property_ops::value_display_string(parent)
    };
    let class = match class_name(root_get(ctor_idx)) {
        name if name.is_empty() => "anonymous class".to_string(),
        name => name,
    };
    bridge::throw_type_error(&format!(
        "Super constructor {parent} of {class} is not a constructor"
    ))
}

fn class_name(ctor: f64) -> String {
    let name = bridge::get_member(ctor, "name");
    bridge::read_string(name).unwrap_or_default()
}

// ── construction ───────────────────────────────────────────────────────────

/// The class constructor behind `func`, if it is one.
fn class_closure(func: f64) -> Option<*const crate::closure::ClosureHeader> {
    let value = crate::value::JSValue::from_bits(func.to_bits());
    if !value.is_pointer() || !crate::closure::is_closure_ptr(value.as_pointer::<u8>() as usize) {
        return None;
    }
    let closure = value.as_pointer::<crate::closure::ClosureHeader>();
    (crate::closure::get_valid_func_ptr(closure) == class_ctor_thunk as *const u8)
        .then_some(closure)
}

/// `[[Construct]]` of a class of interpreted code; `None` for every other
/// callee.
pub(crate) fn construct_class(func: f64, args: &[f64], new_target: f64) -> Option<f64> {
    let closure = class_closure(func)?;
    let scope = crate::gc::RuntimeHandleScope::new();
    let func = scope.root_nanbox_f64(func);
    let new_target = scope.root_nanbox_f64(new_target);
    let args = scope.root_args(args);
    let this = if is_derived(closure) {
        f64::from_bits(UNBOUND)
    } else {
        // SAFETY: `new_target` is a live constructor.
        unsafe { crate::object::construct_object_with_new_target(new_target.get_nanbox_f64()) }
    };
    let args = (0..args.len())
        .map(|index| args.get(index).unwrap_or_default())
        .collect::<Vec<_>>();
    let closure = crate::value::js_nanbox_get_pointer(func.get_nanbox_f64());
    Some(interp::invoke_closure(
        closure as *const crate::closure::ClosureHeader,
        this,
        new_target.get_nanbox_f64(),
        &args,
    ))
}

fn is_derived(closure: *const crate::closure::ClosureHeader) -> bool {
    let function = super::lookup_fn(crate::closure::js_closure_get_capture_f64(closure, 0));
    function.is_some_and(|function| function.class.as_ref().is_some_and(|class| class.derived))
}

#[cfg(not(panic = "abort"))]
pub(super) extern "C-unwind" fn class_ctor_thunk(
    closure: *const crate::closure::ClosureHeader,
    this: crate::closure::JsThis,
    raw_args: f64,
) -> f64 {
    class_ctor_thunk_impl(closure, this, raw_args)
}

#[cfg(panic = "abort")]
pub(super) extern "C" fn class_ctor_thunk(
    closure: *const crate::closure::ClosureHeader,
    this: crate::closure::JsThis,
    raw_args: f64,
) -> f64 {
    class_ctor_thunk_impl(closure, this, raw_args)
}

/// A call of the class. A `[[Construct]]` that did not go through
/// [`construct_class`] (`super(...)` of a compiled class) names its
/// `new.target` and hands over the receiver it made.
fn class_ctor_thunk_impl(
    closure: *const crate::closure::ClosureHeader,
    this: crate::closure::JsThis,
    raw_args: f64,
) -> f64 {
    let new_target = crate::object::own_new_target(closure);
    if bridge::is_undefined(new_target) {
        let name = class_name(crate::value::js_nanbox_pointer(closure as i64));
        bridge::throw_type_error(&if name.is_empty() {
            "Class constructors cannot be invoked without 'new'".to_string()
        } else {
            format!("Class constructor {name} cannot be invoked without 'new'")
        });
    }
    let this = if is_derived(closure) {
        f64::from_bits(UNBOUND)
    } else {
        this.as_f64()
    };
    interp::invoke_closure(closure, this, new_target, &interp::rest_args(raw_args))
}

/// The start of a constructor's activation, before its parameters.
pub(super) fn enter_constructor(ctx: &Ctx, class: &ClassInfo, callee_idx: usize, env_idx: usize) {
    if class.derived {
        env::define(root_get(env_idx), THIS_KEY, bridge::undefined());
    } else {
        init_instance(ctx, callee_idx, ctx.this_idx);
    }
}

/// `constructor(...args) { super(...args); }`, without the iteration.
pub(super) fn run_default_constructor(
    ctx: &Ctx,
    class: &ClassInfo,
    callee_idx: usize,
    arg_idxs: &[usize],
    env_idx: usize,
) -> bool {
    if !class.default_ctor {
        return false;
    }
    if class.derived {
        let parent = crate::object::js_object_get_prototype_of(root_get(callee_idx));
        let parent_idx = root_push(parent);
        let args = arg_idxs
            .iter()
            .map(|&idx| root_get(idx))
            .collect::<Vec<_>>();
        construct_parent(ctx, callee_idx, parent_idx, &args, env_idx);
    }
    true
}

/// The result of a construction whose body returned `returned`.
pub(super) fn constructor_result(
    ctx: &Ctx,
    class: &ClassInfo,
    returned: f64,
    env_idx: usize,
) -> f64 {
    if crate::object::constructor_return_overrides_this(returned) {
        return returned;
    }
    if class.derived && !bridge::is_undefined(returned) {
        bridge::throw_type_error("Derived constructors may only return object or undefined");
    }
    this_value(ctx, env_idx)
}

/// Add the private methods and the fields of the class `ctor_idx` to the
/// object at `this_idx`.
fn init_instance(ctx: &Ctx, ctor_idx: usize, this_idx: usize) {
    let base = roots_len();
    let closure = crate::value::js_nanbox_get_pointer(root_get(ctor_idx))
        as *const crate::closure::ClosureHeader;
    let fn_id = crate::closure::js_closure_get_capture_f64(closure, 0);
    let scope = f64::from_bits(crate::closure::js_closure_get_capture_bits(closure, 1));
    let scope_idx = root_push(scope);
    let function = super::function_owner::pin_function(fn_id).expect("a class owns its code");
    let class = function.class.as_deref().expect("a class constructor");
    if class.instance_private {
        let owner = env::find_owner(root_get(scope_idx), PRIVATE_ID_KEY).expect("a class scope");
        let owner_idx = root_push(owner);
        let brand = brand_element(class.private_id, false);
        if class.instance_private_methods && has_brand(&brand, root_get(this_idx), owner_idx) {
            bridge::throw_type_error(&format!(
                "Cannot initialize private methods of class {} twice on the same object",
                scope_class_name(owner_idx)
            ));
        }
        if !brand.set(root_get(this_idx), root_get(owner_idx)) {
            bridge::throw_type_error("Cannot initialize private members on this object");
        }
    }
    if !class.fields.is_empty() {
        let field_env_idx = root_push(env::env_new(root_get(scope_idx)));
        define_new_target(root_get(field_env_idx), bridge::undefined());
        let field_ctx = Ctx {
            this_idx,
            ret_idx: root_push(bridge::undefined()),
            variable_env_idx: field_env_idx,
            strict: true,
            owner_fn: fn_id,
            may_eval: true,
            ..*ctx
        };
        for field in &class.fields {
            define_field(
                &field_ctx,
                &field.key,
                field.value.as_deref(),
                field_env_idx,
            );
        }
    }
    roots_truncate(base);
}

/// Evaluate a field's initializer with the object as `this` and define it.
fn define_field(ctx: &Ctx, key: &FieldKey, value: Option<&ast::Expr>, env_idx: usize) {
    let base = roots_len();
    let (key_value, name) = match key {
        FieldKey::Name(name) => (bridge::make_string(name), name.clone()),
        FieldKey::Private(name) => (bridge::undefined(), name.clone()),
        FieldKey::Computed(slot) => {
            let key = env::lookup_internal(root_get(env_idx), slot).expect("an evaluated key");
            (key, property_name_text(key))
        }
    };
    let key_idx = root_push(key_value);
    let value_idx = root_push(match value {
        Some(value) => eval_named(ctx, value, env_idx, &name),
        None => bridge::undefined(),
    });
    let this = root_get(ctx.this_idx);
    if let FieldKey::Private(name) = key {
        add_private_field(ctx.this_idx, name, value_idx, env_idx);
    } else if !crate::object::property_ops::create_data_property(
        this,
        root_get(key_idx),
        root_get(value_idx),
    ) {
        bridge::throw_type_error(&format!(
            "Cannot define property {name}, object is not extensible"
        ));
    }
    roots_truncate(base);
}

/// A property key as part of a function name: `[description]` for a symbol.
fn property_name_text(key: f64) -> String {
    // SAFETY: a live value.
    if unsafe { crate::symbol::js_is_symbol(key) } == 0 {
        return bridge::to_rust_string(key);
    }
    match bridge::read_string(bridge::get_member(key, "description")) {
        Some(description) => format!("[{description}]"),
        None => String::new(),
    }
}

// ── private members ────────────────────────────────────────────────────────

type PrivateElement = crate::object::field_get_set::RuntimePrivateElement;

/// An object that ran the class's initializers holds the class scope under
/// this element, which tells two evaluations of one class apart.
fn brand_element(class: u64, is_static: bool) -> PrivateElement {
    let side = if is_static { "static" } else { "own" };
    PrivateElement::new(&format!("#i{class}.{side}"))
}

fn has_brand(brand: &PrivateElement, object: f64, owner_idx: usize) -> bool {
    brand
        .get(object)
        .is_some_and(|scope| scope.to_bits() == root_get(owner_idx).to_bits())
}

fn scope_class_name(owner_idx: usize) -> String {
    let name = env::lookup_internal(root_get(owner_idx), CLASS_NAME_KEY);
    match name.and_then(bridge::read_string) {
        Some(name) if !name.is_empty() => name,
        _ => "anonymous".to_string(),
    }
}

fn scope_name(name: &ast::PrivateName) -> String {
    format!("#{}", name.name.trim_start_matches('#'))
}

/// What the class scope says about one of its private names.
struct PrivateMember {
    /// Root index of the class scope.
    owner_idx: usize,
    name: String,
    kind: PrivateKind,
    is_static: bool,
    class: u64,
    index: u64,
}

impl PrivateMember {
    fn encode(kind: PrivateKind, is_static: bool, index: usize) -> f64 {
        bridge::make_number((index * 8 + usize::from(is_static) * 4 + kind as usize) as f64)
    }

    fn resolve(name: &ast::PrivateName, env_idx: usize) -> Self {
        Self::resolve_name(scope_name(name), env_idx)
    }

    fn resolve_name(name: String, env_idx: usize) -> Self {
        let Some(owner) = env::find_owner(root_get(env_idx), &name) else {
            bridge::throw_syntax_error(&format!(
                "Private field '{name}' must be declared in an enclosing class"
            ));
        };
        let owner_idx = root_push(owner);
        let read = |key: &str| {
            let value = env::lookup_internal(root_get(owner_idx), key).expect("a private name");
            bridge::to_number(value) as u64
        };
        let code = read(&name);
        Self {
            owner_idx,
            kind: match code & 3 {
                0 => PrivateKind::Field,
                1 => PrivateKind::Method,
                _ => PrivateKind::Accessor,
            },
            is_static: code & 4 != 0,
            index: code >> 3,
            class: read(PRIVATE_ID_KEY),
            name,
        }
    }

    fn element(&self) -> PrivateElement {
        PrivateElement::new(&format!("#i{}.{}", self.class, self.index))
    }

    fn is_on(&self, object: f64) -> bool {
        has_brand(
            &brand_element(self.class, self.is_static),
            object,
            self.owner_idx,
        ) && (self.kind != PrivateKind::Field || self.element().get(object).is_some())
    }

    /// The function the class scope holds for the member.
    fn function(&self, role: &str) -> Option<f64> {
        env::lookup_internal(root_get(self.owner_idx), &format!("{} {role}", self.name))
    }

    fn check_receiver(&self, object: f64, field_message: &str) {
        if self.is_on(object) {
            return;
        }
        let name = &self.name;
        bridge::throw_type_error(&if self.kind == PrivateKind::Field {
            format!("Cannot {field_message} an object whose class did not declare it")
                .replace("{}", name)
        } else {
            format!(
                "Receiver must be {}class {}",
                if self.is_static {
                    ""
                } else {
                    "an instance of "
                },
                scope_class_name(self.owner_idx)
            )
        });
    }
}

/// `object.#name` of the object at `object_idx`.
pub(super) fn private_get(object_idx: usize, name: &ast::PrivateName, env_idx: usize) -> f64 {
    let member = PrivateMember::resolve(name, env_idx);
    let object = root_get(object_idx);
    if bridge::is_nullish(object) {
        bridge::throw_type_error(&format!(
            "Cannot read properties of {} (reading '{}')",
            bridge::to_rust_string(object),
            member.name
        ));
    }
    member.check_receiver(object, "read private member {} from");
    let value = match member.kind {
        PrivateKind::Field => member.element().get(root_get(object_idx)),
        PrivateKind::Method => member.function("fn"),
        PrivateKind::Accessor => match member.function("get") {
            Some(getter) => Some(bridge::call_function(getter, root_get(object_idx), &[])),
            None => {
                bridge::throw_type_error(&format!("'{}' was defined without a getter", member.name))
            }
        },
    };
    roots_truncate(member.owner_idx);
    value.expect("a checked private member")
}

/// `object.#name = value`.
pub(super) fn private_set(
    object_idx: usize,
    name: &ast::PrivateName,
    value_idx: usize,
    env_idx: usize,
) {
    let member = PrivateMember::resolve(name, env_idx);
    let object = root_get(object_idx);
    if bridge::is_nullish(object) {
        bridge::throw_type_error(&format!(
            "Cannot set properties of {} (setting '{}')",
            bridge::to_rust_string(object),
            member.name
        ));
    }
    if member.kind == PrivateKind::Method {
        bridge::throw_type_error(&format!("Private method '{}' is not writable", member.name));
    }
    member.check_receiver(object, "write private member {} to");
    if member.kind == PrivateKind::Field {
        member
            .element()
            .set(root_get(object_idx), root_get(value_idx));
    } else if let Some(setter) = member.function("set") {
        bridge::call_function(setter, root_get(object_idx), &[root_get(value_idx)]);
    } else {
        bridge::throw_type_error(&format!("'{}' was defined without a setter", member.name));
    }
    roots_truncate(member.owner_idx);
}

/// `#name in object`.
pub(super) fn private_in(object: f64, name: &ast::PrivateName, env_idx: usize) -> bool {
    let object_idx = root_push(object);
    let member = PrivateMember::resolve(name, env_idx);
    if !crate::object::constructor_return_overrides_this(root_get(object_idx)) {
        bridge::throw_type_error(&format!(
            "Cannot use 'in' operator to search for '{}' in {}",
            member.name,
            bridge::to_rust_string(root_get(object_idx))
        ));
    }
    let found = member.is_on(root_get(object_idx));
    roots_truncate(object_idx);
    found
}

fn add_private_field(this_idx: usize, name: &str, value_idx: usize, env_idx: usize) {
    let member = PrivateMember::resolve_name(name.to_string(), env_idx);
    let element = member.element();
    if element.get(root_get(this_idx)).is_some() {
        bridge::throw_type_error(&format!(
            "Cannot initialize {name} twice on the same object"
        ));
    }
    if !element.set(root_get(this_idx), root_get(value_idx)) {
        bridge::throw_type_error(&format!("Cannot initialize {name} on this object"));
    }
    roots_truncate(member.owner_idx);
}

// ── class definition ───────────────────────────────────────────────────────

/// The static text of a member key; `None` when it is computed.
fn static_key(key: &ast::PropName) -> Option<String> {
    match key {
        ast::PropName::Ident(name) => Some(name.sym.to_string()),
        ast::PropName::Str(text) => {
            Some(String::from_utf8_lossy(text.value.as_bytes()).into_owned())
        }
        ast::PropName::Num(number) => {
            Some(bridge::to_rust_string(bridge::make_number(number.value)))
        }
        ast::PropName::BigInt(number) => Some(number.value.to_string()),
        ast::PropName::Computed(_) => None,
    }
}

fn computed_slot(index: usize) -> String {
    format!("perry dyn key {index}")
}

/// The constructor's code and what construction needs, from the class text.
fn build_class_fn(class: &ast::Class) -> InterpFn {
    static NEXT_PRIVATE_ID: AtomicU64 = AtomicU64::new(1);
    let mut params = Vec::new();
    let mut body = Vec::new();
    let mut info = ClassInfo {
        derived: class.super_class.is_some(),
        default_ctor: true,
        fields: Vec::new(),
        instance_private: false,
        instance_private_methods: false,
        private_id: NEXT_PRIVATE_ID.fetch_add(1, Ordering::Relaxed),
    };
    for (index, member) in class.body.iter().enumerate() {
        match member {
            ast::ClassMember::Constructor(ctor) => {
                // An overload signature has no body.
                let Some(block) = &ctor.body else { continue };
                info.default_ctor = false;
                params = ctor
                    .params
                    .iter()
                    .map(|param| match param {
                        ast::ParamOrTsParamProp::Param(param) => param.pat.clone(),
                        ast::ParamOrTsParamProp::TsParamProp(_) => {
                            throw_unsupported("TypeScript parameter property in class constructor")
                        }
                    })
                    .collect();
                body = block.stmts.clone();
            }
            ast::ClassMember::ClassProp(prop) if !prop.is_static => {
                info.fields.push(InstanceField {
                    key: FieldKey::of(&prop.key, index),
                    value: prop.value.clone(),
                });
            }
            ast::ClassMember::PrivateProp(prop) if !prop.is_static => {
                info.instance_private = true;
                info.fields.push(InstanceField {
                    key: FieldKey::Private(scope_name(&prop.key)),
                    value: prop.value.clone(),
                });
            }
            ast::ClassMember::PrivateMethod(method) if !method.is_static => {
                info.instance_private = true;
                info.instance_private_methods = true;
            }
            _ => {}
        }
    }
    let mut function = interp::build_interp_fn(params, InterpBody::Block(body), true);
    function.kind = FnKind::ClassConstructor;
    function.class = Some(Box::new(info));
    function
}

/// The root indices the members of one class evaluation are defined with.
struct ClassScopes {
    ctor_idx: usize,
    proto_idx: usize,
    /// The class scope: its own name, its private names, its computed keys.
    class_env_idx: usize,
    /// The scopes of instance and static members, with their home objects.
    instance_env_idx: usize,
    static_env_idx: usize,
}

/// Evaluate a class declaration or expression. `name` is the class's own
/// name, `inferred` the one an anonymous class takes from its binding.
pub(super) fn eval_class(
    ctx: &Ctx,
    class: &ast::Class,
    name: Option<&str>,
    inferred: &str,
    env_idx: usize,
) -> f64 {
    if !class.decorators.is_empty() {
        throw_unsupported("class decorator");
    }
    crate::dyn_eval_hooks::install_construct_class();
    let base = roots_len();
    let ctx = &Ctx {
        strict: true,
        ..*ctx
    };
    let fn_id = interp::fn_id_for_node(ctx, class as *const ast::Class as usize, || {
        build_class_fn(class)
    });
    let function = super::function_owner::pin_function(fn_id).expect("a registered class");
    let info = function.class.as_deref().expect("a class constructor");

    let class_env_idx = root_push(env::env_new(root_get(env_idx)));
    if let Some(name) = name {
        env::define_uninitialized(root_get(class_env_idx), name);
    }
    declare_private_names(class, info, name.unwrap_or(inferred), class_env_idx);
    let (parent_idx, parent_proto_idx) = match &class.super_class {
        Some(heritage) => eval_heritage(ctx, heritage, class_env_idx),
        None => (None, None),
    };
    let proto = match parent_proto_idx {
        Some(parent_proto_idx) => crate::object::js_object_create(root_get(parent_proto_idx)),
        None => bridge::attach_intrinsic_prototype(
            bridge::object_new(),
            root_get(ctx.intrinsics_idx),
            "Object",
        ),
    };
    let proto_idx = root_push(proto);

    let has_home = info.derived || super::scan::mentions_super(class);
    let instance_env_idx = if has_home {
        home_scope(class_env_idx, root_get(proto_idx))
    } else {
        class_env_idx
    };
    let ctor = interp::alloc_interp_closure(
        fn_id,
        root_get(instance_env_idx),
        None,
        interp::EvalRealm::of(ctx),
    );
    let ctor_idx = root_push(ctor);
    let scopes = ClassScopes {
        ctor_idx,
        proto_idx,
        class_env_idx,
        instance_env_idx,
        static_env_idx: if has_home {
            env::define(root_get(instance_env_idx), CTOR_KEY, root_get(ctor_idx));
            home_scope(class_env_idx, root_get(ctor_idx))
        } else {
            class_env_idx
        },
    };
    if let Some(parent_idx) = parent_idx {
        crate::object::js_object_set_prototype_of(root_get(ctor_idx), root_get(parent_idx));
    }
    let length = interp::expected_length(&function.params);
    let ctor_ptr = crate::value::js_nanbox_get_pointer(root_get(ctor_idx));
    crate::object::set_bound_native_closure_metadata(
        ctor_ptr as *mut crate::closure::ClosureHeader,
        name.unwrap_or(inferred),
        length,
    );
    let key = bridge::make_string("prototype");
    bridge::define_own_data(root_get(ctor_idx), key, root_get(proto_idx), false);
    let key = bridge::make_string("constructor");
    bridge::define_own_data(root_get(proto_idx), key, root_get(ctor_idx), true);

    for (index, member) in class.body.iter().enumerate() {
        define_member(ctx, member, index, &scopes);
    }
    if let Some(name) = name {
        env::define(root_get(class_env_idx), name, root_get(ctor_idx));
    }
    if class.body.iter().any(is_static_private) {
        brand_element(info.private_id, true).set(root_get(ctor_idx), root_get(class_env_idx));
    }
    run_static_initializers(ctx, class, &scopes);

    let result = root_get(ctor_idx);
    roots_truncate(base);
    result
}

fn is_static_private(member: &ast::ClassMember) -> bool {
    match member {
        ast::ClassMember::PrivateProp(prop) => prop.is_static,
        ast::ClassMember::PrivateMethod(method) => method.is_static,
        _ => false,
    }
}

fn declare_private_names(class: &ast::Class, info: &ClassInfo, name: &str, env_idx: usize) {
    let mut any = false;
    for (index, member) in class.body.iter().enumerate() {
        let (key, kind, is_static) = match member {
            ast::ClassMember::PrivateProp(prop) => (&prop.key, PrivateKind::Field, prop.is_static),
            ast::ClassMember::PrivateMethod(method) => (
                &method.key,
                match method.kind {
                    ast::MethodKind::Method => PrivateKind::Method,
                    _ => PrivateKind::Accessor,
                },
                method.is_static,
            ),
            _ => continue,
        };
        any = true;
        env::define(
            root_get(env_idx),
            &scope_name(key),
            PrivateMember::encode(kind, is_static, index),
        );
    }
    if any {
        let id = bridge::make_number(info.private_id as f64);
        env::define(root_get(env_idx), PRIVATE_ID_KEY, id);
        let name = bridge::make_string(name);
        env::define(root_get(env_idx), CLASS_NAME_KEY, name);
    }
}

/// Evaluate `extends <heritage>`: the rooted parent constructor (absent for
/// `null`) and the rooted parent prototype.
fn eval_heritage(
    ctx: &Ctx,
    heritage: &ast::Expr,
    env_idx: usize,
) -> (Option<usize>, Option<usize>) {
    let parent = eval_expr(ctx, heritage, env_idx);
    if parent.to_bits() == crate::value::TAG_NULL {
        return (None, Some(root_push(parent)));
    }
    if !crate::object::property_ops::is_constructor_function(parent) {
        bridge::throw_type_error(&format!(
            "Class extends value {} is not a constructor or null",
            crate::object::property_ops::value_display_string(parent)
        ));
    }
    let parent_idx = root_push(parent);
    let proto = bridge::get_member(root_get(parent_idx), "prototype");
    if proto.to_bits() != crate::value::TAG_NULL
        && !crate::object::constructor_return_overrides_this(proto)
    {
        bridge::throw_type_error(&format!(
            "Class extends value does not have valid prototype property {}",
            crate::object::property_ops::value_display_string(proto)
        ));
    }
    (Some(parent_idx), Some(root_push(proto)))
}

/// Evaluate a member's key and define its method or accessor. Fields and
/// static blocks run later.
fn define_member(ctx: &Ctx, member: &ast::ClassMember, index: usize, scopes: &ClassScopes) {
    let base = roots_len();
    match member {
        ast::ClassMember::Constructor(_)
        | ast::ClassMember::Empty(_)
        | ast::ClassMember::PrivateProp(_)
        | ast::ClassMember::StaticBlock(_) => {}
        ast::ClassMember::ClassProp(prop) => {
            if let ast::PropName::Computed(_) = &prop.key {
                let key = eval_property_key(ctx, &prop.key, scopes.class_env_idx);
                env::define(root_get(scopes.class_env_idx), &computed_slot(index), key);
            }
        }
        ast::ClassMember::Method(method) => {
            let key_idx = root_push(eval_property_key(ctx, &method.key, scopes.class_env_idx));
            if method.is_static {
                refuse_static_prototype(root_get(key_idx));
            }
            let (target_idx, env_idx) = if method.is_static {
                (scopes.ctor_idx, scopes.static_env_idx)
            } else {
                (scopes.proto_idx, scopes.instance_env_idx)
            };
            define_method(
                ctx,
                (target_idx, key_idx),
                &method.function,
                method.kind,
                false,
                env_idx,
            );
        }
        ast::ClassMember::PrivateMethod(method) => {
            let (role, prefix) = method_role(method.kind);
            let name = scope_name(&method.key);
            let env_idx = if method.is_static {
                scopes.static_env_idx
            } else {
                scopes.instance_env_idx
            };
            let function =
                method_function(ctx, &method.function, &format!("{prefix}{name}"), env_idx);
            env::define(
                root_get(scopes.class_env_idx),
                &format!("{name} {role}"),
                function,
            );
        }
        ast::ClassMember::TsIndexSignature(_) => {
            throw_unsupported("TypeScript index signature in class body")
        }
        ast::ClassMember::AutoAccessor(_) => throw_unsupported("auto-accessor class member"),
    }
    roots_truncate(base);
}

fn refuse_static_prototype(key: f64) {
    if bridge::read_string(key).as_deref() == Some("prototype") {
        bridge::throw_type_error("Classes may not have a static property named 'prototype'");
    }
}

/// Which function of a private member a method node is, and its name's prefix.
fn method_role(kind: ast::MethodKind) -> (&'static str, &'static str) {
    match kind {
        ast::MethodKind::Method => ("fn", ""),
        ast::MethodKind::Getter => ("get", "get "),
        ast::MethodKind::Setter => ("set", "set "),
    }
}

fn method_function(ctx: &Ctx, function: &ast::Function, name: &str, env_idx: usize) -> f64 {
    let method = interp::make_function(ctx, function, FnKind::Method, env_idx);
    let method_idx = root_push(method);
    let closure = crate::value::js_nanbox_get_pointer(root_get(method_idx));
    crate::object::set_bound_native_closure_metadata(
        closure as *mut crate::closure::ClosureHeader,
        name,
        interp::expected_length_of(function),
    );
    let closure = crate::value::js_nanbox_get_pointer(root_get(method_idx));
    crate::object::set_builtin_closure_non_constructable(closure as usize);
    let method = root_get(method_idx);
    roots_truncate(method_idx);
    method
}

/// Define the method or accessor `function` under the key at `key_idx` of
/// the object at `target_idx`.
pub(super) fn define_method(
    ctx: &Ctx,
    (target_idx, key_idx): (usize, usize),
    function: &ast::Function,
    kind: ast::MethodKind,
    enumerable: bool,
    env_idx: usize,
) {
    let (role, prefix) = method_role(kind);
    let name = format!("{prefix}{}", property_name_text(root_get(key_idx)));
    let method = method_function(ctx, function, &name, env_idx);
    if kind == ast::MethodKind::Method {
        let method_idx = root_push(method);
        if enumerable {
            crate::object::property_ops::create_data_property(
                root_get(target_idx),
                root_get(key_idx),
                root_get(method_idx),
            );
        } else {
            bridge::define_own_data(
                root_get(target_idx),
                root_get(key_idx),
                root_get(method_idx),
                true,
            );
        }
        roots_truncate(method_idx);
    } else {
        bridge::define_accessor(target_idx, key_idx, role, method, enumerable);
    }
}

/// ToPropertyKey of a member name.
pub(super) fn eval_property_key(ctx: &Ctx, key: &ast::PropName, env_idx: usize) -> f64 {
    match (key, static_key(key)) {
        (_, Some(name)) => bridge::make_string(&name),
        (ast::PropName::Computed(key), None) => {
            let key = eval_expr(ctx, &key.expr, env_idx);
            // SAFETY: a live value.
            unsafe { crate::object::js_to_property_key(key) }
        }
        _ => unreachable!("only a computed key has no static text"),
    }
}

/// Run the static fields and blocks in their order, with the class as `this`.
fn run_static_initializers(ctx: &Ctx, class: &ast::Class, scopes: &ClassScopes) {
    for (index, member) in class.body.iter().enumerate() {
        let base = roots_len();
        let scope = || {
            let env_idx = root_push(env::env_new(root_get(scopes.static_env_idx)));
            define_new_target(root_get(env_idx), bridge::undefined());
            env_idx
        };
        let static_ctx = |env_idx| Ctx {
            this_idx: scopes.ctor_idx,
            ret_idx: root_push(bridge::undefined()),
            variable_env_idx: env_idx,
            ..*ctx
        };
        let (key, value) = match member {
            ast::ClassMember::StaticBlock(block) => {
                let env_idx = scope();
                interp::exec_static_block(&static_ctx(env_idx), &block.body.stmts, env_idx);
                roots_truncate(base);
                continue;
            }
            ast::ClassMember::ClassProp(prop) if prop.is_static => {
                (FieldKey::of(&prop.key, index), &prop.value)
            }
            ast::ClassMember::PrivateProp(prop) if prop.is_static => {
                (FieldKey::Private(scope_name(&prop.key)), &prop.value)
            }
            _ => continue,
        };
        let env_idx = scope();
        if let FieldKey::Computed(slot) = &key {
            let key = env::lookup_internal(root_get(env_idx), slot);
            refuse_static_prototype(key.expect("an evaluated key"));
        }
        define_field(&static_ctx(env_idx), &key, value.as_deref(), env_idx);
        roots_truncate(base);
    }
}
