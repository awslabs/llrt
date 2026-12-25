// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use std::cell::Cell;

use rquickjs::{
    class::{ClassKind, JsCell, JsClass, Readable, Trace, Tracer},
    function::{Args, Constructor, Opt, Params},
    Class, Ctx, Exception, FromJs, Function, JsLifetime, Null, Object, Result, Symbol, Value,
};

pub const PROMISIFY_CUSTOM_SYMBOL_DESCRIPTION: &str = "nodejs.util.promisify.custom";

/// Callable wrapper used by promisify, callbackify and deprecate.
///
/// The captured JS values live in a traced class instead of a Rust closure so
/// the GC can see them and collect cycles through the wrapper.
enum Wrapper<'js> {
    Promisified {
        original: Function<'js>,
    },
    PromisifyCallback {
        resolve: Function<'js>,
        reject: Function<'js>,
    },
    Callbackified {
        original: Function<'js>,
    },
    CallbackifyResolve {
        cb: Function<'js>,
    },
    CallbackifyReject {
        cb: Function<'js>,
    },
    Deprecated {
        original: Function<'js>,
        msg: Value<'js>,
        code: Value<'js>,
        warned: Cell<bool>,
    },
}

unsafe impl<'js> JsLifetime<'js> for Wrapper<'js> {
    type Changed<'to> = Wrapper<'to>;
}

impl<'js> Trace<'js> for Wrapper<'js> {
    fn trace<'a>(&self, tracer: Tracer<'a, 'js>) {
        match self {
            Wrapper::Promisified { original }
            | Wrapper::Callbackified { original }
            | Wrapper::CallbackifyResolve { cb: original }
            | Wrapper::CallbackifyReject { cb: original } => original.trace(tracer),
            Wrapper::PromisifyCallback { resolve, reject } => {
                resolve.trace(tracer);
                reject.trace(tracer);
            },
            Wrapper::Deprecated {
                original,
                msg,
                code,
                ..
            } => {
                original.trace(tracer);
                msg.trace(tracer);
                code.trace(tracer);
            },
        }
    }
}

impl<'js> JsClass<'js> for Wrapper<'js> {
    const NAME: &'static str = "UtilWrapper";

    type Mutable = Readable;

    const KIND: ClassKind = ClassKind::Callable;

    fn prototype(ctx: &Ctx<'js>) -> Result<Option<Object<'js>>> {
        Ok(Some(Function::prototype(ctx.clone())))
    }

    fn constructor(_ctx: &Ctx<'js>) -> Result<Option<Constructor<'js>>> {
        Ok(None)
    }

    fn call<'a>(this: &JsCell<'js, Self>, params: Params<'a, 'js>) -> Result<Value<'js>> {
        let ctx = params.ctx().clone();
        let args: Vec<Value<'js>> = (0..params.len()).filter_map(|i| params.arg(i)).collect();
        let wrapper = this.borrow();
        match &*wrapper {
            Wrapper::Promisified { original } => {
                call_promisified(&ctx, original, params.this(), args)
            },
            Wrapper::PromisifyCallback { resolve, reject } => {
                let mut args = args.into_iter();
                let err = args.next();
                match err {
                    Some(err) if is_truthy(&err) => reject.call((err,)),
                    _ => resolve.call((args.next(),)),
                }
            },
            Wrapper::Callbackified { original } => {
                call_callbackified(&ctx, original, params.this(), args)?;
                Ok(Value::new_undefined(ctx))
            },
            Wrapper::CallbackifyResolve { cb } => {
                cb.defer((Null, args.into_iter().next()))?;
                Ok(Value::new_undefined(ctx))
            },
            Wrapper::CallbackifyReject { cb } => {
                let reason = args
                    .into_iter()
                    .next()
                    .unwrap_or_else(|| Value::new_undefined(ctx.clone()));
                cb.defer((falsy_rejection_error(&ctx, reason)?,))?;
                Ok(Value::new_undefined(ctx))
            },
            Wrapper::Deprecated {
                original,
                msg,
                code,
                warned,
            } => {
                if !warned.replace(true) {
                    emit_deprecation_warning(&ctx, msg, code)?;
                }
                if params.is_constructor() {
                    // In a constructor call `this` holds `new.target`.
                    let reflect: Object = ctx.globals().get("Reflect")?;
                    let construct: Function = reflect.get("construct")?;
                    construct.call((original.clone(), args, params.this()))
                } else {
                    apply_with_this(&ctx, original, params.this(), args)
                }
            },
        }
    }
}

fn new_wrapper<'js>(ctx: &Ctx<'js>, wrapper: Wrapper<'js>) -> Result<Function<'js>> {
    let instance = Class::instance(ctx.clone(), wrapper)?;
    Function::from_js(ctx, instance.into_inner().into_value())
}

fn type_error<'js, T>(ctx: &Ctx<'js>, msg: &str) -> Result<T> {
    Err(Exception::throw_type(ctx, msg))
}

fn define_property<'js>(
    ctx: &Ctx<'js>,
    target: &Object<'js>,
    key: Value<'js>,
    value: Value<'js>,
    writable: bool,
    configurable: bool,
) -> Result<()> {
    let object_ctor: Object = ctx.globals().get("Object")?;
    let define_property: Function = object_ctor.get("defineProperty")?;
    let descriptor = Object::new(ctx.clone())?;
    descriptor.set("value", value)?;
    descriptor.set("enumerable", false)?;
    descriptor.set("writable", writable)?;
    descriptor.set("configurable", configurable)?;
    define_property.call::<_, ()>((target.clone(), key, descriptor))
}

fn define_hidden<'js>(ctx: &Ctx<'js>, target: &Object<'js>, key: &Symbol<'js>) -> Result<()> {
    let value = target.clone().into_value();
    define_property(ctx, target, key.clone().into_value(), value, false, true)
}

fn copy_own_properties<'js>(ctx: &Ctx<'js>, target: &Object<'js>, src: &Object<'js>) -> Result<()> {
    let object_ctor: Object = ctx.globals().get("Object")?;
    let get_descriptors: Function = object_ctor.get("getOwnPropertyDescriptors")?;
    let define_properties: Function = object_ctor.get("defineProperties")?;
    let descriptors: Value = get_descriptors.call((src.clone(),))?;
    define_properties.call::<_, ()>((target.clone(), descriptors))
}

fn apply_with_this<'js>(
    ctx: &Ctx<'js>,
    func: &Function<'js>,
    this: Value<'js>,
    args: Vec<Value<'js>>,
) -> Result<Value<'js>> {
    let mut call_args = Args::new(ctx.clone(), args.len());
    call_args.this(this)?;
    call_args.push_args(args)?;
    func.call_arg(call_args)
}

fn is_truthy(value: &Value<'_>) -> bool {
    if value.is_undefined() || value.is_null() {
        return false;
    }
    if let Some(b) = value.as_bool() {
        return b;
    }
    if let Some(n) = value.as_number() {
        return n != 0.0 && !n.is_nan();
    }
    if let Some(s) = value.as_string() {
        return s.to_string().map(|s| !s.is_empty()).unwrap_or(true);
    }
    true
}

pub fn promisify<'js>(ctx: Ctx<'js>, original: Value<'js>) -> Result<Function<'js>> {
    let Some(original) = original.into_function() else {
        return type_error(&ctx, "The \"original\" argument must be of type function");
    };
    let custom_symbol = Symbol::new_global(ctx.clone(), PROMISIFY_CUSTOM_SYMBOL_DESCRIPTION)?;

    let custom: Value = original.get(custom_symbol.clone())?;
    if !custom.is_undefined() {
        let Some(custom) = custom.into_function() else {
            return type_error(
                &ctx,
                "The \"util.promisify.custom\" argument must be of type function",
            );
        };
        define_hidden(&ctx, &custom, &custom_symbol)?;
        return Ok(custom);
    }

    let promisified = new_wrapper(
        &ctx,
        Wrapper::Promisified {
            original: original.clone(),
        },
    )?;
    promisified.set_prototype(original.get_prototype().as_ref())?;
    define_hidden(&ctx, &promisified, &custom_symbol)?;
    copy_own_properties(&ctx, &promisified, &original)?;
    Ok(promisified)
}

fn call_promisified<'js>(
    ctx: &Ctx<'js>,
    original: &Function<'js>,
    this: Value<'js>,
    mut args: Vec<Value<'js>>,
) -> Result<Value<'js>> {
    let (promise, resolve, reject) = ctx.promise()?;
    let callback = new_wrapper(
        ctx,
        Wrapper::PromisifyCallback {
            resolve,
            reject: reject.clone(),
        },
    )?;
    args.push(callback.into_value());
    // Like `new Promise(executor)`, a synchronous throw rejects the promise.
    if let Err(err) = apply_with_this(ctx, original, this, args) {
        if !err.is_exception() {
            return Err(err);
        }
        reject.call::<_, ()>((ctx.catch(),))?;
    }
    Ok(promise.into_value())
}

pub fn callbackify<'js>(ctx: Ctx<'js>, original: Value<'js>) -> Result<Function<'js>> {
    let Some(original) = original.into_function() else {
        return type_error(&ctx, "The \"original\" argument must be of type function");
    };
    let name: String = original
        .get::<_, Option<String>>("name")?
        .unwrap_or_default();

    let callbackified = new_wrapper(&ctx, Wrapper::Callbackified { original })?;
    callbackified.set_name(format!("{name}Callbackified"))?;
    Ok(callbackified)
}

fn call_callbackified<'js>(
    ctx: &Ctx<'js>,
    original: &Function<'js>,
    this: Value<'js>,
    mut args: Vec<Value<'js>>,
) -> Result<()> {
    let Some(cb) = args.pop().and_then(|cb| cb.into_function()) else {
        return type_error(ctx, "The last argument must be of type function");
    };
    let result = apply_with_this(ctx, original, this, args)?;
    let then: Function = Object::from_js(ctx, result.clone())?.get("then")?;
    let on_ok = new_wrapper(ctx, Wrapper::CallbackifyResolve { cb: cb.clone() })?;
    let on_err = new_wrapper(ctx, Wrapper::CallbackifyReject { cb })?;
    apply_with_this(
        ctx,
        &then,
        result,
        vec![on_ok.into_value(), on_err.into_value()],
    )?;
    Ok(())
}

fn falsy_rejection_error<'js>(ctx: &Ctx<'js>, reason: Value<'js>) -> Result<Value<'js>> {
    if is_truthy(&reason) {
        return Ok(reason);
    }
    let error_ctor: Constructor = ctx.globals().get("Error")?;
    let err: Object = error_ctor.construct(("Promise was rejected with a falsy value",))?;
    err.set("reason", reason)?;
    err.set("code", "ERR_FALSY_VALUE_REJECTION")?;
    Ok(err.into_value())
}

fn emit_deprecation_warning<'js>(
    ctx: &Ctx<'js>,
    msg: &Value<'js>,
    code: &Value<'js>,
) -> Result<()> {
    let globals = ctx.globals();
    if let Some(process) = globals.get::<_, Option<Object>>("process")? {
        if let Some(emit) = process.get::<_, Option<Function>>("emitWarning")? {
            return emit.call((msg.clone(), "DeprecationWarning", code.clone()));
        }
    }
    let msg = msg
        .as_string()
        .map(|s| s.to_string())
        .transpose()?
        .unwrap_or_default();
    let prefix = match code.as_string() {
        Some(code) => format!("[{}] ", code.to_string()?),
        None => String::new(),
    };
    if let Some(console) = globals.get::<_, Option<Object>>("console")? {
        if let Some(error) = console.get::<_, Option<Function>>("error")? {
            error.call::<_, ()>((format!("{prefix}DeprecationWarning: {msg}"),))?;
        }
    }
    Ok(())
}

pub fn deprecate<'js>(
    ctx: Ctx<'js>,
    func: Value<'js>,
    msg: Opt<Value<'js>>,
    code: Opt<Value<'js>>,
) -> Result<Function<'js>> {
    let Some(original) = func.into_function() else {
        return type_error(&ctx, "The \"fn\" argument must be of type function");
    };
    let undefined = Value::new_undefined(ctx.clone());
    let deprecated = new_wrapper(
        &ctx,
        Wrapper::Deprecated {
            original: original.clone(),
            msg: msg.0.unwrap_or_else(|| undefined.clone()),
            code: code.0.unwrap_or(undefined),
            warned: Cell::new(false),
        },
    )?;
    deprecated.set_constructor(true);
    deprecated.set_prototype(original.as_object())?;
    let proto: Value = original.get("prototype")?;
    if !proto.is_undefined() {
        // Defined as an own property: a class `prototype` inherited through
        // the prototype chain is read-only, so a plain set would throw.
        let key = rquickjs::String::from_str(ctx.clone(), "prototype")?.into_value();
        define_property(&ctx, &deprecated, key, proto, true, false)?;
    }
    Ok(deprecated)
}
