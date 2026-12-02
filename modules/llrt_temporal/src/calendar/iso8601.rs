// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use jiff::{civil::Date, Span};
use llrt_utils::result::ResultExt;
use rquickjs::{Ctx, Result};

use super::{
    CalendarDateFields, CalendarOps, DateFields, DAY_OUT_OF_RANGE, INVALID_ISO_DATE, MISSING_DAY,
    MISSING_MONTH_OR_MONTH_CODE, MISSING_YEAR, MONTH_OUT_OF_RANGE, YEAR_OUT_OF_RANGE,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Iso8601Calendar;

impl CalendarOps for Iso8601Calendar {
    fn date_from_fields(&self, ctx: &Ctx<'_>, fields: &DateFields) -> Result<Date> {
        let year = fields.year.or_throw_type(ctx, MISSING_YEAR)?;
        let month = fields
            .iso_month(ctx)?
            .or_throw_type(ctx, MISSING_MONTH_OR_MONTH_CODE)?;
        let day = fields.day.or_throw_type(ctx, MISSING_DAY)?;
        Date::new(
            i16::try_from(year).or_throw_range(ctx, YEAR_OUT_OF_RANGE)?,
            i8::try_from(month).or_throw_range(ctx, MONTH_OUT_OF_RANGE)?,
            i8::try_from(day).or_throw_range(ctx, DAY_OUT_OF_RANGE)?,
        )
        .or_throw_range(ctx, INVALID_ISO_DATE)
    }

    fn date_with_fields(&self, ctx: &Ctx<'_>, date: &Date, fields: &DateFields) -> Result<Date> {
        let mut builder = date.with();
        if let Some(v) = fields.year {
            builder = builder.year(i16::try_from(v).or_throw_range(ctx, YEAR_OUT_OF_RANGE)?);
        }
        if let Some(v) = fields.iso_month(ctx)? {
            builder = builder.month(i8::try_from(v).or_throw_range(ctx, MONTH_OUT_OF_RANGE)?);
        }
        if let Some(v) = fields.day {
            builder = builder.day(i8::try_from(v).or_throw_range(ctx, DAY_OUT_OF_RANGE)?);
        }
        builder.build().or_throw_range(ctx, "")
    }

    fn fields(&self, date: &Date) -> CalendarDateFields {
        let week_date = date.iso_week_date();
        CalendarDateFields {
            era: None,
            era_year: None,
            year: date.year(),
            month: date.month(),
            day: date.day(),
            day_of_week: date.weekday().to_monday_one_offset(),
            day_of_year: date.day_of_year(),
            days_in_week: 7,
            days_in_month: date.days_in_month(),
            days_in_year: date.days_in_year(),
            months_in_year: 12,
            week_of_year: Some(week_date.week()),
            year_of_week: Some(week_date.year()),
            in_leap_year: date.in_leap_year(),
        }
    }

    fn month_code(&self, date: &Date) -> String {
        let month = date.month() as u8;
        let mut code = String::with_capacity(3);
        code.push('M');
        code.push(char::from(b'0' + month / 10));
        code.push(char::from(b'0' + month % 10));
        code
    }

    fn date_add(&self, ctx: &Ctx<'_>, date: &Date, span: Span) -> Result<Date> {
        date.checked_add(span).or_throw_range(ctx, "")
    }

    fn date_subtract(&self, ctx: &Ctx<'_>, date: &Date, span: Span) -> Result<Date> {
        date.checked_sub(span).or_throw_range(ctx, "")
    }

    fn date_until(&self, one: &Date, two: &Date) -> Span {
        *two - *one
    }
}
