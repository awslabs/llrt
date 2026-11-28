// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use jiff::{civil::Date, Span};
use llrt_utils::result::ResultExt;
use rquickjs::{Ctx, Exception, Result};

use super::{CalendarDateFields, CalendarOps, DateFields, Iso8601Calendar};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GregorianCalendar;

impl DateFields {
    fn resolve_gregorian(&self, ctx: &Ctx<'_>, original: Option<&Date>) -> Result<Date> {
        let era_year = match (self.era.as_deref(), self.era_year) {
            (Some(era), Some(year)) => Some(match era {
                "ce" | "ad" => year,
                "bce" | "bc" => 1_i32
                    .checked_sub(year)
                    .or_throw_range(ctx, "eraYear out of range")?,
                _ => return Err(Exception::throw_range(ctx, "Invalid Gregorian era")),
            }),
            (None, None) => None,
            _ => {
                return Err(Exception::throw_type(
                    ctx,
                    "era and eraYear must be provided together",
                ))
            },
        };
        if self.year.is_some() && era_year.is_some() && self.year != era_year {
            return Err(Exception::throw_range(ctx, "year and eraYear disagree"));
        }
        let year = self
            .year
            .or(era_year)
            .or_else(|| original.map(|date| i32::from(date.year())))
            .or_throw_type(ctx, "Missing year or era and eraYear")?;
        let month = self
            .iso_month(ctx)?
            .or_else(|| original.map(|date| i32::from(date.month())))
            .or_throw_type(ctx, "Missing month or monthCode")?;
        let day = self
            .day
            .or_else(|| original.map(|date| i32::from(date.day())))
            .or_throw_type(ctx, "Missing day")?;

        let year = i16::try_from(year).or_throw_range(ctx, "year out of range")?;
        let month = i8::try_from(month).or_throw_range(ctx, "month out of range")?;
        let day = i8::try_from(day).or_throw_range(ctx, "day out of range")?;
        match original {
            Some(date) => date
                .with()
                .year(year)
                .month(month)
                .day(day)
                .build()
                .or_throw_range(ctx, "Invalid Gregorian date"),
            None => Date::new(year, month, day).or_throw_range(ctx, "Invalid Gregorian date"),
        }
    }
}

impl CalendarOps for GregorianCalendar {
    fn has_era(&self) -> bool {
        true
    }

    fn date_from_fields(&self, ctx: &Ctx<'_>, fields: &DateFields) -> Result<Date> {
        fields.resolve_gregorian(ctx, None)
    }

    fn date_with_fields(&self, ctx: &Ctx<'_>, date: &Date, fields: &DateFields) -> Result<Date> {
        fields.resolve_gregorian(ctx, Some(date))
    }

    fn fields(&self, date: &Date) -> CalendarDateFields {
        let mut fields = Iso8601Calendar.fields(date);
        let year = i32::from(date.year());
        let (era, era_year) = if year > 0 {
            ("ce", year)
        } else {
            ("bce", 1 - year)
        };
        fields.era = Some(era);
        fields.era_year = Some(era_year);
        fields.week_of_year = None;
        fields.year_of_week = None;
        fields
    }

    fn month_code(&self, date: &Date) -> String {
        Iso8601Calendar.month_code(date)
    }

    fn date_add(&self, ctx: &Ctx<'_>, date: &Date, span: Span) -> Result<Date> {
        Iso8601Calendar.date_add(ctx, date, span)
    }

    fn date_subtract(&self, ctx: &Ctx<'_>, date: &Date, span: Span) -> Result<Date> {
        Iso8601Calendar.date_subtract(ctx, date, span)
    }

    fn date_until(&self, one: &Date, two: &Date) -> Span {
        Iso8601Calendar.date_until(one, two)
    }
}
