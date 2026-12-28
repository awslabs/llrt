// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use std::{fs::OpenOptions as StdOpenOptions, path::PathBuf};

use llrt_utils::result::ResultExt;
use rquickjs::{function::Opt, Ctx, Exception, Result};
use tokio::fs::OpenOptions;

use super::file_handle::FileHandle;

pub(crate) fn open_options(ctx: &Ctx<'_>, flags: &str) -> Result<StdOpenOptions> {
    let mut options = StdOpenOptions::new();
    match flags {
        // We are not supporting the sync modes
        "a" => options.append(true).create(true),
        "ax" => options.append(true).create_new(true),
        "a+" => options.append(true).read(true).create(true),
        "ax+" => options.append(true).read(true).create_new(true),
        "r" => options.read(true),
        "r+" => options.read(true).write(true),
        "w" => options.write(true).create(true).truncate(true),
        "wx" => options.write(true).create_new(true),
        "w+" => options.write(true).read(true).create(true).truncate(true),
        "wx+" => options.write(true).read(true).create_new(true),
        flags => {
            return Err(Exception::throw_message(
                ctx,
                &["Invalid flags '", flags, "'"].concat(),
            ))
        },
    };
    Ok(options)
}

pub async fn open(
    ctx: Ctx<'_>,
    path: String,
    flags: Opt<String>,
    mode: Opt<u32>,
) -> Result<FileHandle> {
    let flags = flags.0.as_deref().unwrap_or("r");
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut options = OpenOptions::from(open_options(&ctx, flags)?);
    #[cfg(unix)]
    {
        let mode = mode.0.unwrap_or(0o666);
        options.mode(mode);
    }
    #[cfg(not(unix))]
    {
        _ = mode;
    }

    let path = PathBuf::from(path);
    let file = options
        .open(&path)
        .await
        .or_throw_msg(&ctx, "Cannot open file")?;

    Ok(FileHandle::new(file, path))
}

#[cfg(test)]
mod tests {
    use llrt_buffer as buffer;
    use llrt_test::{call_test, given_file, test_async_with, ModuleEvaluator};

    use crate::FsPromisesModule;

    #[tokio::test]
    async fn test_file_handle_read() {
        let path = given_file("Hello World")
            .await
            .to_string_lossy()
            .to_string();
        let path_1 = path.clone();

        test_async_with(|ctx| {
            Box::pin(async move {
                buffer::init(&ctx).unwrap();
                ModuleEvaluator::eval_rust::<FsPromisesModule>(ctx.clone(), "fs/promises")
                    .await
                    .unwrap();

                let module = ModuleEvaluator::eval_js(
                    ctx.clone(),
                    "test",
                    r#"
                        import { open } from 'fs/promises';

                        export async function test(path) {
                            let filehandle = null;
                            try {
                                filehandle = await open(path, 'r+');
                                let { buffer } = await filehandle.read();
                                return Array.from(buffer);
                            } finally {
                                await filehandle?.close();
                            }
                        }
                    "#,
                )
                .await
                .unwrap();

                let result = call_test::<Vec<u8>, _>(&ctx, &module, (path_1,)).await;

                assert!(result.starts_with(b"Hello World"));
            })
        })
        .await;

        tokio::fs::remove_file(path).await.unwrap();
    }
}
