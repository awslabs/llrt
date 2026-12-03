// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use jiff::civil::{Date, DateTime, Time};
use llrt_utils::result::ResultExt;
use rquickjs::{Ctx, Object, Result, Value};

use crate::calendar::{Calendar, FieldSet, PreparedFields};

use super::date::DateExt;
use super::time::TimeExt;

pub(crate) trait DateTimeExt {
    fn from_object(ctx: &Ctx<'_>, obj: &Object<'_>) -> Result<DateTime>;
    fn from_object_with_calendar(
        ctx: &Ctx<'_>,
        obj: &Object<'_>,
        calendar: &Calendar,
    ) -> Result<DateTime>;
    fn date_time_with_calendar(
        &self,
        ctx: &Ctx<'_>,
        value: &Value<'_>,
        calendar: &Calendar,
    ) -> Result<DateTime>;
}

impl DateTimeExt for DateTime {
    fn from_object(ctx: &Ctx<'_>, obj: &Object<'_>) -> Result<Self> {
        let date = Date::from_object(ctx, obj)?;
        let time = Time::from_object(ctx, obj)?;
        Ok(DateTime::from_parts(date, time))
    }

    fn from_object_with_calendar(
        ctx: &Ctx<'_>,
        obj: &Object<'_>,
        calendar: &Calendar,
    ) -> Result<Self> {
        let fields = PreparedFields::read(ctx, obj, calendar.ops(ctx)?, FieldSet::DateTime)?;
        date_time_from_fields(ctx, &fields, calendar)
    }

    fn date_time_with_calendar(
        &self,
        ctx: &Ctx<'_>,
        value: &Value<'_>,
        calendar: &Calendar,
    ) -> Result<Self> {
        let obj = value
            .as_object()
            .or_throw_type(ctx, "Cannot convert value to object")?;
        let fields = PreparedFields::read(ctx, obj, calendar.ops(ctx)?, FieldSet::DateTime)?;
        date_time_with_fields(ctx, self, &fields, calendar)
    }
}

pub(super) fn date_time_with_fields(
    ctx: &Ctx<'_>,
    original: &DateTime,
    fields: &PreparedFields,
    calendar: &Calendar,
) -> Result<DateTime> {
    let date = calendar
        .ops(ctx)?
        .date_with_fields(ctx, &original.date(), &fields.date)?;
    let time = fields.time.resolve(ctx, original.time())?;
    Ok(DateTime::from_parts(date, time))
}

pub(super) fn date_time_from_fields(
    ctx: &Ctx<'_>,
    fields: &PreparedFields,
    calendar: &Calendar,
) -> Result<DateTime> {
    let date = calendar.ops(ctx)?.date_from_fields(ctx, &fields.date)?;
    let time = fields.time.resolve(ctx, Time::MIN)?;
    Ok(DateTime::from_parts(date, time))
}
