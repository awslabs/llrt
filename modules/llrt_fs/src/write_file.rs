// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use std::io::Write;

use llrt_encoding::Encoder;
use llrt_utils::{
    bytes::{get_lossy_string, ObjectBytes},
    object::ObjectExt,
    result::ResultExt,
};
use rquickjs::{function::Opt, Ctx, Error, FromJs, Result, Value};
use tokio::fs::OpenOptions;
use tokio::io::AsyncWriteExt;

use super::open::open_options;

pub async fn write_file<'js>(
    ctx: Ctx<'js>,
    path: String,
    data: Value<'js>,
    options: Opt<WriteFileOptions>,
) -> Result<()> {
    let write_error_message = &["Can't write file \"", &path, "\""].concat();

    let options = options.0.unwrap_or_default();
    let bytes = get_bytes(&ctx, data, options.encoding)?;

    let mut file = OpenOptions::from(open_options(&ctx, options.flag.as_deref().unwrap_or("w"))?)
        .open(&path)
        .await
        .or_throw_msg(&ctx, write_error_message)?;

    #[cfg(unix)]
    if let Some(mode) = options.mode {
        use std::os::unix::fs::PermissionsExt;

        file.set_permissions(PermissionsExt::from_mode(mode))
            .await
            .or_throw_msg(&ctx, write_error_message)?;
    }
    #[cfg(not(unix))]
    {
        _ = options.mode;
    }

    file.write_all(bytes.as_bytes(&ctx)?)
        .await
        .or_throw_msg(&ctx, write_error_message)?;
    file.flush().await.or_throw_msg(&ctx, write_error_message)?;

    Ok(())
}

pub fn write_file_sync<'js>(
    ctx: Ctx<'js>,
    path: String,
    data: Value<'js>,
    options: Opt<WriteFileOptions>,
) -> Result<()> {
    let write_error_message = &["Can't write file \"", &path, "\""].concat();

    let options = options.0.unwrap_or_default();
    let bytes = get_bytes(&ctx, data, options.encoding)?;

    let mut file = open_options(&ctx, options.flag.as_deref().unwrap_or("w"))?
        .open(&path)
        .or_throw_msg(&ctx, write_error_message)?;

    #[cfg(unix)]
    if let Some(mode) = options.mode {
        use std::os::unix::fs::PermissionsExt;

        file.set_permissions(PermissionsExt::from_mode(mode))
            .or_throw_msg(&ctx, write_error_message)?;
    }
    #[cfg(not(unix))]
    {
        _ = options.mode;
    }

    file.write_all(bytes.as_bytes(&ctx)?)
        .or_throw_msg(&ctx, write_error_message)
}

/// The encoding only applies to strings
fn get_bytes<'js>(
    ctx: &Ctx<'js>,
    data: Value<'js>,
    encoding: Option<String>,
) -> Result<ObjectBytes<'js>> {
    let encoding = encoding.as_deref().filter(|encoding| !encoding.is_empty());
    let encoder = Encoder::for_buffer_optional(ctx, encoding)?;
    if data.is_string() && encoder != Encoder::Utf8 {
        let bytes = encoder
            .decode_from_string(get_lossy_string(data)?)
            .or_throw(ctx)?;
        return Ok(ObjectBytes::Vec(bytes));
    }
    ObjectBytes::from(ctx, &data)
}

#[derive(Default)]
pub(crate) struct WriteFileOptions {
    pub encoding: Option<String>,
    pub flag: Option<String>,
    pub mode: Option<u32>,
}

impl<'js> FromJs<'js> for WriteFileOptions {
    fn from_js(_ctx: &Ctx<'js>, value: Value<'js>) -> Result<Self> {
        if value.is_undefined() || value.is_null() {
            return Ok(Self::default());
        }
        if value.is_string() {
            return Ok(Self {
                encoding: value.get()?,
                ..Default::default()
            });
        }

        let ty_name = value.type_name();
        let obj = value
            .as_object()
            .ok_or(Error::new_from_js(ty_name, "Object"))?;

        let encoding = obj.get_optional("encoding")?;
        let flag = obj.get_optional("flag")?;
        let mode = obj.get_optional("mode")?.or(Some(0o666));

        Ok(Self {
            encoding,
            flag,
            mode,
        })
    }
}
