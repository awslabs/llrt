// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use jiff::{
    civil::{DateTime, DateTimeRound, Time, TimeRound},
    RoundMode, Span, SpanRound, Timestamp, TimestampRound, Unit, ZonedDateTime as Zoned,
    ZonedDateTimeRound as ZonedRound,
};
use llrt_utils::result::ResultExt;
use rquickjs::{Ctx, Exception, Result, Value};

use crate::{
    relative_to::RelativeTo,
    utils::{get_duration_unit, get_round_mode, get_unit},
};

pub(crate) struct RoundOptions {
    largest_unit: Option<Unit>,
    smallest_unit: Option<Unit>,
    increment: i64,
    mode: RoundMode,
    relative_to: Option<RelativeTo>,
}

impl RoundOptions {
    pub(crate) fn from_value(ctx: &Ctx<'_>, value: &Value<'_>) -> Result<Self> {
        let (unit, mode, increment) = if let Some(obj) = value.as_object() {
            let unit = obj
                .get::<_, String>("smallestUnit")
                .or_throw_range(ctx, "")?;
            let mode = obj.get::<_, String>("roundingMode").ok();
            let increment = obj.get::<_, i64>("roundingIncrement").ok();
            (unit, mode, increment)
        } else {
            let unit = value
                .as_string()
                .and_then(|s| s.to_string().ok())
                .ok_or_else(|| Exception::throw_type(ctx, "Cannot convert value to string"))?;
            (unit, None, None)
        };

        Ok(Self {
            largest_unit: None,
            smallest_unit: Some(get_unit(ctx, &unit).or_throw_range(ctx, "")?),
            increment: increment.unwrap_or(1),
            mode: get_round_mode(ctx, mode.as_ref())?,
            relative_to: None,
        })
    }

    pub(crate) fn from_duration_value(ctx: &Ctx<'_>, value: &Value<'_>) -> Result<Self> {
        let (largest_unit, relative_to, increment, mode, smallest_unit) =
            if let Some(obj) = value.as_object() {
                (
                    obj.get::<_, String>("largestUnit").ok(),
                    Some(obj.get::<_, Value>("relativeTo")?),
                    obj.get::<_, i64>("roundingIncrement").ok(),
                    obj.get::<_, String>("roundingMode").ok(),
                    obj.get::<_, String>("smallestUnit").ok(),
                )
            } else {
                let unit = value.as_string().and_then(|s| s.to_string().ok());
                (None, None, None, None, unit)
            };

        Ok(Self {
            largest_unit: get_duration_unit(ctx, largest_unit.as_ref())?,
            smallest_unit: get_duration_unit(ctx, smallest_unit.as_ref())?,
            increment: increment.unwrap_or(1),
            mode: get_round_mode(ctx, mode.as_ref())?,
            relative_to: RelativeTo::from(ctx, relative_to.as_ref())?,
        })
    }

    fn required_smallest_unit(&self, ctx: &Ctx<'_>) -> Result<Unit> {
        self.smallest_unit
            .ok_or_else(|| Exception::throw_range(ctx, ""))
    }
}

impl RoundOptions {
    fn build_span_round(&self) -> SpanRound<'_> {
        let mut round = SpanRound::new().mode(self.mode).increment(self.increment);
        if let Some(largest_unit) = self.largest_unit {
            round = round.largest(largest_unit);
        }
        if let Some(smallest_unit) = self.smallest_unit {
            round = round.smallest(smallest_unit);
        }
        if self.relative_to.is_none() && self.largest_unit.is_some_and(|unit| unit < Unit::Day) {
            round = round.days_are_24_hours();
        }
        if let Some(relative) = &self.relative_to {
            round = round.relative(relative.as_relative());
        }
        round
    }

    pub(crate) fn duration_round(&self, ctx: &Ctx<'_>, span: &Span) -> Result<Span> {
        span.round(self.build_span_round()).or_throw_range(ctx, "")
    }
}

impl RoundOptions {
    fn build_date_time_round(&self, ctx: &Ctx<'_>) -> Result<DateTimeRound> {
        Ok(DateTimeRound::new()
            .smallest(self.required_smallest_unit(ctx)?)
            .mode(self.mode)
            .increment(self.increment))
    }

    pub(crate) fn date_time_round(&self, ctx: &Ctx<'_>, datetime: DateTime) -> Result<DateTime> {
        datetime
            .round(self.build_date_time_round(ctx)?)
            .or_throw_range(ctx, "")
    }
}

impl RoundOptions {
    fn build_time_round(&self, ctx: &Ctx<'_>) -> Result<TimeRound> {
        Ok(TimeRound::new()
            .smallest(self.required_smallest_unit(ctx)?)
            .mode(self.mode)
            .increment(self.increment))
    }

    pub(crate) fn time_round(&self, ctx: &Ctx<'_>, time: Time) -> Result<Time> {
        time.round(self.build_time_round(ctx)?)
            .or_throw_range(ctx, "")
    }
}

impl RoundOptions {
    fn build_timestamp_round(&self, ctx: &Ctx<'_>) -> Result<TimestampRound> {
        Ok(TimestampRound::new()
            .smallest(self.required_smallest_unit(ctx)?)
            .mode(self.mode)
            .increment(self.increment))
    }

    pub(crate) fn instant_round(&self, ctx: &Ctx<'_>, timestamp: Timestamp) -> Result<Timestamp> {
        timestamp
            .round(self.build_timestamp_round(ctx)?)
            .or_throw_range(ctx, "")
    }
}

impl RoundOptions {
    fn build_zoned_round(&self, ctx: &Ctx<'_>) -> Result<ZonedRound> {
        Ok(ZonedRound::new()
            .smallest(self.required_smallest_unit(ctx)?)
            .mode(self.mode)
            .increment(self.increment))
    }

    pub(crate) fn zoned_round(&self, ctx: &Ctx<'_>, zoned: &Zoned) -> Result<Zoned> {
        zoned
            .round(self.build_zoned_round(ctx)?)
            .or_throw_range(ctx, "")
    }
}
