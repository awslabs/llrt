// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use jiff::civil::Date;
use llrt_utils::result::ResultExt;
use rquickjs::{Ctx, Object, Result, Value};

use crate::calendar::{Calendar, FieldSet, PreparedFields};

use super::{get_overflow, CONVERT_ERROR};

pub(crate) trait DateExt {
    fn from_object(ctx: &Ctx<'_>, obj: &Object<'_>) -> Result<Date>;
    fn from_object_with_calendar(
        ctx: &Ctx<'_>,
        obj: &Object<'_>,
        calendar: &Calendar,
        options: Option<&Value<'_>>,
    ) -> Result<Date>;
    fn date_with_calendar(
        &self,
        ctx: &Ctx<'_>,
        value: &Value<'_>,
        calendar: &Calendar,
        options: Option<&Value<'_>>,
    ) -> Result<Date>;
}

impl DateExt for Date {
    fn from_object(ctx: &Ctx<'_>, obj: &Object<'_>) -> Result<Self> {
        let year = obj.get::<_, i16>("year").or_throw_range(ctx, "")?;
        let month = obj.get::<_, i8>("month").or_throw_range(ctx, "")?;
        let day = obj.get::<_, i8>("day").or_throw_range(ctx, "")?;
        Date::new(year, month, day).or_throw_range(ctx, "")
    }

    fn from_object_with_calendar(
        ctx: &Ctx<'_>,
        obj: &Object<'_>,
        calendar: &Calendar,
        options: Option<&Value<'_>>,
    ) -> Result<Self> {
        let fields = PreparedFields::read(ctx, obj, calendar.ops(), FieldSet::Date, false)?;
        let overflow = get_overflow(ctx, options)?;
        calendar.ops().date_from_fields(ctx, &fields.date, overflow)
    }

    fn date_with_calendar(
        &self,
        ctx: &Ctx<'_>,
        value: &Value<'_>,
        calendar: &Calendar,
        options: Option<&Value<'_>>,
    ) -> Result<Self> {
        let obj = value.as_object().or_throw_type(ctx, CONVERT_ERROR)?;
        let fields = PreparedFields::read(ctx, obj, calendar.ops(), FieldSet::Date, true)?;
        let overflow = get_overflow(ctx, options)?;
        calendar
            .ops()
            .date_with_fields(ctx, self, &fields.date, overflow)
    }
}

pub(crate) fn fill_from_iter<'js, I>(obj: &Object<'js>, iter: &mut I, calendar: bool) -> Result<()>
where
    I: Iterator<Item = Value<'js>>,
{
    if let Some(v) = iter.next() {
        obj.set("year", v)?;
    }
    if let Some(v) = iter.next() {
        obj.set("month", v)?;
    }
    if let Some(v) = iter.next() {
        obj.set("day", v)?;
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
        obj.set("years", v)?;
    }
    if let Some(v) = iter.next() {
        obj.set("months", v)?;
    }
    if let Some(v) = iter.next() {
        obj.set("weeks", v)?;
    }
    if let Some(v) = iter.next() {
        obj.set("days", v)?;
    }
    Ok(())
}
