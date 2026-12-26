// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use std::cell::Cell;

use llrt_utils::primordials::{BasePrimordials, Primordial};
use rquickjs::{
    atom::PredefinedAtom,
    class::{ClassKind, JsCell, JsClass, Readable, Trace},
    function::{Constructor, Opt, Params, Rest, This},
    object::Property,
    Class, Coerced, Ctx, Exception, FromJs, Function, JsLifetime, Null, Object, Result, Symbol,
    Value,
};

pub const PROMISIFY_CUSTOM_SYMBOL_DESCRIPTION: &str = "nodejs.util.promisify.custom";

#[derive(JsLifetime)]
pub struct UtilPrimordials<'js> {
    symbol_promisify_custom: Symbol<'js>,
    function_reflect_construct: Function<'js>,
    function_get_own_property_descriptors: Function<'js>,
    function_define_properties: Function<'js>,
}

impl<'js> Primordial<'js> for UtilPrimordials<'js> {
    fn new(ctx: &Ctx<'js>) -> Result<Self> {
        let base = BasePrimordials::get(ctx)?;
        let reflect: Object = ctx.globals().get("Reflect")?;
        Ok(Self {
            symbol_promisify_custom: Symbol::new_global(
                ctx.clone(),
                PROMISIFY_CUSTOM_SYMBOL_DESCRIPTION,
            )?,
            function_reflect_construct: reflect.get("construct")?,
            function_get_own_property_descriptors: base
                .constructor_object
                .get("getOwnPropertyDescriptors")?,
            function_define_properties: base.constructor_object.get("defineProperties")?,
        })
    }
}

/// Callable wrapper used by promisify, callbackify and deprecate. The captured
/// values live in a traced class so the GC can see them.
#[derive(Trace, JsLifetime)]
enum Wrapper<'js> {
    Promisified(Function<'js>),
    PromisifyCallback(Function<'js>, Function<'js>),
    Callbackified(Function<'js>),
    CallbackifySettle(Function<'js>, #[qjs(skip_trace)] bool),
    Deprecated(
        Function<'js>,
        #[qjs(skip_trace)] String,
        #[qjs(skip_trace)] Cell<bool>,
    ),
}

impl<'js> JsClass<'js> for Wrapper<'js> {
    const NAME: &'static str = "UtilWrapper";
    const KIND: ClassKind = ClassKind::Callable;
    type Mutable = Readable;

    fn prototype(ctx: &Ctx<'js>) -> Result<Option<Object<'js>>> {
        Ok(Some(Function::prototype(ctx.clone())))
    }

    fn constructor(_ctx: &Ctx<'js>) -> Result<Option<Constructor<'js>>> {
        Ok(None)
    }

    fn call<'a>(this: &JsCell<'js, Self>, params: Params<'a, 'js>) -> Result<Value<'js>> {
        let ctx = params.ctx().clone();
        let mut args: Vec<Value<'js>> = (0..params.len()).filter_map(|i| params.arg(i)).collect();
        let undefined = Value::new_undefined(ctx.clone());
        match &*this.borrow() {
            Wrapper::Promisified(original) => {
                let (promise, resolve, reject) = ctx.promise()?;
                let cb = new_wrapper(&ctx, Wrapper::PromisifyCallback(resolve, reject.clone()))?;
                args.push(cb.into_value());
                // Like `new Promise(executor)`, a synchronous throw rejects the promise.
                if let Err(err) = original.call::<_, ()>((This(params.this()), Rest(args))) {
                    if !err.is_exception() {
                        return Err(err);
                    }
                    reject.call::<_, ()>((ctx.catch(),))?;
                }
                Ok(promise.into_value())
            },
            Wrapper::PromisifyCallback(resolve, reject) => {
                let mut args = args.into_iter();
                match args.next() {
                    Some(err) if Coerced::<bool>::from_js(&ctx, err.clone())?.0 => {
                        reject.call((err,))
                    },
                    _ => resolve.call((args.next(),)),
                }
            },
            Wrapper::Callbackified(original) => {
                let Some(cb) = args.pop().and_then(Value::into_function) else {
                    return Err(Exception::throw_type(
                        &ctx,
                        "The last argument must be of type function",
                    ));
                };
                let result: Value = original.call((This(params.this()), Rest(args)))?;
                let then: Function = Object::from_js(&ctx, result.clone())?.get("then")?;
                let on_ok = new_wrapper(&ctx, Wrapper::CallbackifySettle(cb.clone(), false))?;
                let on_err = new_wrapper(&ctx, Wrapper::CallbackifySettle(cb, true))?;
                then.call::<_, ()>((This(result), on_ok, on_err))?;
                Ok(undefined)
            },
            Wrapper::CallbackifySettle(cb, rejected) => {
                let value = args.into_iter().next().unwrap_or(undefined.clone());
                if !rejected {
                    cb.defer((Null, value))?;
                } else if Coerced::<bool>::from_js(&ctx, value.clone())?.0 {
                    cb.defer((value,))?;
                } else {
                    let ctor = BasePrimordials::get(&ctx)?.constructor_error.clone();
                    let err: Object =
                        ctor.construct(("Promise was rejected with a falsy value",))?;
                    err.set("reason", value)?;
                    err.set("code", "ERR_FALSY_VALUE_REJECTION")?;
                    cb.defer((err,))?;
                }
                Ok(undefined)
            },
            Wrapper::Deprecated(original, warning, warned) => {
                if !warned.replace(true) {
                    let console: Object = ctx.globals().get("console")?;
                    if let Some(error) = console.get::<_, Option<Function>>("error")? {
                        error.call::<_, ()>((warning.as_str(),))?;
                    }
                }
                if params.is_constructor() {
                    // In a constructor call `this` holds `new.target`.
                    let construct = UtilPrimordials::get(&ctx)?
                        .function_reflect_construct
                        .clone();
                    construct.call((original.clone(), args, params.this()))
                } else {
                    original.call((This(params.this()), Rest(args)))
                }
            },
        }
    }
}

fn new_wrapper<'js>(ctx: &Ctx<'js>, wrapper: Wrapper<'js>) -> Result<Function<'js>> {
    let instance = Class::instance(ctx.clone(), wrapper)?;
    Function::from_js(ctx, instance.into_inner().into_value())
}

fn expect_function<'js>(ctx: &Ctx<'js>, value: Value<'js>, name: &str) -> Result<Function<'js>> {
    value.into_function().ok_or_else(|| {
        Exception::throw_type(
            ctx,
            &["The \"", name, "\" argument must be of type function"].concat(),
        )
    })
}

pub fn promisify<'js>(ctx: Ctx<'js>, original: Value<'js>) -> Result<Function<'js>> {
    let original = expect_function(&ctx, original, "original")?;
    let primordials = UtilPrimordials::get(&ctx)?;
    let symbol = primordials.symbol_promisify_custom.clone();

    let custom: Value = original.get(symbol.clone())?;
    if !custom.is_undefined() {
        let custom = expect_function(&ctx, custom, "util.promisify.custom")?;
        custom.prop(symbol, Property::from(custom.clone()).configurable())?;
        return Ok(custom);
    }

    let promisified = new_wrapper(&ctx, Wrapper::Promisified(original.clone()))?;
    promisified.set_prototype(original.get_prototype().as_ref())?;
    promisified.prop(symbol, Property::from(promisified.clone()).configurable())?;
    let descriptors: Value = primordials
        .function_get_own_property_descriptors
        .call((original,))?;
    primordials
        .function_define_properties
        .call::<_, ()>((promisified.clone(), descriptors))?;
    Ok(promisified)
}

pub fn callbackify<'js>(ctx: Ctx<'js>, original: Value<'js>) -> Result<Function<'js>> {
    let original = expect_function(&ctx, original, "original")?;
    let name: Option<String> = original.get(PredefinedAtom::Name)?;
    let callbackified = new_wrapper(&ctx, Wrapper::Callbackified(original))?;
    callbackified.set_name([name.as_deref().unwrap_or_default(), "Callbackified"].concat())?;
    Ok(callbackified)
}

pub fn deprecate<'js>(
    ctx: Ctx<'js>,
    func: Value<'js>,
    msg: Opt<Option<Coerced<String>>>,
    code: Opt<Option<String>>,
) -> Result<Function<'js>> {
    let original = expect_function(&ctx, func, "fn")?;
    let msg = msg.0.flatten().map(|m| m.0).unwrap_or_default();
    let warning = match code.0.flatten() {
        Some(code) => ["[", &code, "] DeprecationWarning: ", &msg].concat(),
        None => ["DeprecationWarning: ", &msg].concat(),
    };
    let deprecated = new_wrapper(
        &ctx,
        Wrapper::Deprecated(original.clone(), warning, Cell::new(false)),
    )?;
    deprecated.set_constructor(true);
    deprecated.set_prototype(original.as_object())?;
    if let Some(proto) = original.get::<_, Option<Object>>(PredefinedAtom::Prototype)? {
        // Own property: a class `prototype` inherited through the chain is
        // read-only, so a plain set would throw.
        deprecated.prop(PredefinedAtom::Prototype, Property::from(proto).writable())?;
    }
    Ok(deprecated)
}
