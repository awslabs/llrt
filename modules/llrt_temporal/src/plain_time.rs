// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use std::{cmp::Ordering, str::FromStr};

use jiff::{civil::Time, tz::TimeZone, Timestamp};
use llrt_utils::result::ResultExt;
use rquickjs::{
    atom::PredefinedAtom,
    class::Trace,
    prelude::{Opt, Rest},
    Class, Ctx, Exception, JsLifetime, Object, Result, Value,
};

use crate::utils::get_overflow;
use crate::utils::span::SpanExt;
use crate::utils::time::{fill_from_iter, TimeExt};
use crate::utils::time_round::TimeRoundOption;

use super::calendar::Calendar;
use super::duration::Duration;
use super::plain_date_time::PlainDateTime;
use super::zoned_date_time::ZonedDateTime;

#[derive(Clone, JsLifetime, Trace)]
#[rquickjs::class]
pub(crate) struct PlainTime {
    #[qjs(skip_trace)]
    inner: Time,
}

#[rquickjs::methods(rename_all = "camelCase")]
impl PlainTime {
    #[qjs(constructor)]
    fn new<'js>(ctx: Ctx<'js>, args: Rest<Value<'js>>) -> Result<Self> {
        let obj = Self::fill_object(&ctx, &args)?;
        let time = Time::from_object(&ctx, &obj)?;
        Ok(Self { inner: time })
    }

    #[qjs(static)]
    fn compare(ctx: Ctx<'_>, time1: Value<'_>, time2: Value<'_>) -> Result<i8> {
        let pt1 = Self::from(ctx.clone(), time1, Opt(None))?;
        let pt2 = Self::from(ctx.clone(), time2, Opt(None))?;
        Ok(match pt1.inner.cmp(&pt2.inner) {
            Ordering::Less => -1,
            Ordering::Equal => 0,
            Ordering::Greater => 1,
        })
    }

    #[qjs(static)]
    pub(crate) fn from(ctx: Ctx<'_>, info: Value<'_>, options: Opt<Value<'_>>) -> Result<Self> {
        if let Some(obj) = info.as_object() {
            return Self::from_object(&ctx, obj, options.0.as_ref());
        }

        let str = info
            .as_string()
            .and_then(|s| s.to_string().ok())
            .or_throw_type(&ctx, "Cannot convert value to string")?;

        Self::from_str(&ctx, &str, options.0.as_ref())
    }

    fn add(&self, ctx: Ctx<'_>, duration: Value<'_>) -> Result<Self> {
        let duration = Duration::from_value(&ctx, &duration)?;
        let time = self.inner.wrapping_add(duration.into_inner().time_part());
        Ok(Self { inner: time })
    }

    fn equals(&self, ctx: Ctx<'_>, other: Value<'_>) -> Result<bool> {
        let other = Self::from(ctx, other, Opt(None))?;
        Ok(self.inner == other.inner)
    }

    fn round(&self, ctx: Ctx<'_>, options: Value<'_>) -> Result<Self> {
        let round = TimeRoundOption::from_value(&ctx, &options)?;
        let round = round.into_inner();
        let time = self.inner.round(round).or_throw_range(&ctx, "")?;
        Ok(Self { inner: time })
    }

    fn since(&self, other: Self) -> Duration {
        Duration::new_object(self.inner - other.inner)
    }

    fn subtract(&self, ctx: Ctx<'_>, duration: Value<'_>) -> Result<Self> {
        let duration = Duration::from_value(&ctx, &duration)?;
        let time = self.inner.wrapping_sub(duration.into_inner().time_part());
        Ok(Self { inner: time })
    }

    #[allow(clippy::inherent_to_string)]
    #[qjs(rename = PredefinedAtom::ToJSON)]
    fn to_json(&self) -> String {
        self.inner.to_string()
    }

    #[allow(clippy::inherent_to_string)]
    #[qjs(rename = PredefinedAtom::ToString)]
    fn to_string(&self) -> String {
        self.inner.to_string()
    }

    fn until(&self, other: Self) -> Duration {
        Duration::new_object(other.inner - self.inner)
    }

    fn value_of(&self, ctx: Ctx<'_>) -> Result<()> {
        Err(Exception::throw_type(
            &ctx,
            "can't convert PlainTime to primitive type",
        ))
    }

    fn with(&self, ctx: Ctx<'_>, info: Value<'_>, options: Opt<Value<'_>>) -> Result<Self> {
        let time = self.inner.time_with(&ctx, &info, options.0.as_ref())?;
        Ok(Self { inner: time })
    }

    #[qjs(get)]
    fn hour(&self) -> i8 {
        self.inner.hour()
    }

    #[qjs(get)]
    fn microsecond(&self) -> i16 {
        self.inner.microsecond()
    }

    #[qjs(get)]
    fn millisecond(&self) -> i16 {
        self.inner.millisecond()
    }

    #[qjs(get)]
    fn minute(&self) -> i8 {
        self.inner.minute()
    }

    #[qjs(get)]
    fn nanosecond(&self) -> i16 {
        self.inner.nanosecond()
    }

    #[qjs(get)]
    fn second(&self) -> i8 {
        self.inner.second()
    }

    #[qjs(prop, rename = PredefinedAtom::SymbolToStringTag, configurable)]
    fn to_string_tag() -> &'static str {
        "Temporal.PlainTime"
    }
}

impl PlainTime {
    fn fill_object<'js>(ctx: &Ctx<'js>, args: &Rest<Value<'js>>) -> Result<Object<'js>> {
        let obj = Object::new(ctx.clone())?;
        let mut iter = args.0.iter().cloned();
        fill_from_iter(&obj, &mut iter, true)?;
        Ok(obj)
    }

    fn from_object(ctx: &Ctx<'_>, obj: &Object<'_>, options: Option<&Value<'_>>) -> Result<Self> {
        if let Some(cls) = Class::<Self>::from_object(obj) {
            let _ = get_overflow(ctx, options)?;
            return Ok(cls.borrow().clone());
        }
        if let Some(cls) = Class::<PlainDateTime>::from_object(obj) {
            let _ = get_overflow(ctx, options)?;
            return Ok(cls.borrow().to_plain_time());
        }
        if let Some(cls) = Class::<ZonedDateTime>::from_object(obj) {
            let _ = get_overflow(ctx, options)?;
            return Ok(cls.borrow().to_plain_time());
        };
        let time = Time::from_object_with_options(ctx, obj, options)?;
        Ok(Self { inner: time })
    }

    fn from_str(ctx: &Ctx<'_>, string: &str, options: Option<&Value<'_>>) -> Result<Self> {
        let time = Time::from_str(string).or_throw_range(ctx, "")?;
        let _ = get_overflow(ctx, options)?;
        Ok(Self { inner: time })
    }

    pub(crate) fn from_parts(ts: &Timestamp, tz: TimeZone, ca: Calendar) -> Result<Self> {
        let zoned = ts.to_zoned_datetime(tz);
        let zdt = ZonedDateTime::new_object(zoned, ca);
        Ok(zdt.to_plain_time())
    }

    pub(crate) fn into_inner(self) -> Time {
        self.inner
    }

    pub(crate) fn new_object(time: Time) -> Self {
        Self { inner: time }
    }
}

pub(crate) fn time_or_midnight(ctx: &Ctx<'_>, value: Option<&Value<'_>>) -> Result<Time> {
    match value.filter(|value| !value.is_undefined()) {
        Some(value) => Ok(PlainTime::from(ctx.clone(), value.clone(), Opt(None))?.into_inner()),
        None => Ok(Time::MIN),
    }
}
