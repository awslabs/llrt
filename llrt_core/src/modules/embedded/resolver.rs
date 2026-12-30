// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use std::borrow::Cow;

use rquickjs::{
    loader::{ImportAttributes, Resolver},
    Ctx, Error, Result,
};
use tracing::trace;

use crate::modules::path;

use super::{BYTECODE_CACHE, CJS_IMPORT_PREFIX};

#[derive(Debug, Default)]
pub struct EmbeddedResolver;

#[allow(clippy::manual_strip)]
impl Resolver for EmbeddedResolver {
    fn resolve(
        &mut self,
        _ctx: &Ctx,
        base: &str,
        name: &str,
        _attr: Option<ImportAttributes>,
    ) -> Result<String> {
        let name = name.trim_start_matches(CJS_IMPORT_PREFIX);
        let name = name.trim_start_matches("node:").trim_end_matches("/");

        let base = base.trim_start_matches(CJS_IMPORT_PREFIX);

        trace!("Try resolve '{}' from '{}'", name, base);

        embedded_resolve(name, base).map(|name| name.into_owned())
    }
}

pub fn embedded_resolve<'a>(x: &'a str, y: &str) -> Result<Cow<'a, str>> {
    trace!("embedded_resolve(x, y):({}, {})", x, y);

    // If X is a bytecode cache,
    if BYTECODE_CACHE.contains_key(x) {
        trace!("+- Resolved by `BYTECODE_CACHE`: {}", x);
        return Ok(x.into());
    }

    // SDK entry points import their shared chunks as "../llrt-chunk-sdk-HASH.js", cached by file name
    let mut x_normalized = path::normalize(x.trim_start_matches("../"));
    // normalize keeps a trailing separator, the cache keys have none
    if path::ends_with_sep(&x_normalized) {
        x_normalized.pop();
    }
    if BYTECODE_CACHE.contains_key(&x_normalized) {
        trace!("+- Resolved by `BYTECODE_CACHE`: {}", x_normalized);
        return Ok(x_normalized.into());
    }

    Err(Error::new_resolving(y.to_string(), x.to_string()))
}

#[cfg(test)]
mod tests {
    use super::embedded_resolve;

    #[test]
    fn embedded_resolve_ignores_trailing_separator() {
        assert_eq!(embedded_resolve("stream/", "").unwrap(), "stream");
        #[cfg(windows)]
        assert_eq!(embedded_resolve("stream\\", "").unwrap(), "stream");
    }
}
