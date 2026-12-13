// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use jiff::{civil::Date, Span};
use llrt_utils::result::ResultExt;
use rquickjs::{Ctx, Exception, Result};

use crate::utils::Overflow;

use super::{
    iso_date_from_fields, CalendarDateFields, CalendarOps, DateFields, Iso8601Calendar,
    ERA_YEAR_OUT_OF_RANGE, MISSING_DAY, MISSING_MONTH_OR_MONTH_CODE,
    MISSING_YEAR_OR_ERA_AND_ERA_YEAR,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GregorianCalendar;

impl DateFields {
    fn resolve_gregorian(&self, ctx: &Ctx<'_>, org: Option<&Date>, opt: Overflow) -> Result<Date> {
        let era_fields = match (self.era.as_deref(), self.era_year) {
            (Some(era), Some(year)) => Some((era, year)),
            (None, None) => None,
            _ => {
                return Err(Exception::throw_type(
                    ctx,
                    "era and eraYear must be provided together",
                ))
            },
        };
        if org.is_none() {
            if self.year.is_none() && era_fields.is_none() {
                return Err(Exception::throw_type(ctx, MISSING_YEAR_OR_ERA_AND_ERA_YEAR));
            }
            if self.month.is_none() && self.month_code.is_none() {
                return Err(Exception::throw_type(ctx, MISSING_MONTH_OR_MONTH_CODE));
            }
            if self.day.is_none() {
                return Err(Exception::throw_type(ctx, MISSING_DAY));
            }
        }
        let era_year = match era_fields {
            Some((era, year)) => Some(match era {
                "ce" | "ad" => year,
                "bce" | "bc" => 1_i32
                    .checked_sub(year)
                    .or_throw_range(ctx, ERA_YEAR_OUT_OF_RANGE)?,
                _ => return Err(Exception::throw_range(ctx, "Invalid Gregorian era")),
            }),
            None => None,
        };
        if self.year.is_some() && era_year.is_some() && self.year != era_year {
            return Err(Exception::throw_range(ctx, "year and eraYear disagree"));
        }
        let year = self
            .year
            .or(era_year)
            .or_else(|| org.map(|date| i32::from(date.year())))
            .or_throw_type(ctx, MISSING_YEAR_OR_ERA_AND_ERA_YEAR)?;
        let month = self
            .iso_month(ctx)?
            .or_else(|| org.map(|date| i32::from(date.month())))
            .or_throw_type(ctx, MISSING_MONTH_OR_MONTH_CODE)?;
        let day = self
            .day
            .or_else(|| org.map(|date| i32::from(date.day())))
            .or_throw_type(ctx, MISSING_DAY)?;

        iso_date_from_fields(ctx, year, month, day, opt)
    }
}

impl CalendarOps for GregorianCalendar {
    fn has_era(&self) -> bool {
        true
    }

    fn date_from_fields(&self, ctx: &Ctx<'_>, fields: &DateFields, opt: Overflow) -> Result<Date> {
        fields.resolve_gregorian(ctx, None, opt)
    }

    fn date_with_fields(
        &self,
        ctx: &Ctx<'_>,
        date: &Date,
        fields: &DateFields,
        opt: Overflow,
    ) -> Result<Date> {
        fields.resolve_gregorian(ctx, Some(date), opt)
    }

    fn fields(&self, ctx: &Ctx<'_>, date: &Date) -> Result<CalendarDateFields> {
        let mut fields = Iso8601Calendar.fields(ctx, date)?;
        let year = i32::from(date.year());
        let (era, era_year) = if year > 0 {
            ("ce", year)
        } else {
            ("bce", 1 - year)
        };
        fields.era = Some(era.to_owned());
        fields.era_year = Some(era_year);
        fields.week_of_year = None;
        fields.year_of_week = None;
        Ok(fields)
    }

    fn month_code(&self, date: &Date) -> String {
        Iso8601Calendar.month_code(date)
    }

    fn date_add(&self, ctx: &Ctx<'_>, date: &Date, span: Span, opt: Overflow) -> Result<Date> {
        Iso8601Calendar.date_add(ctx, date, span, opt)
    }

    fn date_subtract(&self, ctx: &Ctx<'_>, date: &Date, span: Span, opt: Overflow) -> Result<Date> {
        Iso8601Calendar.date_subtract(ctx, date, span, opt)
    }
}
