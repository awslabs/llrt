// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use jiff::civil::Time;
use llrt_utils::result::ResultExt;
use rquickjs::{Ctx, Object, Result, Value};

use crate::calendar::TimeFields;

use super::{get_overflow, CONVERT_ERROR};

pub(crate) trait TimeExt {
    fn from_object(ctx: &Ctx<'_>, obj: &Object<'_>) -> Result<Time>;
    fn from_object_with_options(
        ctx: &Ctx<'_>,
        obj: &Object<'_>,
        options: Option<&Value<'_>>,
    ) -> Result<Time>;
    fn time_with(
        &self,
        ctx: &Ctx<'_>,
        value: &Value<'_>,
        options: Option<&Value<'_>>,
    ) -> Result<Time>;
}

impl TimeExt for Time {
    fn from_object(ctx: &Ctx<'_>, obj: &Object<'_>) -> Result<Self> {
        from_obj(ctx, obj)
    }

    fn from_object_with_options(
        ctx: &Ctx<'_>,
        obj: &Object<'_>,
        options: Option<&Value<'_>>,
    ) -> Result<Self> {
        let fields = TimeFields::read(ctx, obj, true)?;
        let overflow = get_overflow(ctx, options)?;
        fields.resolve(ctx, Time::MIN, overflow)
    }

    fn time_with(
        &self,
        ctx: &Ctx<'_>,
        value: &Value<'_>,
        options: Option<&Value<'_>>,
    ) -> Result<Self> {
        let obj = value.as_object().or_throw_type(ctx, CONVERT_ERROR)?;

        let fields = TimeFields::read(ctx, obj, false)?;
        let overflow = get_overflow(ctx, options)?;
        fields.resolve(ctx, *self, overflow)
    }
}

fn from_obj(ctx: &Ctx<'_>, obj: &Object<'_>) -> Result<Time> {
    let hour = obj.get::<_, i8>("hour").unwrap_or_default();
    let minute = obj.get::<_, i8>("minute").unwrap_or_default();
    let second = obj.get::<_, i8>("second").unwrap_or_default();

    let millis = obj.get::<_, i32>("millisecond").unwrap_or_default();
    let micros = obj.get::<_, i32>("microsecond").unwrap_or_default();
    let nanos = obj.get::<_, i32>("nanosecond").unwrap_or_default();
    let subsec_ns = nanos + micros * 1_000 + millis * 1_000_000;

    let time = Time::new(hour, minute, second, subsec_ns).or_throw_range(ctx, "")?;
    Ok(time)
}

pub(crate) fn fill_from_iter<'js, I>(obj: &Object<'js>, iter: &mut I, calendar: bool) -> Result<()>
where
    I: Iterator<Item = Value<'js>>,
{
    if let Some(v) = iter.next() {
        obj.set("hour", v)?;
    }
    if let Some(v) = iter.next() {
        obj.set("minute", v)?;
    }
    if let Some(v) = iter.next() {
        obj.set("second", v)?;
    }
    if let Some(v) = iter.next() {
        obj.set("millisecond", v)?;
    }
    if let Some(v) = iter.next() {
        obj.set("microsecond", v)?;
    }
    if let Some(v) = iter.next() {
        obj.set("nanosecond", v)?;
    }
    if calendar {
        if let Some(v) = iter.next() {
            obj.set("calendar", v)?;
        }
    }
    Ok(())
}

pub(crate) fn fill_duration_from_iter<'js, I>(obj: &Object<'js>, iter: &mut I) -> Result<()>
where
    I: Iterator<Item = Value<'js>>,
{
    if let Some(v) = iter.next() {
        obj.set("hours", v)?;
    }
    if let Some(v) = iter.next() {
        obj.set("minutes", v)?;
    }
    if let Some(v) = iter.next() {
        obj.set("seconds", v)?;
    }
    if let Some(v) = iter.next() {
        obj.set("milliseconds", v)?;
    }
    if let Some(v) = iter.next() {
        obj.set("microseconds", v)?;
    }
    if let Some(v) = iter.next() {
        obj.set("nanoseconds", v)?;
    }
    Ok(())
}
