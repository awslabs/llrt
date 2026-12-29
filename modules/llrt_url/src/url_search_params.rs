// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use std::{borrow::Cow, cell::RefCell, collections::HashMap, rc::Rc};

use llrt_utils::{
    bytes::get_lossy_string,
    class::{iterator_result, live_iterator, IterKind},
    primordials::{BasePrimordials, Primordial},
    string::get_coerced_defined_string,
};
use rquickjs::{
    atom::PredefinedAtom, class::Trace, function::Opt, prelude::This, Array, Class, Coerced, Ctx,
    Exception, FromJs, Function, IntoJs, Null, Object, Result, Symbol, Value,
};
use url::Url;

use super::{convert_trailing_space, is_special_scheme};

/// Shared backing state between a [`URL`](super::url_class::URL) and its
/// associated [`URLSearchParams`].
///
/// Decoded query pairs are parsed lazily on first `URLSearchParams` access
/// and flushed back to the underlying `Url` only when `URL` reads or mutates
/// the serialized URL, avoiding O(N^2) re-parsing and re-serialization across
/// repeated `searchParams` operations.
pub(crate) struct SharedUrl {
    url: Url,
    pairs: Option<Vec<(String, String)>>,
    dirty: bool,
}

impl SharedUrl {
    pub(crate) fn new(url: Url) -> Self {
        Self {
            url,
            pairs: None,
            dirty: false,
        }
    }

    pub(crate) fn sync_if_dirty(&mut self) {
        if self.dirty {
            if let Some(pairs) = &self.pairs {
                if pairs.is_empty() {
                    self.url.set_query(None);
                } else {
                    let query = serialize_pairs(&mut pairs.iter().map(borrowed));
                    self.url.set_query(Some(&query));
                }
            }
            self.dirty = false;
        }
    }

    pub(crate) fn raw_url(&self) -> &Url {
        &self.url
    }

    pub(crate) fn raw_url_mut(&mut self) -> &mut Url {
        &mut self.url
    }

    pub(crate) fn url_mut(&mut self) -> &mut Url {
        self.sync_if_dirty();
        &mut self.url
    }

    pub(crate) fn invalidate_pairs(&mut self) {
        self.pairs = None;
        self.dirty = false;
    }

    fn pairs_mut(&mut self) -> &mut Vec<(String, String)> {
        if self.pairs.is_none() {
            let parsed = self.url.query_pairs().into_owned().collect();
            self.pairs = Some(parsed);
        }
        self.pairs.as_mut().unwrap()
    }
}

/// State of a `URLSearchParams` that is not attached to a `URL`. A query
/// string is kept as it is until something needs the pairs as a list.
#[derive(Clone)]
struct OwnedParams {
    query: String,
    pairs: Option<Vec<(String, String)>>,
}

impl OwnedParams {
    fn pairs_mut(&mut self) -> &mut Vec<(String, String)> {
        let query = &self.query;
        self.pairs.get_or_insert_with(|| {
            url::form_urlencoded::parse(query.as_bytes())
                .into_owned()
                .collect()
        })
    }
}

#[derive(Clone)]
enum ParamsBacking {
    Standalone(RefCell<OwnedParams>),
    Url(Rc<RefCell<SharedUrl>>),
}

/// Iterator over the pairs, borrowed from the list or decoded on the fly.
type PairsIter<'a> = dyn Iterator<Item = (Cow<'a, str>, Cow<'a, str>)> + 'a;

fn borrowed<'a>((k, v): &'a (String, String)) -> (Cow<'a, str>, Cow<'a, str>) {
    (Cow::Borrowed(k), Cow::Borrowed(v))
}

fn normalize_query(query: String) -> String {
    // A single leading '?' is skipped per the URLSearchParams spec; the
    // rest is parsed as application/x-www-form-urlencoded, so characters
    // like '#' stay literal rather than act as URL delimiters. Tabs and
    // newlines are dropped, as `Url::set_query` does.
    let stripped = query.strip_prefix('?').unwrap_or(&query);
    if stripped.len() == query.len() && !query.contains(['\t', '\n', '\r']) {
        return query;
    }
    stripped.replace(['\t', '\n', '\r'], "")
}

fn serialize_pairs(pairs: &mut PairsIter<'_>) -> String {
    let mut acc = String::new();
    for (key, value) in pairs {
        if !acc.is_empty() {
            acc.push('&');
        }
        url::form_urlencoded::byte_serialize(key.as_bytes()).for_each(|b| acc.push_str(b));
        acc.push('=');
        url::form_urlencoded::byte_serialize(value.as_bytes()).for_each(|b| acc.push_str(b));
    }
    acc
}

/// Represents `URLSearchParams` in the JavaScript context
///
/// <https://developer.mozilla.org/en-US/docs/Web/API/URLSearchParams>
///
/// # Examples
///
/// ```rust,ignore
/// // This is JavaScript
/// const params = new URLSearchParams();
/// params.set("foo", "bar");
/// ```
#[derive(Clone, Trace, rquickjs::JsLifetime)]
#[rquickjs::class]
pub struct URLSearchParams {
    #[qjs(skip_trace)]
    backing: ParamsBacking,
}

#[rquickjs::methods(rename_all = "camelCase")]
impl<'js> URLSearchParams {
    #[qjs(constructor)]
    pub fn new(ctx: Ctx<'js>, init: Opt<Value<'js>>) -> Result<Self> {
        if let Some(init) = init.into_inner() {
            if init.is_string() {
                let string = get_lossy_string(init)?;
                return Ok(Self::from_str(string));
            } else if init.is_array() {
                return Self::from_array(&ctx, unsafe { init.into_array().unwrap_unchecked() });
            } else if init.is_object() {
                return Self::from_object(&ctx, unsafe { init.into_object().unwrap_unchecked() });
            }
        }

        Ok(URLSearchParams {
            backing: Self::from_pairs(Vec::new()),
        })
    }

    //
    // Properties
    //

    #[qjs(get)]
    pub fn size(&self) -> usize {
        self.scan(|pairs| pairs.count())
    }

    #[qjs(prop, rename = PredefinedAtom::SymbolToStringTag, configurable)]
    pub fn to_string_tag() -> &'static str {
        stringify!(URLSearchParams)
    }

    //
    // Instance methods
    //

    pub fn append(&mut self, key: Coerced<String>, value: Coerced<String>) {
        self.with_pairs_mut(true, |pairs| {
            pairs.push((key.0, value.0));
        });
    }

    pub fn delete(&mut self, key: Coerced<String>, value: Opt<Value<'js>>) {
        let key = key.0;
        let value = get_coerced_defined_string(&value.0);

        self.with_pairs_mut(true, |pairs| {
            pairs.retain(|(k, v)| {
                if let Some(value) = value.as_ref() {
                    !(*k == key && *v == *value)
                } else {
                    *k != key
                }
            });
        });
    }

    pub fn entries(
        this: This<Class<'js, URLSearchParams>>,
        ctx: Ctx<'js>,
    ) -> Result<Class<'js, URLSearchParamsIter<'js>>> {
        URLSearchParamsIter::new(&ctx, this.0, IterKind::Entries)
    }

    pub fn for_each(
        this: This<Class<'js, URLSearchParams>>,
        callback: Function<'js>,
    ) -> Result<()> {
        // Re-read each index so the callback's mutations are observed.
        let mut index = 0;
        loop {
            let pair = this.0.borrow().get_pair_at(index);
            let Some((k, v)) = pair else {
                break;
            };
            () = callback.call((v, k, this.0.clone()))?;
            index += 1;
        }
        Ok(())
    }

    pub fn get(&mut self, ctx: Ctx<'js>, key: String) -> Result<Value<'js>> {
        let found = self.scan(|mut pairs| {
            (&mut pairs)
                .find(|(k, _)| *k == key)
                .map(|(_, v)| v.into_owned())
        });
        match found {
            Some(value) => value.into_js(&ctx),
            None => Null.into_js(&ctx),
        }
    }

    pub fn get_all(&mut self, key: String) -> Vec<String> {
        self.scan(|mut pairs| {
            (&mut pairs)
                .filter_map(|(k, v)| (k == key).then(|| v.into_owned()))
                .collect()
        })
    }

    pub fn has(&self, key: Coerced<String>, value: Opt<Value<'js>>) -> bool {
        let value = get_coerced_defined_string(&value.0);
        let key = key.0;
        self.scan(|mut pairs| {
            (&mut pairs).any(|(k, v)| {
                if let Some(value) = value.as_ref() {
                    *k == key && *v == *value
                } else {
                    *k == key
                }
            })
        })
    }

    pub fn keys(
        this: This<Class<'js, URLSearchParams>>,
        ctx: Ctx<'js>,
    ) -> Result<Class<'js, URLSearchParamsIter<'js>>> {
        URLSearchParamsIter::new(&ctx, this.0, IterKind::Keys)
    }

    pub fn set(&mut self, key: Coerced<String>, value: Coerced<String>) {
        let key = key.0;
        let value = value.0;

        self.with_pairs_mut(true, |pairs| {
            let mut found = false;
            pairs.retain_mut(|(k, v)| {
                if *k == key {
                    if !found {
                        *v = value.clone();
                        found = true;
                        true
                    } else {
                        false
                    }
                } else {
                    true
                }
            });
            if !found {
                pairs.push((key, value));
            }
        });
    }

    pub fn sort(&mut self) {
        self.with_pairs_mut(false, |pairs| {
            pairs.sort_by(|(a, _), (b, _)| {
                // Spec requires sorting by UTF-16 code units
                let a_utf16 = a.encode_utf16();
                let b_utf16 = b.encode_utf16();
                a_utf16.cmp(b_utf16)
            });
        });
    }

    pub fn to_string(&self) -> String {
        self.scan(serialize_pairs)
    }

    pub fn values(
        this: This<Class<'js, URLSearchParams>>,
        ctx: Ctx<'js>,
    ) -> Result<Class<'js, URLSearchParamsIter<'js>>> {
        URLSearchParamsIter::new(&ctx, this.0, IterKind::Values)
    }

    #[qjs(rename = PredefinedAtom::SymbolIterator)]
    pub fn iterator(
        this: This<Class<'js, URLSearchParams>>,
        ctx: Ctx<'js>,
    ) -> Result<Class<'js, URLSearchParamsIter<'js>>> {
        URLSearchParamsIter::new(&ctx, this.0, IterKind::Entries)
    }
}

impl<'js> URLSearchParams {
    /// Visits the pairs without building the list if it does not exist yet.
    fn scan<R>(&self, f: impl FnOnce(&mut PairsIter<'_>) -> R) -> R {
        match &self.backing {
            ParamsBacking::Standalone(owned) => {
                let owned = owned.borrow();
                match &owned.pairs {
                    Some(pairs) => f(&mut pairs.iter().map(borrowed)),
                    None => f(&mut url::form_urlencoded::parse(owned.query.as_bytes())),
                }
            },
            ParamsBacking::Url(shared) => {
                let shared = shared.borrow();
                match &shared.pairs {
                    Some(pairs) => f(&mut pairs.iter().map(borrowed)),
                    None => f(&mut shared.url.query_pairs()),
                }
            },
        }
    }

    fn with_pairs_mut<R>(
        &mut self,
        check_trailing_space: bool,
        f: impl FnOnce(&mut Vec<(String, String)>) -> R,
    ) -> R {
        match &mut self.backing {
            ParamsBacking::Standalone(owned) => f(owned.get_mut().pairs_mut()),
            ParamsBacking::Url(shared) => {
                let mut shared = shared.borrow_mut();
                if check_trailing_space && !is_special_scheme(shared.url.scheme()) {
                    shared.sync_if_dirty();
                    convert_trailing_space(&mut shared.url);
                }
                let result = f(shared.pairs_mut());
                shared.dirty = true;
                result
            },
        }
    }

    fn get_pair_at(&self, index: usize) -> Option<(String, String)> {
        // Indexed access is what iteration uses, so build the list here to
        // avoid decoding the query again at every step.
        match &self.backing {
            ParamsBacking::Standalone(owned) => owned.borrow_mut().pairs_mut().get(index).cloned(),
            ParamsBacking::Url(shared) => shared.borrow_mut().pairs_mut().get(index).cloned(),
        }
    }

    fn read_entry(&self, index: usize, ctx: &Ctx<'js>) -> Result<Option<(Value<'js>, Value<'js>)>> {
        match self.get_pair_at(index) {
            Some((k, v)) => Ok(Some((k.into_js(ctx)?, v.into_js(ctx)?))),
            None => Ok(None),
        }
    }

    #[allow(clippy::should_implement_trait)]
    pub fn from_str(query: String) -> Self {
        Self {
            backing: ParamsBacking::Standalone(RefCell::new(OwnedParams {
                query: normalize_query(query),
                pairs: None,
            })),
        }
    }

    fn from_pairs(pairs: Vec<(String, String)>) -> ParamsBacking {
        ParamsBacking::Standalone(RefCell::new(OwnedParams {
            query: String::new(),
            pairs: Some(pairs),
        }))
    }

    pub(crate) fn from_shared_url(url: &Rc<RefCell<SharedUrl>>) -> Self {
        Self {
            backing: ParamsBacking::Url(Rc::clone(url)),
        }
    }

    pub fn from_array(ctx: &Ctx<'js>, array: Array<'js>) -> Result<Self> {
        let query_pairs: Vec<(String, String)> = array
            .into_iter()
            .map(|value| {
                if let Ok(value) = value {
                    if let Some(pair) = value.as_array() {
                        if pair.len() == 2 {
                            let key_val: Value = pair.get(0)?;
                            let val_val: Value = pair.get(1)?;
                            let key = if key_val.is_string() {
                                get_lossy_string(key_val)?
                            } else {
                                Coerced::<String>::from_js(ctx, key_val)?.0
                            };
                            let value = if val_val.is_string() {
                                get_lossy_string(val_val)?
                            } else {
                                Coerced::<String>::from_js(ctx, val_val)?.0
                            };
                            return Ok((key, value));
                        }
                    }
                };
                Err(Exception::throw_type(
                    ctx,
                    "Invalid tuple: Each query pair must be an iterable [name, value] tuple",
                ))
            })
            .collect::<Result<Vec<_>>>()?;

        Ok(Self {
            backing: Self::from_pairs(query_pairs),
        })
    }

    pub fn from_object(ctx: &Ctx<'js>, object: Object<'js>) -> Result<Self> {
        let iterator = Symbol::iterator(ctx.clone());
        if object.contains_key(iterator)? {
            let query_pairs: Array = BasePrimordials::get(ctx)?
                .function_array_from
                .call((object,))?;
            return Self::from_array(ctx, query_pairs);
        }

        let raw_pairs: Vec<(String, String)> = object
            .keys::<Value<'js>>()
            .map(|key| {
                let key = key?;
                let key_string = if key.is_string() {
                    get_lossy_string(key.clone())?
                } else {
                    Coerced::<String>::from_js(ctx, key.clone())?.0
                };
                let value_val: Value = object.get(key)?;
                let value = if value_val.is_string() {
                    get_lossy_string(value_val)?
                } else {
                    Coerced::<String>::from_js(ctx, value_val)?.0
                };
                Ok((key_string, value))
            })
            .collect::<Result<Vec<_>>>()?;

        // WebIDL record conversion: when multiple input keys normalise to the
        // same string (e.g. two different lone surrogates both map to U+FFFD),
        // the *last* value wins. Preserve original iteration order for keys
        // that were only seen once.
        let mut order: Vec<String> = Vec::with_capacity(raw_pairs.len());
        let mut map: HashMap<String, String> = HashMap::with_capacity(raw_pairs.len());
        for (k, v) in raw_pairs {
            if !map.contains_key(&k) {
                order.push(k.clone());
            }
            map.insert(k, v);
        }
        let query_pairs: Vec<(String, String)> = order
            .into_iter()
            .map(|k| {
                let v = map.remove(&k).unwrap_or_default();
                (k, v)
            })
            .collect();

        Ok(Self {
            backing: Self::from_pairs(query_pairs),
        })
    }
}

/// Live iterator over a [`URLSearchParams`]. Re-reads on each `next()` so
/// mutations during iteration are observed.
#[derive(Trace, rquickjs::JsLifetime)]
#[rquickjs::class]
pub struct URLSearchParamsIter<'js> {
    params: Class<'js, URLSearchParams>,
    #[qjs(skip_trace)]
    index: usize,
    #[qjs(skip_trace)]
    kind: IterKind,
}

impl<'js> URLSearchParamsIter<'js> {
    fn new(
        ctx: &Ctx<'js>,
        params: Class<'js, URLSearchParams>,
        kind: IterKind,
    ) -> Result<Class<'js, Self>> {
        live_iterator(
            ctx,
            Self {
                params,
                index: 0,
                kind,
            },
        )
    }
}

#[rquickjs::methods]
impl<'js> URLSearchParamsIter<'js> {
    fn next(&mut self, ctx: Ctx<'js>) -> Result<Object<'js>> {
        let entry = self.params.borrow().read_entry(self.index, &ctx)?;
        if entry.is_some() {
            self.index += 1;
        }
        iterator_result(&ctx, self.kind, entry)
    }

    #[qjs(rename = PredefinedAtom::SymbolIterator)]
    fn iter(this: This<Class<'js, Self>>) -> Class<'js, Self> {
        this.0
    }
}

#[cfg(test)]
mod tests {
    use llrt_test::test_sync_with;
    use rquickjs::{CatchResultExt, Class};

    use super::*;

    fn setup(ctx: &rquickjs::Ctx) {
        BasePrimordials::init(ctx).unwrap();
        Class::<URLSearchParams>::define(&ctx.globals()).unwrap();
    }

    #[tokio::test]
    async fn test_basic() {
        test_sync_with(|ctx| {
            setup(&ctx);
            let result = ctx
                .eval::<String, _>(
                    r#"
                const params = new URLSearchParams();
                params.append('a', '1');
                params.append('b', '2');
                params.append('a', '3');
                params.append('b', '4');
                params.append('c', 8);
                params.delete('a');
                params.delete('b', '2');
                params.toString()
            "#,
                )
                .catch(&ctx)
                .unwrap();
            assert_eq!(result, "b=4&c=8");
            Ok(())
        })
        .await
    }

    #[tokio::test]
    async fn test_iterate() {
        test_sync_with(|ctx| {
            setup(&ctx);
            let result = ctx
                .eval::<String, _>(
                    r#"
                const params = new URLSearchParams();
                params.append('a', '1');
                params.append('b', '2');
                params.append('a', '3');
                let res = [];
                for (const [name, value] of params) {
                    res.push(`${name}=${value}`);
                }
                res.join('&')
            "#,
                )
                .catch(&ctx)
                .unwrap();
            assert_eq!(result, "a=1&b=2&a=3");
            Ok(())
        })
        .await
    }

    #[tokio::test]
    async fn test_iterate_live_delete() {
        // Deleting the current/later entry during iteration skips it.
        test_sync_with(|ctx| {
            setup(&ctx);
            let result = ctx
                .eval::<String, _>(
                    r#"
                const params = new URLSearchParams("foo=0&baz=1&BAR=2");
                const keys = [];
                for (const [name] of params) {
                    keys.push(name);
                    params.delete("baz");
                }
                keys.join(",")
            "#,
                )
                .catch(&ctx)
                .unwrap();
            assert_eq!(result, "foo,BAR");
            Ok(())
        })
        .await
    }

    #[tokio::test]
    async fn test_iterate_live_append() {
        // Appending during iteration causes the new pair to be reached.
        test_sync_with(|ctx| {
            setup(&ctx);
            let result = ctx
                .eval::<String, _>(
                    r#"
                const params = new URLSearchParams("foo=0&baz=1");
                const keys = [];
                for (const [name] of params) {
                    keys.push(name);
                    if (name === "baz") params.append("end", "9");
                }
                keys.join(",")
            "#,
                )
                .catch(&ctx)
                .unwrap();
            assert_eq!(result, "foo,baz,end");
            Ok(())
        })
        .await
    }

    #[tokio::test]
    async fn test_iterate_keys_values_live() {
        // keys()/values() must also be live index-based iterators.
        test_sync_with(|ctx| {
            setup(&ctx);
            let result = ctx
                .eval::<String, _>(
                    r#"
                const params = new URLSearchParams("a=1&b=2&c=3");
                const k = [...params.keys()].join(",");
                const v = [...params.values()].join(",");
                `${k}|${v}`
            "#,
                )
                .catch(&ctx)
                .unwrap();
            assert_eq!(result, "a,b,c|1,2,3");
            Ok(())
        })
        .await
    }

    #[tokio::test]
    async fn test_iterate_entries() {
        test_sync_with(|ctx| {
            setup(&ctx);
            let result = ctx
                .eval::<String, _>(
                    r#"
                const params = new URLSearchParams();
                params.append('a', '1');
                params.append('b', '2');
                params.append('a', '3');
                let res = [];
                for (const [name, value] of params.entries()) {
                    res.push(`${name}=${value}`);
                }
                res.join('&')
            "#,
                )
                .catch(&ctx)
                .unwrap();
            assert_eq!(result, "a=1&b=2&a=3");
            Ok(())
        })
        .await
    }

    #[tokio::test]
    async fn test_iterate_keys() {
        test_sync_with(|ctx| {
            setup(&ctx);
            let result = ctx
                .eval::<String, _>(
                    r#"
                const params = new URLSearchParams();
                params.append('a', '1');
                params.append('b', '2');
                params.append('a', '3');
                let res = [];
                for (const name of params.keys()) {
                    res.push(name);
                }
                res.join('&')
            "#,
                )
                .catch(&ctx)
                .unwrap();
            assert_eq!(result, "a&b&a");
            Ok(())
        })
        .await
    }

    #[tokio::test]
    async fn test_iterate_values() {
        test_sync_with(|ctx| {
            setup(&ctx);
            let result = ctx
                .eval::<String, _>(
                    r#"
                const params = new URLSearchParams();
                params.append('a', '1');
                params.append('b', '2');
                params.append('a', '3');
                let res = [];
                for (const name of params.values()) {
                    res.push(name);
                }
                res.join('&')
            "#,
                )
                .catch(&ctx)
                .unwrap();
            assert_eq!(result, "1&2&3");
            Ok(())
        })
        .await
    }

    #[tokio::test]
    async fn test_new_string() {
        test_sync_with(|ctx| {
            setup(&ctx);
            let result = ctx
                .eval::<String, _>(
                    r#"
                const params = new URLSearchParams('a=1&b=2&a=3');
                params.toString()
            "#,
                )
                .catch(&ctx)
                .unwrap();
            assert_eq!(result, "a=1&b=2&a=3");
            Ok(())
        })
        .await
    }

    #[tokio::test]
    async fn test_new_string_url() {
        test_sync_with(|ctx| {
            setup(&ctx);
            let result = ctx
                .eval::<String, _>(
                    r#"
                const params = new URLSearchParams('https://google.com?a=1&b=2&a=3');
                params.toString()
            "#,
                )
                .catch(&ctx)
                .unwrap();
            assert_eq!(result, "https%3A%2F%2Fgoogle.com%3Fa=1&b=2&a=3");
            Ok(())
        })
        .await
    }

    #[tokio::test]
    async fn test_new_object() {
        test_sync_with(|ctx| {
            setup(&ctx);
            let result = ctx
                .eval::<String, _>(
                    r#"
                const params = new URLSearchParams({'a': 1, 'b': 2});
                params.toString()
            "#,
                )
                .catch(&ctx)
                .unwrap();
            assert_eq!(result, "a=1&b=2");
            Ok(())
        })
        .await
    }

    #[tokio::test]
    async fn test_new_array() {
        test_sync_with(|ctx| {
            setup(&ctx);
            let result = ctx
                .eval::<String, _>(
                    r#"
                const params = new URLSearchParams([['a', 1], ['b', 2], ['a', 3]]);
                params.toString()
            "#,
                )
                .catch(&ctx)
                .unwrap();
            assert_eq!(result, "a=1&b=2&a=3");
            Ok(())
        })
        .await
    }

    #[tokio::test]
    async fn test_new_iterator() {
        test_sync_with(|ctx| {
            setup(&ctx);
            let result = ctx
                .eval::<String, _>(
                    r#"
                const params = new URLSearchParams();
                params.append('a', '1');
                params.append('b', '2');
                params.append('a', '3');
                const params2 = new URLSearchParams(params.entries());
                params2.toString()
            "#,
                )
                .catch(&ctx)
                .unwrap();
            assert_eq!(result, "a=1&b=2&a=3");
            Ok(())
        })
        .await
    }

    #[tokio::test]
    async fn test_size() {
        test_sync_with(|ctx| {
            setup(&ctx);
            let result = ctx
                .eval::<usize, _>(
                    r#"
                const params = new URLSearchParams();
                params.append('a', '1');
                params.append('b', '2');
                params.append('a', '3');
                params.size
            "#,
                )
                .catch(&ctx)
                .unwrap();
            assert_eq!(result, 3);
            Ok(())
        })
        .await
    }

    #[tokio::test]
    async fn test_set() {
        test_sync_with(|ctx| {
            setup(&ctx);
            let result = ctx
                .eval::<String, _>(
                    r#"
                const params = new URLSearchParams();
                params.append('a', '1');
                params.append('b', '2');
                params.append('a', '3');
                params.set('a', '4');
                params.toString()
            "#,
                )
                .catch(&ctx)
                .unwrap();
            assert_eq!(result, "a=4&b=2");
            Ok(())
        })
        .await
    }

    #[tokio::test]
    async fn test_get() {
        test_sync_with(|ctx| {
            setup(&ctx);
            let result = ctx
                .eval::<String, _>(
                    r#"
                const params = new URLSearchParams();
                params.append('a', '1');
                params.append('b', '2');
                params.append('a', '3');
                params.get('a')
            "#,
                )
                .catch(&ctx)
                .unwrap();
            assert_eq!(result, "1");
            Ok(())
        })
        .await
    }

    #[tokio::test]
    async fn test_get_missing() {
        test_sync_with(|ctx| {
            setup(&ctx);
            let result = ctx
                .eval::<bool, _>(
                    r#"
                const params = new URLSearchParams();
                params.append('a', '1');
                params.append('b', '2');
                params.append('a', '3');
                params.get('c') === null
            "#,
                )
                .catch(&ctx)
                .unwrap();
            assert!(result);
            Ok(())
        })
        .await
    }

    #[tokio::test]
    async fn test_get_all() {
        test_sync_with(|ctx| {
            setup(&ctx);
            let result = ctx
                .eval::<String, _>(
                    r#"
                const params = new URLSearchParams();
                params.append('a', '1');
                params.append('b', '2');
                params.append('a', '3');
                params.getAll('a').join('&')
            "#,
                )
                .catch(&ctx)
                .unwrap();
            assert_eq!(result, "1&3");
            Ok(())
        })
        .await
    }

    #[tokio::test]
    async fn test_get_all_missing() {
        test_sync_with(|ctx| {
            setup(&ctx);
            let result = ctx
                .eval::<String, _>(
                    r#"
                const params = new URLSearchParams();
                params.append('a', '1');
                params.append('b', '2');
                params.append('a', '3');
                params.getAll('c').join('&')
            "#,
                )
                .catch(&ctx)
                .unwrap();
            assert_eq!(result, "");
            Ok(())
        })
        .await
    }

    #[tokio::test]
    async fn test_has() {
        test_sync_with(|ctx| {
            setup(&ctx);
            let result = ctx
                .eval::<bool, _>(
                    r#"
                const params = new URLSearchParams();
                params.append('a', '1');
                params.append('b', '2');
                params.append('a', '3');
                params.has('b')
            "#,
                )
                .catch(&ctx)
                .unwrap();
            assert!(result);
            Ok(())
        })
        .await
    }

    #[tokio::test]
    async fn test_has_value() {
        test_sync_with(|ctx| {
            setup(&ctx);
            let result = ctx
                .eval::<bool, _>(
                    r#"
                const params = new URLSearchParams();
                params.append('a', '1');
                params.append('b', '2');
                params.append('a', '3');
                params.has('b', 5)
            "#,
                )
                .catch(&ctx)
                .unwrap();
            assert!(!result);
            Ok(())
        })
        .await
    }

    #[tokio::test]
    async fn test_has_not() {
        test_sync_with(|ctx| {
            setup(&ctx);
            let result = ctx
                .eval::<bool, _>(
                    r#"
                const params = new URLSearchParams();
                params.append('a', '1');
                params.append('b', '2');
                params.append('a', '3');
                params.has('c')
            "#,
                )
                .catch(&ctx)
                .unwrap();
            assert!(!result);
            Ok(())
        })
        .await
    }

    #[tokio::test]
    async fn test_sort() {
        test_sync_with(|ctx| {
            setup(&ctx);
            let result = ctx
                .eval::<String, _>(
                    r#"
                const params = new URLSearchParams();
                params.append('a', '3');
                params.append('b', '2');
                params.append('a', '1');
                params.sort();
                params.toString()
            "#,
                )
                .catch(&ctx)
                .unwrap();
            assert_eq!(result, "a=3&a=1&b=2");
            Ok(())
        })
        .await
    }

    #[tokio::test]
    async fn test_for_each() {
        test_sync_with(|ctx| {
            setup(&ctx);
            let result = ctx
                .eval::<String, _>(
                    r#"
                const params = new URLSearchParams();
                params.append('a', '3');
                params.append('b', '2');
                params.append('a', '1');
                let res = [];
                params.forEach((value, name) => {
                    res.push(`${name}=${value}`);
                });
                res.join('&')
            "#,
                )
                .catch(&ctx)
                .unwrap();
            assert_eq!(result, "a=3&b=2&a=1");
            Ok(())
        })
        .await
    }

    #[tokio::test]
    async fn test_set_preserves_unrelated_duplicates() {
        test_sync_with(|ctx| {
            setup(&ctx);
            let result = ctx
                .eval::<String, _>(
                    r#"
                const params = new URLSearchParams('a=1&a=1&b=2&b=3');
                params.set('b', '9');
                params.toString()
            "#,
                )
                .catch(&ctx)
                .unwrap();
            assert_eq!(result, "a=1&a=1&b=9");
            Ok(())
        })
        .await
    }

    #[tokio::test]
    async fn test_url_lazy_sync_roundtrip() {
        test_sync_with(|ctx| {
            setup(&ctx);
            Class::<crate::url_class::URL>::define(&ctx.globals()).unwrap();
            let result = ctx
                .eval::<String, _>(
                    r#"
                const u = new URL('https://example.com/path?a=1&b=2,3');
                const initial = u.search;
                u.searchParams.append('c', '4,5');
                u.searchParams.set('a', '10');
                const afterMut = u.search;
                u.search = '?x=1&y=2';
                const afterSearch = u.searchParams.get('x') + ',' + u.searchParams.size;
                u.href = 'https://example.com/other?z=99';
                const afterHref = u.searchParams.get('z') + ',' + u.searchParams.size;
                [initial, afterMut, afterSearch, afterHref].join('|')
            "#,
                )
                .catch(&ctx)
                .unwrap();
            assert_eq!(result, "?a=1&b=2,3|?a=10&b=2%2C3&c=4%2C5|1,2|99,1");
            Ok(())
        })
        .await
    }

    #[tokio::test]
    async fn test_url_for_each_mutates_url_search() {
        test_sync_with(|ctx| {
            setup(&ctx);
            Class::<crate::url_class::URL>::define(&ctx.globals()).unwrap();
            let result = ctx
                .eval::<String, _>(
                    r#"
                const u = new URL('https://example.com/?a=1&b=2&c=3');
                const seen = [];
                u.searchParams.forEach((v, k) => {
                    seen.push(k + '=' + v);
                    if (k === 'a') u.search = '?a=1&d=4';
                });
                seen.join(',')
            "#,
                )
                .catch(&ctx)
                .unwrap();
            assert_eq!(result, "a=1,d=4");
            Ok(())
        })
        .await
    }

    #[tokio::test]
    async fn test_new_string_drops_tabs_and_newlines() {
        test_sync_with(|ctx| {
            setup(&ctx);
            let result = ctx
                .eval::<String, _>(
                    r#"
                const params = new URLSearchParams('?a=1\t&b=\n2\r');
                [params.get('b'), params.toString()].join('|')
            "#,
                )
                .catch(&ctx)
                .unwrap();
            assert_eq!(result, "2|a=1&b=2");
            Ok(())
        })
        .await
    }
}
