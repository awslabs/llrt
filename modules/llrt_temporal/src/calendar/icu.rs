// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use icu_calendar::options::{DateAddOptions, DateFromFieldsOptions, Overflow as IcuOverflow};
use icu_calendar::types::{DateDuration, DateFields as IcuDateFields};
pub(crate) use icu_calendar::AnyCalendarKind as IcuCalendarKind;
use icu_calendar::{AnyCalendar, Date as IcuDate};
use jiff::civil::{Date, Weekday};
use jiff::{Span, SpanRelativeTo};
use jiff_icu::{ConvertFrom, ConvertTryFrom};
use llrt_utils::result::ResultExt;
use rquickjs::{Ctx, Exception, Result};

use crate::utils::span::SpanExt;
use crate::utils::Overflow;

use super::{
    CalendarDateFields, CalendarOps, DateFields, DAY_OUT_OF_RANGE, INVALID_DATE, MISSING_DAY,
    MISSING_MONTH_OR_MONTH_CODE, MISSING_YEAR_OR_ERA_AND_ERA_YEAR, MONTH_OUT_OF_RANGE,
};

const DAY_OF_YEAR_OUT_OF_RANGE: &str = "dayOfYear out of range";
const DAYS_IN_MONTH_OUT_OF_RANGE: &str = "daysInMonth out of range";
const DAYS_IN_YEAR_OUT_OF_RANGE: &str = "daysInYear out of range";
const MONTHS_IN_YEAR_OUT_OF_RANGE: &str = "monthsInYear out of range";

#[derive(Clone, Debug)]
pub(crate) struct IcuCalendar {
    calendar: AnyCalendar,
}

impl PartialEq for IcuCalendar {
    fn eq(&self, other: &Self) -> bool {
        self.calendar.kind() == other.calendar.kind()
    }
}

impl Eq for IcuCalendar {}

impl IcuCalendar {
    pub(crate) fn new(kind: IcuCalendarKind) -> Self {
        Self {
            calendar: AnyCalendar::new(kind),
        }
    }

    fn to_icu_date(&self, date: &Date) -> IcuDate<AnyCalendar> {
        IcuDate::convert_from(*date)
            .to_calendar(self.calendar.clone())
            .to_any()
    }

    fn resolve_fields(
        &self,
        ctx: &Ctx<'_>,
        fields: &DateFields,
        original: Option<&Date>,
        opt: Overflow,
    ) -> Result<Date> {
        let clamp_max = |value: i32| {
            u8::try_from(if opt == Overflow::Constrain {
                value.min(i32::from(u8::MAX))
            } else {
                value
            })
        };

        if fields.era.is_some() != fields.era_year.is_some() {
            return Err(Exception::throw_type(
                ctx,
                "era and eraYear must be provided together",
            ));
        }
        if original.is_none() {
            if fields.year.is_none() && fields.era_year.is_none() {
                return Err(Exception::throw_type(ctx, MISSING_YEAR_OR_ERA_AND_ERA_YEAR));
            }
            if fields.month.is_none() && fields.month_code.is_none() {
                return Err(Exception::throw_type(ctx, MISSING_MONTH_OR_MONTH_CODE));
            }
            if fields.day.is_none() {
                return Err(Exception::throw_type(ctx, MISSING_DAY));
            }
        }

        let original = original.map(|date| self.to_icu_date(date));
        let mut icu_fields = IcuDateFields::default();

        if let Some(year) = fields.year {
            icu_fields.extended_year = Some(year);
        } else if fields.era.is_none() {
            icu_fields.extended_year = original.as_ref().map(|date| date.year().extended_year());
        }
        icu_fields.era = fields.era.as_deref().map(str::as_bytes);
        icu_fields.era_year = fields.era_year;

        icu_fields.ordinal_month = match fields.month {
            Some(month) => Some(clamp_max(month).or_throw_range(ctx, MONTH_OUT_OF_RANGE)?),
            None => None,
        };
        icu_fields.month_code = fields.month_code.as_deref().map(str::as_bytes);
        if fields.month.is_none() && fields.month_code.is_none() {
            icu_fields.month = original.as_ref().map(|date| date.month().to_input());
        }

        icu_fields.day = match fields.day {
            Some(day) => Some(clamp_max(day).or_throw_range(ctx, DAY_OUT_OF_RANGE)?),
            None => original.as_ref().map(|date| date.day_of_month().0),
        };

        let mut options = DateFromFieldsOptions::default();
        options.overflow = Some(match opt {
            Overflow::Constrain => IcuOverflow::Constrain,
            Overflow::Reject => IcuOverflow::Reject,
        });
        let date = IcuDate::try_from_fields(icu_fields, options, self.calendar.clone())
            .or_throw_range(ctx, INVALID_DATE)?;
        Date::convert_try_from(date).or_throw_range(ctx, INVALID_DATE)
    }

    fn date_duration(ctx: &Ctx<'_>, span: Span) -> Result<DateDuration> {
        let years = u32::from(span.get_years().unsigned_abs());
        let months = span.get_months().unsigned_abs();
        let weeks = span.get_weeks().unsigned_abs();
        let signed_duration = span
            .time_part()
            .to_duration(SpanRelativeTo::days_are_24_hours())
            .or_throw_range(ctx, INVALID_DATE)?;
        let time_days =
            i32::try_from(signed_duration.as_secs() / 86_400).or_throw_range(ctx, INVALID_DATE)?;
        let days = span
            .get_days()
            .checked_add(time_days)
            .or_throw_range(ctx, INVALID_DATE)?;
        Ok(DateDuration {
            is_negative: (years != 0 || months != 0 || weeks != 0 || days != 0)
                && span.signum() < 0,
            years,
            months,
            weeks,
            days: days.unsigned_abs(),
        })
    }
}

impl CalendarOps for IcuCalendar {
    fn has_era(&self) -> bool {
        !matches!(
            self.calendar.kind(),
            IcuCalendarKind::Chinese | IcuCalendarKind::Dangi
        )
    }

    fn date_from_fields(&self, ctx: &Ctx<'_>, fields: &DateFields, opt: Overflow) -> Result<Date> {
        self.resolve_fields(ctx, fields, None, opt)
    }

    fn date_with_fields(
        &self,
        ctx: &Ctx<'_>,
        date: &Date,
        fields: &DateFields,
        opt: Overflow,
    ) -> Result<Date> {
        self.resolve_fields(ctx, fields, Some(date), opt)
    }

    fn fields(&self, ctx: &Ctx<'_>, date: &Date) -> Result<CalendarDateFields> {
        let date = self.to_icu_date(date);
        let year = date.year();
        let era_year = year.era();
        let month = date.month();
        let weekday: Weekday = ConvertFrom::convert_from(date.weekday());

        Ok(CalendarDateFields {
            era: era_year.map(|year| year.era.as_str().to_owned()),
            era_year: era_year.map(|year| year.year),
            year: year.extended_year(),
            month: i8::try_from(month.ordinal).or_throw_range(ctx, MONTH_OUT_OF_RANGE)?,
            day: i8::try_from(date.day_of_month().0).or_throw_range(ctx, DAY_OUT_OF_RANGE)?,
            day_of_week: weekday.to_monday_one_offset(),
            day_of_year: i16::try_from(date.day_of_year().0)
                .or_throw_range(ctx, DAY_OF_YEAR_OUT_OF_RANGE)?,
            days_in_week: 7,
            days_in_month: i8::try_from(date.days_in_month())
                .or_throw_range(ctx, DAYS_IN_MONTH_OUT_OF_RANGE)?,
            days_in_year: i16::try_from(date.days_in_year())
                .or_throw_range(ctx, DAYS_IN_YEAR_OUT_OF_RANGE)?,
            months_in_year: i8::try_from(date.months_in_year())
                .or_throw_range(ctx, MONTHS_IN_YEAR_OUT_OF_RANGE)?,
            week_of_year: None,
            year_of_week: None,
            in_leap_year: date.is_in_leap_year(),
        })
    }

    fn month_code(&self, date: &Date) -> String {
        self.to_icu_date(date)
            .month()
            .to_input()
            .code()
            .0
            .as_str()
            .to_owned()
    }

    fn date_add(&self, ctx: &Ctx<'_>, date: &Date, span: Span, opt: Overflow) -> Result<Date> {
        let mut options = DateAddOptions::default();
        options.overflow = Some(match opt {
            Overflow::Constrain => IcuOverflow::Constrain,
            Overflow::Reject => IcuOverflow::Reject,
        });
        let date = self
            .to_icu_date(date)
            .try_added_with_options(Self::date_duration(ctx, span)?, options)
            .or_throw_range(ctx, INVALID_DATE)?;
        Date::convert_try_from(date).or_throw_range(ctx, INVALID_DATE)
    }

    fn date_subtract(&self, ctx: &Ctx<'_>, date: &Date, span: Span, opt: Overflow) -> Result<Date> {
        self.date_add(ctx, date, span.negate(), opt)
    }
}
