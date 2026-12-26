// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
mod helpers;
#[cfg(test)]
mod helpers_tests;
mod style_text;
#[cfg(test)]
mod tests;
pub mod text_decoder;
pub mod text_decoder_stream;
pub mod text_encoder;
pub mod text_encoder_stream;

use llrt_logging::{build_formatted_string, format_plain, FormatOptions};
use llrt_utils::{
    class::CUSTOM_INSPECT_SYMBOL_DESCRIPTION,
    module::{export_default, ModuleInfo},
    object::ObjectExt,
    primordials::{BasePrimordials, Primordial},
};
use rquickjs::{
    function::{Func, Opt, Rest},
    module::{Declarations, Exports, ModuleDef},
    Class, Ctx, Function, Object, Result, Symbol, Value,
};
use style_text::style_text;
use text_decoder::TextDecoder;
use text_decoder_stream::TextDecoderStream;
use text_encoder::TextEncoder;
use text_encoder_stream::TextEncoderStream;

fn inherits<'js>(ctor: Function<'js>, super_ctor: Function<'js>) -> Result<()> {
    let super_proto: Object<'js> = super_ctor.get("prototype")?;
    let proto: Object<'js> = ctor.get("prototype")?;
    proto.set_prototype(Some(&super_proto))?;
    ctor.set("super_", super_ctor)?;
    Ok(())
}

fn inspect<'js>(ctx: Ctx<'js>, value: Value<'js>, options: Opt<Object<'js>>) -> Result<String> {
    let colors = options
        .0
        .and_then(|opts| opts.get_optional("colors").ok().flatten())
        .unwrap_or(false);

    let mut result = String::new();
    let mut format_options = FormatOptions::new(&ctx, colors, true)?;
    build_formatted_string(&mut result, &ctx, Rest(vec![value]), &mut format_options)?;
    Ok(result)
}

pub struct UtilModule;

impl ModuleDef for UtilModule {
    fn declare(declare: &Declarations) -> Result<()> {
        declare.declare(stringify!(TextDecoder))?;
        declare.declare(stringify!(TextDecoderStream))?;
        declare.declare(stringify!(TextEncoder))?;
        declare.declare(stringify!(TextEncoderStream))?;
        declare.declare(stringify!(format))?;
        declare.declare(stringify!(inherits))?;
        declare.declare(stringify!(styleText))?;
        declare.declare(stringify!(inspect))?;
        declare.declare(stringify!(promisify))?;
        declare.declare(stringify!(callbackify))?;
        declare.declare(stringify!(deprecate))?;
        declare.declare("default")?;
        Ok(())
    }

    fn evaluate<'js>(ctx: &Ctx<'js>, exports: &Exports<'js>) -> Result<()> {
        export_default(ctx, exports, |default| {
            let globals = ctx.globals();

            let encoder: Function = globals.get(stringify!(TextEncoder))?;
            let decoder: Function = globals.get(stringify!(TextDecoder))?;
            let encoder_stream: Function = globals.get(stringify!(TextEncoderStream))?;
            let decoder_stream: Function = globals.get(stringify!(TextDecoderStream))?;

            default.set(stringify!(TextEncoder), encoder)?;
            default.set(stringify!(TextDecoder), decoder)?;
            default.set(stringify!(TextEncoderStream), encoder_stream)?;
            default.set(stringify!(TextDecoderStream), decoder_stream)?;
            default.set(
                "format",
                Func::from(|ctx, args| format_plain(ctx, true, args)),
            )?;
            default.set("inherits", Func::from(inherits))?;
            default.set("styleText", Func::from(style_text))?;

            let inspect_fn = Function::new(ctx.clone(), inspect)?.with_name("inspect")?;
            let inspect_custom =
                Symbol::new_global(ctx.clone(), CUSTOM_INSPECT_SYMBOL_DESCRIPTION)?;
            inspect_fn.set("custom", inspect_custom)?;
            default.set("inspect", inspect_fn)?;

            let promisify_fn =
                Function::new(ctx.clone(), helpers::promisify)?.with_name("promisify")?;
            let promisify_custom =
                Symbol::new_global(ctx.clone(), helpers::PROMISIFY_CUSTOM_SYMBOL_DESCRIPTION)?;
            promisify_fn.set("custom", promisify_custom)?;
            default.set("promisify", promisify_fn)?;
            default.set(
                "callbackify",
                Function::new(ctx.clone(), helpers::callbackify)?.with_name("callbackify")?,
            )?;
            default.set(
                "deprecate",
                Function::new(ctx.clone(), helpers::deprecate)?.with_name("deprecate")?,
            )?;

            Ok(())
        })
    }
}

impl From<UtilModule> for ModuleInfo<UtilModule> {
    fn from(val: UtilModule) -> Self {
        ModuleInfo {
            name: "util",
            module: val,
        }
    }
}

pub fn init(ctx: &Ctx<'_>) -> Result<()> {
    let globals = ctx.globals();

    Class::<TextEncoder>::define(&globals)?;
    Class::<TextDecoder>::define(&globals)?;
    Class::<TextEncoderStream>::define(&globals)?;
    Class::<TextDecoderStream>::define(&globals)?;

    BasePrimordials::init(ctx)?;
    helpers::UtilPrimordials::init(ctx)?;

    Ok(())
}
