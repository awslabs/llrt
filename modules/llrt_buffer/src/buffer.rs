// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use std::{mem::MaybeUninit, slice};

use llrt_encoding::Encoder;
use llrt_utils::{
    bytes::{get_array_bytes, get_start_end_indexes, ObjectBytes},
    error_messages::{ERROR_MSG_ARRAY_BUFFER_DETACHED, ERROR_MSG_NOT_ARRAY_BUFFER},
    iterable_enum,
    primordials::Primordial,
    result::ResultExt,
    string::{get_coerced_string, get_string},
};
use memchr::memmem;
use rquickjs::{
    atom::PredefinedAtom,
    convert::Coerced,
    function::{Constructor, Opt},
    prelude::{Func, Rest, This},
    Array, ArrayBuffer, Ctx, Exception, Function, IntoJs, JsLifetime, Object, Result, TypedArray,
    Value,
};

#[derive(JsLifetime)]
pub struct BufferPrimordials<'js> {
    constructor: Constructor<'js>,
}

impl<'js> Primordial<'js> for BufferPrimordials<'js> {
    fn new(ctx: &Ctx<'js>) -> Result<Self>
    where
        Self: Sized,
    {
        let constructor: Constructor = ctx.globals().get(stringify!(Buffer))?;

        Ok(Self { constructor })
    }
}

pub struct Buffer(pub Vec<u8>);

fn resolve_view_bytes<'js>(
    ctx: &Ctx<'js>,
    array_buffer: ArrayBuffer<'js>,
    byte_length: usize,
    byte_offset: usize,
) -> Result<&'js mut [u8]> {
    let raw = array_buffer
        .as_raw()
        .ok_or(ERROR_MSG_ARRAY_BUFFER_DETACHED)
        .or_throw(ctx)?;

    if byte_offset > raw.len() || byte_length > raw.len() - byte_offset {
        return Err(Exception::throw_range(
            ctx,
            "The value of \"byteOffset\" is out of range",
        ));
    }

    // SAFETY: bounds checked above.
    Ok(unsafe {
        slice::from_raw_parts_mut(raw.cast::<u8>().as_ptr().add(byte_offset), byte_length)
    })
}

impl<'js> IntoJs<'js> for Buffer {
    fn into_js(self, ctx: &Ctx<'js>) -> Result<Value<'js>> {
        let array_buffer = ArrayBuffer::new(ctx.clone(), self.0)?;
        Self::from_array_buffer(ctx, array_buffer)
    }
}

impl<'js> Buffer {
    pub fn alloc(length: usize) -> Self {
        Self(vec![0; length])
    }

    pub fn to_string(&self, ctx: &Ctx<'js>, encoding: &str) -> Result<String> {
        Encoder::for_buffer(ctx, encoding)?
            .encode_to_string(self.0.as_ref(), true)
            .or_throw(ctx)
    }

    fn from_array_buffer(ctx: &Ctx<'js>, buffer: ArrayBuffer<'js>) -> Result<Value<'js>> {
        BufferPrimordials::get(ctx)?
            .constructor
            .construct((buffer,))
    }

    fn from_array_buffer_offset_length(
        ctx: &Ctx<'js>,
        array_buffer: ArrayBuffer<'js>,
        offset: usize,
        length: usize,
    ) -> Result<Value<'js>> {
        BufferPrimordials::get(ctx)?
            .constructor
            .construct((array_buffer, offset, length))
    }

    fn from_encoding(
        ctx: &Ctx<'js>,
        mut bytes: Vec<u8>,
        encoding: Option<String>,
    ) -> Result<Value<'js>> {
        if let Some(encoding) = encoding {
            let encoder = Encoder::for_buffer(ctx, &encoding)?;
            bytes = encoder.decode(bytes).or_throw(ctx)?;
        }
        Buffer(bytes).into_js(ctx)
    }

    fn from_string_encoding(
        ctx: &Ctx<'js>,
        string: String,
        encoding: Option<String>,
    ) -> Result<Value<'js>> {
        let bytes = if let Some(encoding) = encoding {
            let encoder = Encoder::for_buffer(ctx, &encoding)?;
            encoder.decode_from_string(string).or_throw(ctx)?
        } else {
            string.into_bytes()
        };
        Buffer(bytes).into_js(ctx)
    }
}

// Static Methods
fn alloc<'js>(
    ctx: Ctx<'js>,
    length: usize,
    fill: Opt<Value<'js>>,
    encoding: Opt<String>,
) -> Result<Value<'js>> {
    if let Some(value) = fill.0 {
        if let Some(value) = value.as_string() {
            let string = value.to_string()?;

            if let Some(encoding) = encoding.0 {
                let encoder = Encoder::for_buffer(&ctx, &encoding)?;
                let bytes = encoder.decode_from_string(string).or_throw(&ctx)?;
                return alloc_byte_ref(&ctx, &bytes, length);
            }

            let byte_ref = string.as_bytes();

            return alloc_byte_ref(&ctx, byte_ref, length);
        }
        if let Some(value) = value.as_int() {
            let bytes = vec![value as u8; length];
            return Buffer(bytes).into_js(&ctx);
        }
        if let Some(obj) = value.as_object() {
            if let Some(ob) = ObjectBytes::from_array_buffer(obj)? {
                let bytes = ob.as_bytes(&ctx)?;
                return alloc_byte_ref(&ctx, bytes, length);
            }
        }
    }

    Buffer(vec![0; length]).into_js(&ctx)
}

fn alloc_byte_ref<'js>(ctx: &Ctx<'js>, byte_ref: &[u8], length: usize) -> Result<Value<'js>> {
    let mut bytes = vec![0; length];
    let byte_ref_length = byte_ref.len();
    for i in 0..length {
        bytes[i] = byte_ref[i % byte_ref_length];
    }
    Buffer(bytes).into_js(ctx)
}

fn alloc_unsafe(ctx: Ctx<'_>, size: usize) -> Result<Value<'_>> {
    let mut bytes: Vec<MaybeUninit<u8>> = Vec::with_capacity(size);
    unsafe {
        bytes.set_len(size);
    }

    Buffer(maybeuninit_to_u8(bytes)).into_js(&ctx)
}

fn maybeuninit_to_u8(vec: Vec<MaybeUninit<u8>>) -> Vec<u8> {
    let len = vec.len();
    let capacity = vec.capacity();
    let ptr = vec.as_ptr() as *mut u8;

    std::mem::forget(vec);

    // This conversion is safe because MaybeUninit has the same memory layout as u8, meaning the underlying bytes are identical.
    // Since Vec<MaybeUninit> and Vec share the same memory representation, a simple reinterpretation of the pointer is valid.
    // Additionally, Vec::from_raw_parts correctly reconstructs the vector using the original length and capacity, ensuring that memory ownership remains consistent.
    // The call to std::mem::forget(vec) prevents the original Vec<MaybeUninit> from being dropped, avoiding double frees or memory corruption.
    // However, this conversion is only safe if all elements of MaybeUninit are properly initialized.
    // If any uninitialized values exist, reading them as u8 would lead to undefined behavior.
    unsafe { Vec::from_raw_parts(ptr, len, capacity) }
}

fn alloc_unsafe_slow(ctx: Ctx<'_>, size: usize) -> Result<Value<'_>> {
    let layout = std::alloc::Layout::array::<u8>(size).or_throw(&ctx)?;

    let bytes = unsafe {
        let ptr = std::alloc::alloc(layout);
        if ptr.is_null() {
            return Err(Exception::throw_internal(&ctx, "Memory allocation failed"));
        }
        Vec::from_raw_parts(ptr, size, size)
    };
    Buffer(bytes).into_js(&ctx)
}

fn byte_length<'js>(ctx: Ctx<'js>, value: Value<'js>, encoding: Opt<String>) -> Result<usize> {
    //slow path
    if let Some(encoding) = encoding.0 {
        let encoder = Encoder::for_buffer(&ctx, &encoding)?;
        let a = ObjectBytes::from(&ctx, &value)?;
        let bytes = a.as_bytes(&ctx)?;
        return Ok(encoder.decode(bytes).or_throw(&ctx)?.len());
    }
    //fast path
    if let Some(val) = value.as_string() {
        return Ok(val.to_string()?.len());
    }

    if value.is_array() {
        let array = value.as_array().unwrap();

        for val in array.iter::<u8>() {
            val.or_throw_msg(&ctx, "array value is not u8")?;
        }

        return Ok(array.len());
    }

    if let Some(obj) = value.as_object() {
        if let Some(ob) = ObjectBytes::from_array_buffer(obj)? {
            return Ok(ob.as_bytes(&ctx)?.len());
        }
    }

    Err(Exception::throw_message(
        &ctx,
        "value must be typed DataView, Buffer, ArrayBuffer, Uint8Array or string",
    ))
}

fn concat<'js>(ctx: Ctx<'js>, list: Array<'js>, max_length: Opt<usize>) -> Result<Value<'js>> {
    let mut bytes = Vec::new();
    let mut total_length = 0;
    let mut length;
    for value in list.iter::<Object>() {
        let typed_array = TypedArray::<u8>::from_object(value?)?;
        let bytes_ref: &[u8] = unsafe { typed_array.as_slice() };

        length = bytes_ref.len();

        if length == 0 {
            continue;
        }

        if let Some(max_length) = max_length.0 {
            total_length += length;
            if total_length > max_length {
                let diff = max_length - (total_length - length);
                bytes.extend_from_slice(&bytes_ref[0..diff]);
                break;
            }
        }
        bytes.extend_from_slice(bytes_ref);
    }

    if let Some(max_length) = max_length.0 {
        // Node pads with zero bytes when totalLength exceeds the actual
        // combined length of the list entries.
        bytes.resize(max_length, 0);
    }

    Buffer(bytes).into_js(&ctx)
}

fn from<'js>(
    ctx: Ctx<'js>,
    value: Value<'js>,
    offset_or_encoding: Opt<Value<'js>>,
    length: Opt<usize>,
) -> Result<Value<'js>> {
    let mut encoding: Option<String> = None;
    let mut offset = 0;

    if let Some(offset_or_encoding) = offset_or_encoding.0 {
        if offset_or_encoding.is_string() {
            encoding = Some(offset_or_encoding.get()?);
        } else if offset_or_encoding.is_number() {
            offset = offset_or_encoding.get()?;
        }
    }

    // WARN: This is currently bugged for strings that can't be converted to utf8
    // See https://github.com/quickjs-ng/quickjs/issues/992
    if let Some(string) = get_string(&value)? {
        return Buffer::from_string_encoding(&ctx, string, encoding)?.into_js(&ctx);
    }
    if let Some(bytes) = get_array_bytes(&value, offset, length.0)? {
        return Buffer::from_encoding(&ctx, bytes, encoding)?.into_js(&ctx);
    }

    if let Some(obj) = value.as_object() {
        if let Some(ab_bytes) = ObjectBytes::from_array_buffer(obj)? {
            let bytes = ab_bytes.as_bytes(&ctx)?;
            let (start, end) = get_start_end_indexes(bytes.len(), length.0, offset);

            //buffers from buffer should be copied
            if obj
                .get::<_, Option<String>>(PredefinedAtom::Meta)?
                .as_deref()
                == Some(stringify!(Buffer))
                || encoding.is_some()
            {
                let bytes = bytes.into();
                return Buffer::from_encoding(&ctx, bytes, encoding)?.into_js(&ctx);
            } else {
                let (array_buffer, _, source_offset) = ab_bytes.get_array_buffer()?.unwrap(); //we know it's an array buffer
                return Buffer::from_array_buffer_offset_length(
                    &ctx,
                    array_buffer,
                    start + source_offset,
                    end - start,
                );
            }
        }
    }

    if let Some(string) = get_coerced_string(&value) {
        return Buffer::from_string_encoding(&ctx, string, encoding)?.into_js(&ctx);
    }

    Err(Exception::throw_message(
        &ctx,
        "value must be typed DataView, Buffer, ArrayBuffer, Uint8Array or interpretable as string",
    ))
}

fn is_buffer<'js>(ctx: Ctx<'js>, value: Value<'js>) -> Result<bool> {
    if let Some(object) = value.as_object() {
        let constructor = BufferPrimordials::get(&ctx)?;
        return Ok(object.is_instance_of(&constructor.constructor));
    }

    Ok(false)
}

fn is_encoding(value: Value) -> Result<bool> {
    if let Some(js_string) = value.as_string() {
        let std_string = js_string.to_string()?;
        return Ok(Encoder::try_for_buffer(&std_string).is_some());
    }

    Ok(false)
}

// Prototype Methods
fn copy<'js>(
    this: This<Object<'js>>,
    ctx: Ctx<'js>,
    target: ObjectBytes<'js>,
    args: Rest<usize>,
) -> Result<usize> {
    let mut args_iter = args.0.into_iter();
    let target_start = args_iter.next().unwrap_or_default();
    let source_start = args_iter.next().unwrap_or_default();
    let source_end = args_iter.next().unwrap_or_else(|| this.0.len());

    let source_bytes = ObjectBytes::from(&ctx, this.0.as_inner())?;
    let source_bytes = source_bytes.as_bytes(&ctx)?;

    if source_start > source_bytes.len() {
        return Err(Exception::throw_range(
            &ctx,
            "The value of \"sourceStart\" is out of range",
        ));
    }

    // sourceEnd is clamped (not an error), unlike sourceStart above.
    let source_end = source_end.min(source_bytes.len());

    let mut copyable_length = 0;

    if source_start >= source_end {
        return Ok(copyable_length);
    }

    if let Some((array_buffer, target_byte_length, target_byte_offset)) =
        target.get_array_buffer()?
    {
        let target_bytes =
            resolve_view_bytes(&ctx, array_buffer, target_byte_length, target_byte_offset)?;

        if target_start <= target_bytes.len() {
            copyable_length = (source_end - source_start).min(target_bytes.len() - target_start);

            target_bytes[target_start..target_start + copyable_length]
                .copy_from_slice(&source_bytes[source_start..source_start + copyable_length]);
        }
    }

    Ok(copyable_length)
}

fn subarray<'js>(
    this: This<Object<'js>>,
    ctx: Ctx<'js>,
    start: Opt<isize>,
    end: Opt<isize>,
) -> Result<Value<'js>> {
    let view = TypedArray::<u8>::from_object(this.0.clone())?;

    let array_buffer = view.arraybuffer()?;
    let view_offset = this.0.get::<_, isize>("byteOffset")?;
    let view_length = this.0.get::<_, isize>("byteLength")?;

    let start_index = start.map_or(0, |s| {
        if s < 0 {
            (view_length + s).max(0)
        } else {
            s.min(view_length)
        }
    });

    let end_index = end.map_or(view_length, |e| {
        if e < 0 {
            (view_length + e).max(0)
        } else {
            e.min(view_length)
        }
    });

    let length = (end_index - start_index).max(0) as usize;
    let new_offset = (view_offset + start_index).max(0) as usize;

    Buffer::from_array_buffer_offset_length(&ctx, array_buffer, new_offset, length)
}

fn to_string(
    this: This<Object<'_>>,
    ctx: Ctx,
    encoding: Opt<String>,
    start: Opt<i32>,
    end: Opt<i32>,
) -> Result<String> {
    let typed_array = TypedArray::<u8>::from_object(this.0)?;
    let bytes: &[u8] = unsafe { typed_array.as_slice() };

    let start = start
        .0
        .map(|s| s.max(0) as usize)
        .unwrap_or(0)
        .min(bytes.len());
    let end = end
        .0
        .map(|e| e.max(0) as usize)
        .unwrap_or(bytes.len())
        .min(bytes.len());
    let bytes = &bytes[start..end];

    let encoder = Encoder::for_buffer_optional(&ctx, encoding.as_deref())?;
    encoder.encode_to_string(bytes, true).or_throw(&ctx)
}

fn write<'js>(
    this: This<Object<'js>>,
    ctx: Ctx<'js>,
    string: String,
    args: Rest<Value<'js>>,
) -> Result<usize> {
    let (offset, length, encoding) = get_write_parameters(&ctx, &args, this.0.len())?;

    let target = ObjectBytes::from(&ctx, this.0.as_inner())?;

    let mut writable_length = 0;

    if let Some((array_buffer, target_byte_length, target_byte_offset)) =
        target.get_array_buffer()?
    {
        let target_bytes =
            resolve_view_bytes(&ctx, array_buffer, target_byte_length, target_byte_offset)?;

        let encoder = Encoder::for_buffer(&ctx, &encoding)?;

        if encoder.as_label() == "utf-8" {
            let (source_slice, valid_length) = safe_byte_slice(&string, length.min(string.len()));
            writable_length = valid_length;
            target_bytes[offset..offset + writable_length].copy_from_slice(source_slice);
        } else {
            let decode_bytes = encoder.decode_from_string(string).or_throw(&ctx)?;
            writable_length = length.min(decode_bytes.len());
            target_bytes[offset..offset + writable_length]
                .copy_from_slice(&decode_bytes[..writable_length]);
        };
    }

    Ok(writable_length)
}

fn fill<'js>(
    this: This<Object<'js>>,
    ctx: Ctx<'js>,
    value: Opt<Value<'js>>,
    offset: Opt<Value<'js>>,
    end: Opt<Value<'js>>,
    encoding: Opt<String>,
) -> Result<Object<'js>> {
    let target = ObjectBytes::from(&ctx, this.0.as_inner())?;
    let Some((array_buffer, len, byte_offset)) = target.get_array_buffer()? else {
        return Ok(this.0);
    };

    let mut encoding = encoding.0;
    let value_is_string = value.0.as_ref().is_some_and(|value| value.is_string());

    // Node allows the encoding in place of the offset or the end, but only when
    // the value being filled with is a string.
    let (offset, end) = if value_is_string {
        if let Some(label) = offset.0.as_ref().and_then(|value| value.as_string()) {
            encoding = Some(label.to_string()?);
            (None, end.0.as_ref())
        } else if let Some(label) = end.0.as_ref().and_then(|value| value.as_string()) {
            encoding = Some(label.to_string()?);
            (offset.0.as_ref(), None)
        } else {
            (offset.0.as_ref(), end.0.as_ref())
        }
    } else {
        (offset.0.as_ref(), end.0.as_ref())
    };

    let start = fill_bound(&ctx, offset, 0, None, "offset")?;
    let stop = fill_bound(&ctx, end, len, Some(len), "end")?;

    let pattern = fill_pattern(&ctx, value.0.as_ref(), encoding.as_deref())?;

    let start = start.min(len);
    let stop = stop.min(len);

    if stop > start {
        let bytes = resolve_view_bytes(&ctx, array_buffer, len, byte_offset)?;
        if pattern.is_empty() {
            bytes[start..stop].fill(0);
        } else {
            for (index, slot) in bytes[start..stop].iter_mut().enumerate() {
                *slot = pattern[index % pattern.len()];
            }
        }
    }

    Ok(this.0)
}

fn fill_bound(
    ctx: &Ctx<'_>,
    value: Option<&Value<'_>>,
    default: usize,
    max: Option<usize>,
    name: &str,
) -> Result<usize> {
    let Some(value) = value else {
        return Ok(default);
    };

    if value.is_undefined() || value.is_null() {
        return Ok(default);
    }

    let Some(number) = value.as_number() else {
        return Err(Exception::throw_type(
            ctx,
            &["The value of \"", name, "\" is invalid"].concat(),
        ));
    };

    if !number.is_finite() || number.fract() != 0.0 {
        return Err(Exception::throw_range(
            ctx,
            &[
                "The value of \"",
                name,
                "\" is out of range. It must be an integer",
            ]
            .concat(),
        ));
    }

    if number < 0.0 {
        return Err(Exception::throw_range(
            ctx,
            &[
                "The value of \"",
                name,
                "\" is out of range. It must be >= 0",
            ]
            .concat(),
        ));
    }

    let number = number as usize;

    if let Some(max) = max {
        if number > max {
            let mut max_buffer = itoa::Buffer::new();
            return Err(Exception::throw_range(
                ctx,
                &[
                    "The value of \"",
                    name,
                    "\" is out of range. It must be >= 0 && <= ",
                    max_buffer.format(max),
                ]
                .concat(),
            ));
        }
    }

    Ok(number.min(max.unwrap_or(usize::MAX)))
}

fn fill_pattern<'js>(
    ctx: &Ctx<'js>,
    value: Option<&Value<'js>>,
    encoding: Option<&str>,
) -> Result<Vec<u8>> {
    let Some(value) = value else {
        return Ok(vec![0]);
    };

    if let Some(string) = value.as_string() {
        let string = string.to_string()?;
        return Ok(match encoding {
            Some(encoding) => Encoder::for_buffer(ctx, encoding)?
                .decode_from_string(string)
                .or_throw(ctx)?,
            None => string.into_bytes(),
        });
    }

    if let Some(object) = value.as_object() {
        let bytes = ObjectBytes::from(ctx, object.as_inner())?;
        if let Some((array_buffer, byte_length, byte_offset)) = bytes.get_array_buffer()? {
            let view = resolve_view_bytes(ctx, array_buffer, byte_length, byte_offset)?;
            if view.is_empty() {
                return Err(Exception::throw_type(
                    ctx,
                    "The argument 'value' is invalid",
                ));
            }
            return Ok(view.to_vec());
        }
    }

    // Everything else is coerced to a number the way Node does it, so fill(),
    // fill(null) and fill(true) fill with 0, 0 and 1 rather than throwing.
    let number = value.get::<Coerced<f64>>()?;
    Ok(vec![(number.0 as i64 & 0xff) as u8])
}

fn get_write_parameters<'js>(
    ctx: &Ctx<'js>,
    args: &Rest<Value<'js>>,
    len: usize,
) -> Result<(usize, usize, String)> {
    let mut offset = 0;
    let mut length = len;
    let mut encoding = "utf8".to_owned();

    if let Some(v1) = args.0.first() {
        if let Some(s) = v1.as_string() {
            return Ok((0, len, s.to_string()?));
        }
        offset = v1.as_int().unwrap_or(0) as usize;
        if offset > len {
            return Err(Exception::throw_range(
                ctx,
                "The value of \"offset\" is out of range",
            ));
        }
        length = len - offset;
    }

    if let Some(v2) = args.0.get(1) {
        if let Some(s) = v2.as_string() {
            return Ok((offset, len - offset, s.to_string()?));
        }
        length = v2
            .as_int()
            .map_or(len - offset, |l| (l as usize).min(len - offset));
    }

    if let Some(v3) = args.0.get(2) {
        if let Some(s) = v3.as_string() {
            encoding = s.to_string()?;
        }
    }

    Ok((offset, length, encoding))
}

fn safe_byte_slice(s: &str, end: usize) -> (&[u8], usize) {
    let bytes = s.as_bytes();

    if bytes.len() <= end {
        return (bytes, bytes.len());
    }

    let valid_end = s
        .char_indices()
        .map(|(i, _)| i)
        .rfind(|&i| i <= end)
        .unwrap_or(0);

    (&bytes[0..valid_end], valid_end)
}

#[derive(Clone, Copy)]
pub enum Endian {
    Little,
    Big,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NumberKind {
    Int8,
    UInt8,
    Int16,
    UInt16,
    Int32,
    UInt32,
    Float32,
    Float64,
    BigInt,
    BigUInt,
}

impl NumberKind {
    pub fn bits(&self) -> u8 {
        match self {
            NumberKind::Int8 => 8,
            NumberKind::UInt8 => 8,
            NumberKind::Int16 => 16,
            NumberKind::UInt16 => 16,
            NumberKind::Int32 => 32,
            NumberKind::UInt32 => 32,
            NumberKind::Float32 => 32,
            NumberKind::Float64 => 64,
            NumberKind::BigInt => 64,
            NumberKind::BigUInt => 64,
        }
    }

    pub fn is_signed(&self) -> bool {
        matches!(
            self,
            NumberKind::Int8 | NumberKind::Int16 | NumberKind::Int32
        )
    }

    pub fn prototype(&self) -> &'static [(Endian, &'static str, Option<&'static str>)] {
        match self {
            NumberKind::Int8 => &[(Endian::Little, "Int8", None)],
            NumberKind::UInt8 => &[(Endian::Little, "UInt8", Some("Uint8"))],
            NumberKind::Int16 => &[
                (Endian::Little, "Int16LE", None),
                (Endian::Big, "Int16BE", None),
            ],
            NumberKind::UInt16 => &[
                (Endian::Little, "UInt16LE", Some("Uint16LE")),
                (Endian::Big, "UInt16BE", Some("Uint16BE")),
            ],
            NumberKind::Int32 => &[
                (Endian::Little, "Int32LE", None),
                (Endian::Big, "Int32BE", None),
            ],
            NumberKind::UInt32 => &[
                (Endian::Little, "UInt32LE", Some("Uint32LE")),
                (Endian::Big, "UInt32BE", Some("Uint32BE")),
            ],
            NumberKind::Float32 => &[
                (Endian::Little, "FloatLE", None),
                (Endian::Big, "FloatBE", None),
            ],
            NumberKind::Float64 => &[
                (Endian::Little, "DoubleLE", None),
                (Endian::Big, "DoubleBE", None),
            ],
            NumberKind::BigInt => &[
                (Endian::Little, "BigInt64LE", None),
                (Endian::Big, "BigInt64BE", None),
            ],
            NumberKind::BigUInt => &[
                (Endian::Little, "BigUInt64LE", Some("BigUint64LE")),
                (Endian::Big, "BigUInt64BE", Some("BigUint64BE")),
            ],
        }
    }
}

iterable_enum!(
    NumberKind, Int8, UInt8, Int16, UInt16, Int32, UInt32, Float32, Float64, BigInt, BigUInt
);

#[allow(clippy::too_many_arguments)]
fn write_buf<'js>(
    this: &This<Object<'js>>,
    ctx: &Ctx<'js>,
    value: &Value<'js>,
    offset: &Opt<usize>,
    endian: Endian,
    kind: NumberKind,
) -> Result<usize> {
    let offset = offset.0.unwrap_or_default();

    // Extract and convert value
    let (byte_count, bytes) = match kind {
        NumberKind::BigInt => {
            let Some(bigint) = value.as_big_int() else {
                return Err(Exception::throw_type(ctx, "Expected BigInt"));
            };
            let (byte_count, val) = (8, bigint.clone().to_i64().or_throw(ctx)? as u64);
            (byte_count, endian_bytes(val, endian))
        },
        NumberKind::BigUInt => {
            return Err(Exception::throw_type(ctx, "Uint64 is not supported"));
        },
        NumberKind::Float32 => {
            let Some(float_val) = value.as_float() else {
                return Err(Exception::throw_type(ctx, "Expected number"));
            };
            match endian {
                Endian::Big => (4, (float_val as f32).to_bits().to_be_bytes().to_vec()),
                Endian::Little => (4, (float_val as f32).to_bits().to_le_bytes().to_vec()),
            }
        },
        NumberKind::Float64 => {
            let Some(float_val) = value.as_float() else {
                return Err(Exception::throw_type(ctx, "Expected number"));
            };
            match endian {
                Endian::Big => (8, float_val.to_bits().to_be_bytes().to_vec()),
                Endian::Little => (8, float_val.to_bits().to_le_bytes().to_vec()),
            }
        },
        NumberKind::Int8
        | NumberKind::UInt8
        | NumberKind::Int16
        | NumberKind::UInt16
        | NumberKind::Int32
        | NumberKind::UInt32 => {
            let Some(int_val) = value.as_number() else {
                return Err(Exception::throw_type(ctx, "Expected number"));
            };
            let int_val = int_val as i64;
            let bit_mask = (1i64 << kind.bits()) - 1;
            let max_val = if kind.is_signed() {
                (1i64 << (kind.bits() - 1)) - 1
            } else {
                bit_mask
            };
            let min_val = if kind.is_signed() { -max_val - 1 } else { 0 };

            if int_val < min_val || int_val > max_val {
                return Err(Exception::throw_range(ctx, "Value out of range"));
            }

            let masked = int_val & bit_mask;
            (
                (kind.bits() / 8) as usize,
                shifted_bytes(masked as u64, kind.bits(), endian),
            )
        },
    };

    if offset >= this.0.len() || offset + byte_count > this.0.len() {
        return Err(Exception::throw_range(
            ctx,
            "The specified offset is out of range",
        ));
    }

    let target = ObjectBytes::from(ctx, this.0.as_inner())?;
    let mut writable_length = 0;

    if let Some((array_buffer, target_byte_length, target_byte_offset)) =
        target.get_array_buffer()?
    {
        let target_bytes =
            resolve_view_bytes(ctx, array_buffer, target_byte_length, target_byte_offset)?;

        writable_length = offset + bytes.len();
        target_bytes[offset..writable_length].copy_from_slice(&bytes);
    }

    Ok(writable_length)
}

fn read_buf<'js>(
    this: &This<Object<'js>>,
    ctx: &Ctx<'js>,
    offset: &Opt<usize>,
    endian: Endian,
    kind: NumberKind,
) -> Result<Value<'js>> {
    // Retrieve the array buffer
    let target = ObjectBytes::from(ctx, this.0.as_inner())?;
    let Some((array_buffer, target_byte_length, target_byte_offset)) = target.get_array_buffer()?
    else {
        return Err(Exception::throw_message(ctx, ERROR_MSG_NOT_ARRAY_BUFFER));
    };
    let target_bytes =
        resolve_view_bytes(ctx, array_buffer, target_byte_length, target_byte_offset)?;

    // Enforce the bounds
    let start = offset.0.unwrap_or_default();
    let end = start + (kind.bits() / 8) as usize;
    if end > target_bytes.len() {
        return Err(Exception::throw_range(
            ctx,
            "The value of \"offset\" is out of range",
        ));
    }

    let bytes = &target_bytes[start..end];

    let value = match kind {
        NumberKind::BigInt => {
            let value = match endian {
                Endian::Big => i64::from_be_bytes(bytes.try_into().unwrap()),
                Endian::Little => i64::from_le_bytes(bytes.try_into().unwrap()),
            };
            Value::new_big_int(ctx.clone(), value)?
        },
        NumberKind::BigUInt => {
            return Err(Exception::throw_type(ctx, "Uint64 is not supported"));
        },
        NumberKind::Float32 => {
            let value = match endian {
                Endian::Big => f32::from_be_bytes(bytes.try_into().unwrap()),
                Endian::Little => f32::from_le_bytes(bytes.try_into().unwrap()),
            };
            Value::new_float(ctx.clone(), value as f64)
        },
        NumberKind::Float64 => {
            let value = match endian {
                Endian::Big => f64::from_be_bytes(bytes.try_into().unwrap()),
                Endian::Little => f64::from_le_bytes(bytes.try_into().unwrap()),
            };
            Value::new_float(ctx.clone(), value)
        },
        NumberKind::Int8 => {
            let value = match endian {
                Endian::Big => i8::from_be_bytes(bytes.try_into().unwrap()),
                Endian::Little => i8::from_le_bytes(bytes.try_into().unwrap()),
            };
            Value::new_int(ctx.clone(), value as i32)
        },
        NumberKind::UInt8 => {
            let value = match endian {
                Endian::Big => u8::from_be_bytes(bytes.try_into().unwrap()),
                Endian::Little => u8::from_le_bytes(bytes.try_into().unwrap()),
            };
            Value::new_int(ctx.clone(), value as i32)
        },
        NumberKind::Int16 => {
            let value = match endian {
                Endian::Big => i16::from_be_bytes(bytes.try_into().unwrap()),
                Endian::Little => i16::from_le_bytes(bytes.try_into().unwrap()),
            };
            Value::new_int(ctx.clone(), value as i32)
        },
        NumberKind::UInt16 => {
            let value = match endian {
                Endian::Big => u16::from_be_bytes(bytes.try_into().unwrap()),
                Endian::Little => u16::from_le_bytes(bytes.try_into().unwrap()),
            };
            Value::new_int(ctx.clone(), value as i32)
        },
        NumberKind::Int32 => {
            let value = match endian {
                Endian::Big => i32::from_be_bytes(bytes.try_into().unwrap()),
                Endian::Little => i32::from_le_bytes(bytes.try_into().unwrap()),
            };
            Value::new_int(ctx.clone(), value)
        },
        NumberKind::UInt32 => {
            let value = match endian {
                Endian::Big => u32::from_be_bytes(bytes.try_into().unwrap()),
                Endian::Little => u32::from_le_bytes(bytes.try_into().unwrap()),
            };
            Value::new_float(ctx.clone(), value as f64)
        },
    };
    Ok(value)
}

// Pure mathematical byte generation
fn endian_bytes(mut val: u64, endian: Endian) -> Vec<u8> {
    let mut bytes = vec![0u8; 8];

    #[allow(clippy::needless_range_loop)]
    for i in 0..8 {
        bytes[i] = match endian {
            Endian::Big => (val >> (56 - i * 8)) as u8,
            Endian::Little => (val >> (i * 8)) as u8,
        };
        // Clear processed bits
        match endian {
            Endian::Big => val &= !(0xFF << ((7 - i) * 8)),
            Endian::Little => val &= !(0xFF << (i * 8)),
        }
    }
    bytes
}

fn shifted_bytes(mut val: u64, bits: u8, endian: Endian) -> Vec<u8> {
    let byte_count = (bits / 8) as usize;
    let mut bytes = vec![0u8; byte_count];

    #[allow(clippy::needless_range_loop)]
    for i in 0..byte_count {
        let shift = match endian {
            Endian::Big => (byte_count - 1 - i) * 8,
            Endian::Little => i * 8,
        };
        bytes[i] = (val >> shift) as u8;
        val &= !(0xFF << shift); // Clear processed bits
    }
    bytes
}

fn get_search_needle<'js>(
    ctx: &Ctx<'js>,
    needle: &Value<'js>,
    encoding: Option<&str>,
) -> Result<Vec<u8>> {
    if let Some(number) = needle.as_number() {
        return Ok(vec![(number as i64 & 0xFF) as u8]);
    }

    if let Some(string) = needle.as_string() {
        let encoder = Encoder::for_buffer_optional(ctx, encoding)?;
        return encoder
            .decode_from_string(string.to_string()?)
            .or_throw(ctx);
    }

    if let Some(object) = needle.as_object() {
        let object_bytes = ObjectBytes::from(ctx, object)?;
        if let Some((array_buffer, byte_length, byte_offset)) = object_bytes.get_array_buffer()? {
            return Ok(resolve_view_bytes(ctx, array_buffer, byte_length, byte_offset)?.to_vec());
        }
    }

    Err(Exception::throw_type(
        ctx,
        "The \"value\" argument must be of type string or an instance of Buffer, TypedArray, or DataView",
    ))
}

fn find_forward(haystack: &[u8], needle: &[u8], start: usize) -> Option<usize> {
    if start > haystack.len() {
        return needle.is_empty().then_some(haystack.len());
    }
    memmem::find(&haystack[start..], needle).map(|index| index + start)
}

fn find_backward(haystack: &[u8], needle: &[u8], start: usize) -> Option<usize> {
    let end = start.saturating_add(needle.len()).min(haystack.len());
    memmem::rfind(&haystack[..end], needle)
}

fn forward_offset(offset: Option<isize>, len: usize) -> usize {
    match offset {
        Some(offset) if offset < 0 => (len as isize + offset).max(0) as usize,
        Some(offset) => offset as usize,
        None => 0,
    }
}

fn backward_offset(offset: Option<isize>, len: usize) -> Option<usize> {
    match offset {
        Some(offset) if offset < 0 => {
            let start = len as isize + offset;
            (start >= 0).then_some(start as usize)
        },
        Some(offset) => Some((offset as usize).min(len)),
        None => Some(len),
    }
}

// Node takes the encoding in place of the offset, reads undefined as no offset
// and null as zero, and truncates a fractional offset towards zero.
fn search_offset<'js>(
    ctx: &Ctx<'js>,
    offset: Option<&Value<'js>>,
    encoding: &mut Option<String>,
) -> Result<Option<isize>> {
    let Some(offset) = offset else {
        return Ok(None);
    };

    if offset.is_undefined() {
        return Ok(None);
    }

    if offset.is_null() {
        return Ok(Some(0));
    }

    if let Some(label) = offset.as_string() {
        *encoding = Some(label.to_string()?);
        return Ok(None);
    }

    if let Some(number) = offset.as_number() {
        if number.is_nan() {
            return Ok(None);
        }
        return Ok(Some(number.trunc() as isize));
    }

    Err(Exception::throw_type(
        ctx,
        "The \"offset\" argument must be of type number",
    ))
}

fn index_of<'js>(
    this: This<Object<'js>>,
    ctx: Ctx<'js>,
    needle: Value<'js>,
    offset: Opt<Value<'js>>,
    encoding: Opt<Option<String>>,
) -> Result<i32> {
    let typed_array = TypedArray::<u8>::from_object(this.0)?;
    let haystack: &[u8] = unsafe { typed_array.as_slice() };
    let mut encoding = encoding.0.flatten();
    let offset = search_offset(&ctx, offset.0.as_ref(), &mut encoding)?;
    let needle = get_search_needle(&ctx, &needle, encoding.as_deref())?;
    let start = forward_offset(offset, haystack.len());

    Ok(find_forward(haystack, &needle, start).map_or(-1, |index| index as i32))
}

fn last_index_of<'js>(
    this: This<Object<'js>>,
    ctx: Ctx<'js>,
    needle: Value<'js>,
    offset: Opt<Value<'js>>,
    encoding: Opt<Option<String>>,
) -> Result<i32> {
    let typed_array = TypedArray::<u8>::from_object(this.0)?;
    let haystack: &[u8] = unsafe { typed_array.as_slice() };
    let mut encoding = encoding.0.flatten();
    let offset = search_offset(&ctx, offset.0.as_ref(), &mut encoding)?;
    let needle = get_search_needle(&ctx, &needle, encoding.as_deref())?;

    let Some(start) = backward_offset(offset, haystack.len()) else {
        return Ok(-1);
    };

    Ok(find_backward(haystack, &needle, start).map_or(-1, |index| index as i32))
}

fn includes<'js>(
    this: This<Object<'js>>,
    ctx: Ctx<'js>,
    needle: Value<'js>,
    offset: Opt<Value<'js>>,
    encoding: Opt<Option<String>>,
) -> Result<bool> {
    Ok(index_of(this, ctx, needle, offset, encoding)? != -1)
}

pub(crate) fn set_prototype<'js>(ctx: &Ctx<'js>, constructor: Object<'js>) -> Result<()> {
    let _ = &constructor.set("alloc", Func::from(alloc))?;
    let _ = &constructor.set("allocUnsafe", Func::from(alloc_unsafe))?;
    let _ = &constructor.set("allocUnsafeSlow", Func::from(alloc_unsafe_slow))?;
    let _ = &constructor.set("byteLength", Func::from(byte_length))?;
    let _ = &constructor.set("concat", Func::from(concat))?;
    let _ = &constructor.set(PredefinedAtom::From, Func::from(from))?;
    let _ = &constructor.set("isBuffer", Func::from(is_buffer))?;
    let _ = &constructor.set("isEncoding", Func::from(is_encoding))?;

    let prototype: &Object = &constructor.get(PredefinedAtom::Prototype)?;
    prototype.set("copy", Func::from(copy))?;
    prototype.set("subarray", Func::from(subarray))?;
    prototype.set(PredefinedAtom::ToString, Func::from(to_string))?;
    prototype.set("write", Func::from(write))?;
    prototype.set("fill", Func::from(fill))?;
    prototype.set("indexOf", Func::from(index_of))?;
    prototype.set("lastIndexOf", Func::from(last_index_of))?;
    prototype.set("includes", Func::from(includes))?;

    // Set all write and read methods
    for kind in NumberKind::iter() {
        for (endian, name, alias) in kind.prototype() {
            let write_func = Function::new(ctx.clone(), |t, c, v, o| {
                write_buf(&t, &c, &v, &o, *endian, *kind)
            })?;
            let read_func =
                Function::new(ctx.clone(), |t, c, o| read_buf(&t, &c, &o, *endian, *kind))?;
            if let Some(alias) = alias {
                prototype.set(["write", alias].concat(), write_func.clone())?;
                prototype.set(["read", alias].concat(), read_func.clone())?;
            }
            prototype.set(["write", name].concat(), write_func)?;
            prototype.set(["read", name].concat(), read_func)?;
        }
    }

    //not assessable from js
    prototype.prop(PredefinedAtom::Meta, stringify!(Buffer))?;

    ctx.globals().set(stringify!(Buffer), constructor)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use llrt_test::{call_test, test_async_with, ModuleEvaluator};

    use crate::BufferModule;

    #[tokio::test]
    async fn test_subarray() {
        test_async_with(|ctx| {
            Box::pin(async move {
                crate::init(&ctx).unwrap();
                ModuleEvaluator::eval_rust::<BufferModule>(ctx.clone(), "buffer")
                    .await
                    .unwrap();

                let data = "hello world".to_string().into_bytes();
                let module = ModuleEvaluator::eval_js(
                    ctx.clone(),
                    "test",
                    r#"
                        import { Buffer } from 'buffer';

                        export async function test(data) {
                            let buffer = Buffer.from(data);
                            let sub = buffer.subarray(6, 11); // "world" part
                            return sub.toString();
                        }
                    "#,
                )
                .await
                .unwrap();
                let result = call_test::<String, _>(&ctx, &module, (data,)).await;
                assert_eq!(result, "world");
            })
        })
        .await;
    }

    #[tokio::test]
    async fn test_subarray_partial() {
        test_async_with(|ctx| {
            Box::pin(async move {
                crate::init(&ctx).unwrap();
                ModuleEvaluator::eval_rust::<BufferModule>(ctx.clone(), "buffer")
                    .await
                    .unwrap();

                let data = "hello world".to_string().into_bytes();
                let module = ModuleEvaluator::eval_js(
                    ctx.clone(),
                    "test",
                    r#"
                        import { Buffer } from 'buffer';

                        export async function test(data) {
                            let buffer = Buffer.from(data);
                            let sub = buffer.subarray(0, 5); // "hello" part
                            return sub.toString();
                        }
                    "#,
                )
                .await
                .unwrap();
                let result = call_test::<String, _>(&ctx, &module, (data,)).await;
                assert_eq!(result, "hello");
            })
        })
        .await;
    }

    #[tokio::test]
    async fn test_subarray_out_of_bounds() {
        test_async_with(|ctx| {
            Box::pin(async move {
                crate::init(&ctx).unwrap();
                ModuleEvaluator::eval_rust::<BufferModule>(ctx.clone(), "buffer")
                    .await
                    .unwrap();

                let data = "hello world".to_string().into_bytes();
                let module = ModuleEvaluator::eval_js(
                    ctx.clone(),
                    "test",
                    r#"
                        import { Buffer } from 'buffer';

                        export async function test(data) {
                            let buffer = Buffer.from(data);
                            let sub = buffer.subarray(6, 20); // "world" part but goes out of bounds
                            return sub.toString();
                        }
                    "#,
                )
                .await
                .unwrap();
                let result = call_test::<String, _>(&ctx, &module, (data,)).await;
                assert_eq!(result, "world");
            })
        })
        .await;
    }

    #[tokio::test]
    async fn test_read_int_32_be() {
        test_async_with(|ctx| {
            Box::pin(async move {
                crate::init(&ctx).unwrap();
                ModuleEvaluator::eval_rust::<BufferModule>(ctx.clone(), "buffer")
                    .await
                    .unwrap();

                let data = "hello world".to_string().into_bytes();
                let module = ModuleEvaluator::eval_js(
                    ctx.clone(),
                    "test",
                    r#"
                        import { Buffer } from 'buffer';

                        export async function test(data) {
                            const buf = Buffer.from([1, 2, 3, 4, 0, 0, 0, 0]);
                            return buf.readInt32BE();
                        }
                    "#,
                )
                .await
                .unwrap();
                let result = call_test::<i32, _>(&ctx, &module, (data,)).await;
                assert_eq!(result, 0x01020304);
            })
        })
        .await;
    }

    #[tokio::test]
    async fn test_search_methods() {
        test_async_with(|ctx| {
            Box::pin(async move {
                crate::init(&ctx).unwrap();
                ModuleEvaluator::eval_rust::<BufferModule>(ctx.clone(), "buffer")
                    .await
                    .unwrap();

                let module = ModuleEvaluator::eval_js(
                    ctx.clone(),
                    "test",
                    r#"
                        import { Buffer } from 'buffer';

                        export async function test() {
                            const b = Buffer.from("abcabc");
                            return [
                                b.indexOf("b"),
                                b.indexOf("b", 2),
                                b.indexOf(Buffer.from("ca")),
                                b.indexOf("", 3),
                                b.indexOf("z"),
                                b.indexOf("b", -2),
                                b.lastIndexOf("b"),
                                b.lastIndexOf("b", 3),
                                b.lastIndexOf(Buffer.from("ab")),
                                b.lastIndexOf("z"),
                                b.includes("bc"),
                                b.includes(Buffer.from("zz")),
                                b.includes("b", 2),
                                Buffer.from([1, 2, 3]).indexOf(2),
                                Buffer.from("héllo").indexOf("é"),
                                b.indexOf("b", 0, "utf8"),
                            ].join(",");
                        }
                    "#,
                )
                .await
                .unwrap();
                let result = call_test::<String, _>(&ctx, &module, ()).await;
                assert_eq!(result, "1,4,2,3,-1,4,4,1,3,-1,true,false,true,1,1,1");
            })
        })
        .await;
    }

    #[tokio::test]
    async fn test_search_offsets_and_encoding() {
        test_async_with(|ctx| {
            Box::pin(async move {
                crate::init(&ctx).unwrap();
                ModuleEvaluator::eval_rust::<BufferModule>(ctx.clone(), "buffer")
                    .await
                    .unwrap();

                let module = ModuleEvaluator::eval_js(
                    ctx.clone(),
                    "test",
                    r#"
                        import { Buffer } from 'buffer';

                        export async function test() {
                            const b = Buffer.from("abcb");
                            return [
                                b.indexOf("b", NaN),
                                b.lastIndexOf("b", NaN),
                                b.indexOf("b", 0, undefined),
                                b.lastIndexOf("b", 0, undefined),
                                b.includes("b", 0, undefined),
                            ].join(",");
                        }
                    "#,
                )
                .await
                .unwrap();
                let result = call_test::<String, _>(&ctx, &module, ()).await;
                assert_eq!(result, "1,3,1,-1,true");
            })
        })
        .await;
    }
    #[tokio::test]
    async fn test_fill_with_a_string() {
        test_async_with(|ctx| {
            Box::pin(async move {
                crate::init(&ctx).unwrap();
                ModuleEvaluator::eval_rust::<BufferModule>(ctx.clone(), "buffer")
                    .await
                    .unwrap();

                let module = ModuleEvaluator::eval_js(
                    ctx.clone(),
                    "test",
                    r#"
                        import { Buffer } from 'buffer';

                        export async function test() {
                            const buffer = Buffer.from('abcd');
                            const same = buffer.fill('xy') === buffer;
                            const bounded = Buffer.from('abcd').fill('x', 1, 3).toString();
                            return [buffer.toString(), same, bounded].join('|');
                        }
                    "#,
                )
                .await
                .unwrap();
                let result = call_test::<String, _>(&ctx, &module, ()).await;
                assert_eq!(result, "xyxy|true|axxd");
            })
        })
        .await;
    }

    #[tokio::test]
    async fn test_fill_with_an_integer_and_a_view() {
        test_async_with(|ctx| {
            Box::pin(async move {
                crate::init(&ctx).unwrap();
                ModuleEvaluator::eval_rust::<BufferModule>(ctx.clone(), "buffer")
                    .await
                    .unwrap();

                let module = ModuleEvaluator::eval_js(
                    ctx.clone(),
                    "test",
                    r#"
                        import { Buffer } from 'buffer';

                        export async function test() {
                            const fromInt = Buffer.from('abcd').fill(0x41).toString();
                            const fromView = Buffer.from('abcd').fill(new Uint8Array([0x42])).toString();
                            const wrapped = Buffer.from('abcd').fill(321).toString();
                            const encoded = Buffer.from('abcd').fill('41', 'hex').toString();
                            return [fromInt, fromView, wrapped, encoded].join('|');
                        }
                    "#,
                )
                .await
                .unwrap();
                let result = call_test::<String, _>(&ctx, &module, ()).await;
                assert_eq!(result, "AAAA|BBBB|AAAA|AAAA");
            })
        })
        .await;
    }

    #[tokio::test]
    async fn test_fill_rejects_out_of_range_bounds() {
        test_async_with(|ctx| {
            Box::pin(async move {
                crate::init(&ctx).unwrap();
                ModuleEvaluator::eval_rust::<BufferModule>(ctx.clone(), "buffer")
                    .await
                    .unwrap();

                let module = ModuleEvaluator::eval_js(
                    ctx.clone(),
                    "test",
                    r#"
                        import { Buffer } from 'buffer';

                        function kind(fn) {
                            try {
                                fn();
                                return 'no throw';
                            } catch (error) {
                                return error.name;
                            }
                        }

                        export async function test() {
                            return [
                                kind(() => Buffer.from('abcd').fill('x', -1)),
                                kind(() => Buffer.from('abcd').fill('x', 0, 10)),
                                kind(() => Buffer.from('abcd').fill('x', 1.5)),
                                Buffer.from('abcd').fill('x', 10).toString(),
                            ].join('|');
                        }
                    "#,
                )
                .await
                .unwrap();
                let result = call_test::<String, _>(&ctx, &module, ()).await;
                assert_eq!(result, "RangeError|RangeError|RangeError|abcd");
            })
        })
        .await;
    }

    #[tokio::test]
    async fn test_fill_defaults() {
        test_async_with(|ctx| {
            Box::pin(async move {
                crate::init(&ctx).unwrap();
                ModuleEvaluator::eval_rust::<BufferModule>(ctx.clone(), "buffer")
                    .await
                    .unwrap();

                let module = ModuleEvaluator::eval_js(
                    ctx.clone(),
                    "test",
                    r#"
                        import { Buffer } from 'buffer';

                        export async function test() {
                            return [
                                Buffer.alloc(2).fill().toString("hex"),
                                Buffer.alloc(2).fill(null).toString("hex"),
                                Buffer.alloc(2).fill(undefined).toString("hex"),
                                Buffer.alloc(2).fill(true).toString("hex"),
                                Buffer.alloc(4).fill("ab").toString(),
                            ].join(",");
                        }
                    "#,
                )
                .await
                .unwrap();
                let result = call_test::<String, _>(&ctx, &module, ()).await;
                assert_eq!(result, "0000,0000,0000,0101,abab");
            })
        })
        .await;
    }
}
