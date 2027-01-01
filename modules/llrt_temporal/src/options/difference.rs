// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use std::cmp::Ordering;

use jiff::{
    civil::{Date, DateDifference, DateTime, DateTimeDifference, Time},
    RoundMode, SignedDuration, SignedDurationRound, Span, SpanRound, Unit, ZonedDateTime as Zoned,
    ZonedDateTimeDifference,
};
use llrt_utils::result::ResultExt;
use rquickjs::{Ctx, Exception, Result, Value};

use crate::calendar::{Calendar, CalendarOps};
use crate::types::{DateDifferenceSettings, Overflow};
use crate::utils::span::SpanExt;
use crate::utils::zoned::with_calendar_date;
use crate::utils::{
    get_difference_duration_unit, get_integer_option, get_round_mode, get_string_option,
};

const NANOS_PER_DAY: i64 = 86_400_000_000_000;

pub(crate) struct DifferenceOptions {
    largest_unit: Option<Unit>,
    smallest_unit: Option<Unit>,
    increment: i64,
    mode: RoundMode,
}

impl Default for DifferenceOptions {
    fn default() -> Self {
        Self {
            largest_unit: None,
            smallest_unit: None,
            increment: 1,
            mode: RoundMode::Trunc,
        }
    }
}

impl DifferenceOptions {
    pub(crate) fn from_value(ctx: &Ctx<'_>, value: Option<&Value<'_>>) -> Result<Self> {
        let Some(value) = value.filter(|value| !value.is_undefined()) else {
            return Ok(Self::default());
        };
        let largest_unit = get_difference_duration_unit(
            ctx,
            get_string_option(ctx, Some(value), "largestUnit")?,
            true,
        )?;
        let increment = get_integer_option(ctx, Some(value), "roundingIncrement")?.unwrap_or(1);
        let mode = get_string_option(ctx, Some(value), "roundingMode")?;
        let mode = mode
            .as_ref()
            .map(|mode| get_round_mode(ctx, Some(mode)))
            .unwrap_or(Ok(RoundMode::Trunc))?;
        let smallest_unit = get_difference_duration_unit(
            ctx,
            get_string_option(ctx, Some(value), "smallestUnit")?,
            false,
        )?;

        Ok(Self {
            largest_unit,
            smallest_unit,
            increment,
            mode,
        })
    }

    fn with_rounding_mode(&self, mode: RoundMode) -> Self {
        Self { mode, ..*self }
    }

    fn validate_zoned_time_zone_compatibility(
        ctx: &Ctx<'_>,
        start: &Zoned,
        end: &Zoned,
        settings: DateDifferenceSettings,
    ) -> Result<()> {
        if settings.largest_unit >= Unit::Day && start.time_zone() != end.time_zone() {
            return Err(Exception::throw_range(ctx, "Time zones do not match"));
        }
        Ok(())
    }

    fn difference_settings(
        &self,
        default_smallest: Unit,
        default_largest: Unit,
    ) -> DateDifferenceSettings {
        let smallest = self.smallest_unit.unwrap_or(default_smallest);
        DateDifferenceSettings {
            largest_unit: self.largest_unit.unwrap_or(default_largest.max(smallest)),
            smallest_unit: smallest,
            increment: self.increment,
            mode: self.mode,
        }
    }
}

impl DifferenceOptions {
    fn build_date_difference(&self, date: Date) -> DateDifference {
        let settings = self.difference_settings(Unit::Day, Unit::Day);
        DateDifference::new(date)
            .largest(settings.largest_unit)
            .smallest(settings.smallest_unit)
            .increment(settings.increment)
            .mode(settings.mode)
    }

    pub(crate) fn date_since(
        &self,
        ctx: &Ctx<'_>,
        calendar: &Calendar,
        start: &Date,
        end: &Date,
    ) -> Result<Span> {
        if calendar.uses_native_date_arithmetic() {
            return start
                .since(self.build_date_difference(*end))
                .or_throw_range(ctx, "");
        }
        let mode = reverse_rounding_mode(ctx, self.mode)?;
        self.with_rounding_mode(mode)
            .date_difference_between(ctx, calendar.ops(), start, end)
            .map(Span::negate)
    }

    pub(crate) fn date_until(
        &self,
        ctx: &Ctx<'_>,
        calendar: &Calendar,
        start: &Date,
        end: &Date,
    ) -> Result<Span> {
        if calendar.uses_native_date_arithmetic() {
            return start
                .until(self.build_date_difference(*end))
                .or_throw_range(ctx, "");
        }
        self.date_difference_between(ctx, calendar.ops(), start, end)
    }

    fn date_difference_between(
        &self,
        ctx: &Ctx<'_>,
        calendar: &dyn CalendarOps,
        start: &Date,
        end: &Date,
    ) -> Result<Span> {
        calendar.date_until(
            ctx,
            start,
            end,
            self.difference_settings(Unit::Day, Unit::Day),
        )
    }
}

impl DifferenceOptions {
    pub(crate) fn build_date_time_difference(&self, datetime: DateTime) -> DateTimeDifference {
        let mut difference = DateTimeDifference::new(datetime)
            .increment(self.increment)
            .mode(self.mode);
        if let Some(largest_unit) = self.largest_unit {
            difference = difference.largest(largest_unit);
        }
        if let Some(smallest_unit) = self.smallest_unit {
            difference = difference.smallest(smallest_unit);
        }
        difference
    }

    pub(crate) fn date_time_since(
        &self,
        ctx: &Ctx<'_>,
        calendar: &Calendar,
        start: DateTime,
        end: DateTime,
    ) -> Result<Span> {
        let settings = self.difference_settings(Unit::Nanosecond, Unit::Day);
        if settings.largest_unit < Unit::Day || calendar.uses_native_date_arithmetic() {
            let difference = self
                .build_date_time_difference(end)
                .largest(settings.largest_unit);
            return start.since(difference).or_throw_range(ctx, "");
        }
        let mode = reverse_rounding_mode(ctx, self.mode)?;
        self.with_rounding_mode(mode)
            .date_time_difference_between(ctx, calendar, start, end)
            .map(Span::negate)
    }

    pub(crate) fn date_time_until(
        &self,
        ctx: &Ctx<'_>,
        calendar: &Calendar,
        start: DateTime,
        end: DateTime,
    ) -> Result<Span> {
        self.date_time_difference_between(ctx, calendar, start, end)
    }

    fn date_time_difference_between(
        &self,
        ctx: &Ctx<'_>,
        calendar: &Calendar,
        start: DateTime,
        end: DateTime,
    ) -> Result<Span> {
        let settings = self.difference_settings(Unit::Nanosecond, Unit::Day);
        let difference = self
            .build_date_time_difference(end)
            .largest(settings.largest_unit);
        let difference = start.until(difference).or_throw_range(ctx, "")?;

        if settings.largest_unit < Unit::Day || calendar.uses_native_date_arithmetic() {
            return Ok(difference);
        }
        let calendar = calendar.ops();

        let start_time = time_to_nanoseconds(start.time());
        let end_time = time_to_nanoseconds(end.time());
        let mut effective_end_date = end.date();
        let mut time_difference = end_time - start_time;
        match start.cmp(&end) {
            Ordering::Less if end_time < start_time => {
                effective_end_date = calendar.date_subtract(
                    ctx,
                    &effective_end_date,
                    Span::new().days(1),
                    Overflow::Constrain,
                )?;
                time_difference += NANOS_PER_DAY;
            },
            Ordering::Greater if end_time > start_time => {
                effective_end_date = calendar.date_add(
                    ctx,
                    &effective_end_date,
                    Span::new().days(1),
                    Overflow::Constrain,
                )?;
                time_difference -= NANOS_PER_DAY;
            },
            _ => {},
        }

        let (date_smallest_unit, date_increment, date_mode) =
            date_rounding_settings(settings.smallest_unit, settings.increment, settings.mode);
        let date_difference = calendar.date_until(
            ctx,
            &start.date(),
            &effective_end_date,
            DateDifferenceSettings {
                smallest_unit: date_smallest_unit,
                increment: date_increment,
                mode: date_mode,
                ..settings
            },
        )?;
        let time_difference = if settings.smallest_unit < Unit::Day {
            round_time_difference(
                ctx,
                time_difference,
                settings.smallest_unit,
                settings.increment,
                settings.mode,
            )?
        } else {
            nanoseconds_to_span(ctx, time_difference)?
        };
        Ok(combine_date_and_time_spans(
            date_difference,
            time_difference,
        ))
    }
}

impl DifferenceOptions {
    fn build_zoned_difference<'a>(&self, zoned: &'a Zoned) -> ZonedDateTimeDifference<'a> {
        let mut difference = ZonedDateTimeDifference::new(zoned)
            .increment(self.increment)
            .mode(self.mode);
        if let Some(largest_unit) = self.largest_unit {
            difference = difference.largest(largest_unit);
        }
        if let Some(smallest_unit) = self.smallest_unit {
            difference = difference.smallest(smallest_unit);
        }
        difference
    }

    pub(crate) fn zoned_since(
        &self,
        ctx: &Ctx<'_>,
        calendar: &Calendar,
        start: &Zoned,
        end: &Zoned,
    ) -> Result<Span> {
        let settings = self.difference_settings(Unit::Nanosecond, Unit::Hour);
        Self::validate_zoned_time_zone_compatibility(ctx, start, end, settings)?;
        if settings.largest_unit < Unit::Day || calendar.uses_native_date_arithmetic() {
            return start
                .since(
                    self.build_zoned_difference(end)
                        .largest(settings.largest_unit),
                )
                .or_throw_range(ctx, "");
        }
        let mode = reverse_rounding_mode(ctx, self.mode)?;
        self.with_rounding_mode(mode)
            .zoned_difference_between(ctx, calendar, start, end)
            .map(Span::negate)
    }

    pub(crate) fn zoned_until(
        &self,
        ctx: &Ctx<'_>,
        calendar: &Calendar,
        start: &Zoned,
        end: &Zoned,
    ) -> Result<Span> {
        let settings = self.difference_settings(Unit::Nanosecond, Unit::Hour);
        Self::validate_zoned_time_zone_compatibility(ctx, start, end, settings)?;
        self.zoned_difference_between(ctx, calendar, start, end)
    }

    fn zoned_difference_between(
        &self,
        ctx: &Ctx<'_>,
        calendar: &Calendar,
        start: &Zoned,
        end: &Zoned,
    ) -> Result<Span> {
        let settings = self.difference_settings(Unit::Nanosecond, Unit::Hour);
        let difference = self
            .build_zoned_difference(end)
            .largest(settings.largest_unit);
        let difference = start.until(difference).or_throw_range(ctx, "")?;
        if settings.largest_unit < Unit::Day || calendar.uses_native_date_arithmetic() {
            return Ok(difference);
        }
        let calendar = calendar.ops();

        let start_date = start.date();
        let mut effective_end_date = end.date();
        let mut date_difference = calendar.date_until(
            ctx,
            &start_date,
            &effective_end_date,
            DateDifferenceSettings {
                largest_unit: settings.largest_unit,
                smallest_unit: Unit::Day,
                increment: 1,
                mode: RoundMode::Trunc,
            },
        )?;
        let mut anchor_date = calendar.date_add(
            ctx,
            &start_date,
            date_difference.date_part(),
            Overflow::Constrain,
        )?;
        let mut anchor = with_calendar_date(ctx, start, &anchor_date)?;
        match start.timestamp().cmp(&end.timestamp()) {
            Ordering::Less if anchor.timestamp() > end.timestamp() => {
                effective_end_date = calendar.date_subtract(
                    ctx,
                    &effective_end_date,
                    Span::new().days(1),
                    Overflow::Constrain,
                )?;
            },
            Ordering::Greater if anchor.timestamp() < end.timestamp() => {
                effective_end_date = calendar.date_add(
                    ctx,
                    &effective_end_date,
                    Span::new().days(1),
                    Overflow::Constrain,
                )?;
            },
            _ => {},
        }

        let (date_smallest_unit, date_increment, date_mode) =
            date_rounding_settings(settings.smallest_unit, settings.increment, settings.mode);
        date_difference = calendar.date_until(
            ctx,
            &start_date,
            &effective_end_date,
            DateDifferenceSettings {
                smallest_unit: date_smallest_unit,
                increment: date_increment,
                mode: date_mode,
                ..settings
            },
        )?;
        anchor_date = calendar.date_add(
            ctx,
            &start_date,
            date_difference.date_part(),
            Overflow::Constrain,
        )?;
        anchor = with_calendar_date(ctx, start, &anchor_date)?;

        let time_difference = if settings.smallest_unit < Unit::Day {
            let nanoseconds = end.timestamp().as_nanosecond() - anchor.timestamp().as_nanosecond();
            let nanoseconds = i64::try_from(nanoseconds)
                .or_throw_range(ctx, "Zoned date-time difference out of range")?;
            round_time_difference(
                ctx,
                nanoseconds,
                settings.smallest_unit,
                settings.increment,
                settings.mode,
            )?
        } else {
            Span::new()
        };
        Ok(combine_date_and_time_spans(
            date_difference,
            time_difference,
        ))
    }
}

fn date_rounding_settings(
    smallest: Unit,
    increment: i64,
    mode: RoundMode,
) -> (Unit, i64, RoundMode) {
    if smallest < Unit::Day {
        (Unit::Day, 1, RoundMode::Trunc)
    } else {
        (smallest, increment, mode)
    }
}

fn time_to_nanoseconds(time: Time) -> i64 {
    i64::from(time.hour()) * 3_600_000_000_000
        + i64::from(time.minute()) * 60_000_000_000
        + i64::from(time.second()) * 1_000_000_000
        + i64::from(time.millisecond()) * 1_000_000
        + i64::from(time.microsecond()) * 1_000
        + i64::from(time.nanosecond())
}

fn combine_date_and_time_spans(date: Span, time: Span) -> Span {
    Span::new()
        .years(i64::from(date.get_years()))
        .months(i64::from(date.get_months()))
        .weeks(i64::from(date.get_weeks()))
        .days(i64::from(date.get_days()))
        .hours(i64::from(time.get_hours()))
        .minutes(time.get_minutes())
        .seconds(time.get_seconds())
        .milliseconds(time.get_milliseconds())
        .microseconds(time.get_microseconds())
        .nanoseconds(time.get_nanoseconds())
}

fn nanoseconds_to_span(ctx: &Ctx<'_>, nanoseconds: i64) -> Result<Span> {
    signed_duration_to_span(ctx, SignedDuration::from_nanos(nanoseconds))
}

fn signed_duration_to_span(ctx: &Ctx<'_>, duration: SignedDuration) -> Result<Span> {
    let span = Span::try_from(duration).or_throw_range(ctx, "")?;
    let soan_round = SpanRound::new()
        .largest(Unit::Hour)
        .smallest(Unit::Nanosecond);
    span.round(soan_round).or_throw_range(ctx, "")
}

fn round_time_difference(
    ctx: &Ctx<'_>,
    value: i64,
    unit: Unit,
    increment: i64,
    mode: RoundMode,
) -> Result<Span> {
    let duration_round = SignedDurationRound::new()
        .smallest(unit)
        .increment(increment)
        .mode(mode);
    let duration = SignedDuration::from_nanos(value)
        .round(duration_round)
        .or_throw_range(ctx, "")?;
    signed_duration_to_span(ctx, duration)
}

fn reverse_rounding_mode(ctx: &Ctx<'_>, mode: RoundMode) -> Result<RoundMode> {
    match mode {
        RoundMode::Ceil => Ok(RoundMode::Floor),
        RoundMode::Floor => Ok(RoundMode::Ceil),
        RoundMode::HalfCeil => Ok(RoundMode::HalfFloor),
        RoundMode::HalfFloor => Ok(RoundMode::HalfCeil),
        mode @ (RoundMode::Expand
        | RoundMode::Trunc
        | RoundMode::HalfExpand
        | RoundMode::HalfTrunc
        | RoundMode::HalfEven) => Ok(mode),
        _ => Err(Exception::throw_range(ctx, "Invalid rounding mode")),
    }
}
