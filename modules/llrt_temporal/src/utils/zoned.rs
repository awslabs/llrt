// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use jiff::{
    civil::Date,
    tz::{Disambiguation, OffsetConflict},
    ZonedDateTime as Zoned,
};
use llrt_utils::result::ResultExt;
use rquickjs::{Ctx, Object, Result, Value};

use crate::calendar::{Calendar, FieldSet, PreparedFields};
use crate::types::Overflow;

use super::date_time::{date_time_from_fields, date_time_with_fields};
use super::time_zone::{parse_temporal_offset, parse_temporal_time_zone};
use super::{get_disambiguation, get_offset_conflict, get_overflow, CONVERT_ERROR};

pub(crate) trait ZonedExt {
    fn from_object_with_calendar(
        ctx: &Ctx<'_>,
        obj: &Object<'_>,
        calendar: &Calendar,
        options: Option<&Value<'_>>,
    ) -> Result<Zoned>;
    fn zoned_with_calendar(
        &self,
        ctx: &Ctx<'_>,
        value: &Value<'_>,
        calendar: &Calendar,
        options: Option<&Value<'_>>,
    ) -> Result<Zoned>;
}

impl ZonedExt for Zoned {
    fn from_object_with_calendar(
        ctx: &Ctx<'_>,
        obj: &Object<'_>,
        calendar: &Calendar,
        options: Option<&Value<'_>>,
    ) -> Result<Self> {
        let fields = PreparedFields::read(ctx, obj, calendar.ops(), FieldSet::Zoned, false)?;
        let disambiguation = get_disambiguation(ctx, options)?;
        let offset_conflict = get_offset_conflict(ctx, options, OffsetConflict::Reject)?;
        let overflow = get_overflow(ctx, options)?;
        from_fields(
            ctx,
            &fields,
            calendar,
            disambiguation,
            offset_conflict,
            overflow,
        )
    }

    fn zoned_with_calendar(
        &self,
        ctx: &Ctx<'_>,
        value: &Value<'_>,
        calendar: &Calendar,
        options: Option<&Value<'_>>,
    ) -> Result<Self> {
        let obj = value.as_object().or_throw_type(ctx, CONVERT_ERROR)?;
        let fields = PreparedFields::read(ctx, obj, calendar.ops(), FieldSet::ZonedWith, true)?;
        let disambiguation = get_disambiguation(ctx, options)?;
        let offset_conflict = get_offset_conflict(ctx, options, OffsetConflict::PreferOffset)?;
        let overflow = get_overflow(ctx, options)?;
        let datetime = date_time_with_fields(ctx, &self.datetime(), &fields, calendar, overflow)?;
        let date = datetime.date();
        let time = datetime.time();
        let mut builder = self
            .with()
            .year(date.year())
            .month(date.month())
            .day(date.day())
            .hour(time.hour())
            .minute(time.minute())
            .second(time.second())
            .millisecond(time.millisecond())
            .microsecond(time.microsecond())
            .nanosecond(time.nanosecond())
            .disambiguation(disambiguation)
            .offset_conflict(offset_conflict);
        if let Some(offset) = fields.offset.as_ref() {
            let offset = parse_temporal_offset(offset, true)
                .or_throw_range(ctx, "Invalid or rounded offset in property bag")?;
            builder = builder.offset(offset);
        }
        builder.build().or_throw_range(ctx, "")
    }
}

pub(crate) fn from_fields(
    ctx: &Ctx<'_>,
    fields: &PreparedFields,
    calendar: &Calendar,
    disambiguation: Disambiguation,
    offset_conflict: OffsetConflict,
    overflow: Overflow,
) -> Result<Zoned> {
    let dt = date_time_from_fields(ctx, fields, calendar, overflow)?;
    let tz = parse_temporal_time_zone(ctx, fields.time_zone.as_ref())?;
    if let Some(offset) = fields.offset.as_ref() {
        let offset = parse_temporal_offset(offset, true)
            .or_throw_range(ctx, "Invalid or rounded offset in property bag")?;
        return offset_conflict
            .resolve(dt, offset, tz)
            .and_then(|result| result.disambiguate(disambiguation))
            .or_throw_range(ctx, "");
    }
    tz.into_ambiguous_zoned_datetime(dt)
        .disambiguate(disambiguation)
        .or_throw_range(ctx, "")
}

pub(crate) fn with_calendar_date(ctx: &Ctx<'_>, zoned: &Zoned, date: &Date) -> Result<Zoned> {
    zoned
        .with()
        .year(date.year())
        .month(date.month())
        .day(date.day())
        .build()
        .or_throw_range(ctx, "")
}
