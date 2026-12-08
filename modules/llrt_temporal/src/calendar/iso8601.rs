// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use jiff::{civil::Date, Span};
use llrt_utils::result::ResultExt;
use rquickjs::{Ctx, Result};

use crate::utils::Overflow;

use super::{
    iso_date_from_fields, CalendarDateFields, CalendarOps, DateFields, MISSING_DAY,
    MISSING_MONTH_OR_MONTH_CODE, MISSING_YEAR,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Iso8601Calendar;

impl CalendarOps for Iso8601Calendar {
    fn date_from_fields(&self, ctx: &Ctx<'_>, fields: &DateFields, opt: Overflow) -> Result<Date> {
        let year = fields.year.or_throw_type(ctx, MISSING_YEAR)?;
        let month = fields
            .iso_month(ctx)?
            .or_throw_type(ctx, MISSING_MONTH_OR_MONTH_CODE)?;
        let day = fields.day.or_throw_type(ctx, MISSING_DAY)?;
        iso_date_from_fields(ctx, year, month, day, opt)
    }

    fn date_with_fields(
        &self,
        ctx: &Ctx<'_>,
        date: &Date,
        fields: &DateFields,
        opt: Overflow,
    ) -> Result<Date> {
        let year = fields.year.unwrap_or(i32::from(date.year()));
        let month = fields.iso_month(ctx)?.unwrap_or(i32::from(date.month()));
        let day = fields.day.unwrap_or(i32::from(date.day()));
        iso_date_from_fields(ctx, year, month, day, opt)
    }

    fn fields(&self, _ctx: &Ctx<'_>, date: &Date) -> Result<CalendarDateFields> {
        let week_date = date.iso_week_date();
        Ok(CalendarDateFields {
            era: None,
            era_year: None,
            year: i32::from(date.year()),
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
        })
    }

    fn month_code(&self, date: &Date) -> String {
        let month = date.month() as u8;
        let mut code = String::with_capacity(3);
        code.push('M');
        code.push(char::from(b'0' + month / 10));
        code.push(char::from(b'0' + month % 10));
        code
    }

    fn date_add(&self, ctx: &Ctx<'_>, date: &Date, span: Span, opt: Overflow) -> Result<Date> {
        if opt == Overflow::Reject {
            let year_month = Span::new()
                .years(span.get_years())
                .months(span.get_months());
            let result = date.checked_add(year_month).or_throw_range(ctx, "")?;
            if result.day() != date.day() {
                return Err(rquickjs::Exception::throw_range(
                    ctx,
                    "Invalid day for month",
                ));
            }
        }
        date.checked_add(span).or_throw_range(ctx, "")
    }

    fn date_subtract(&self, ctx: &Ctx<'_>, date: &Date, span: Span, opt: Overflow) -> Result<Date> {
        self.date_add(ctx, date, span.negate(), opt)
    }
}
