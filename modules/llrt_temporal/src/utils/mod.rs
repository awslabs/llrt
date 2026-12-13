// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
pub mod date;
pub mod date_time;
pub mod date_time_round;
pub mod span;
pub mod span_round;
pub mod span_total;
pub mod time;
pub mod time_round;
pub mod time_zone;
pub mod timestamp_round;
pub mod zoned;
pub mod zoned_difference;
pub mod zoned_round;

use std::str::FromStr;

use jiff::{
    tz::{Disambiguation, OffsetConflict},
    RoundMode, Unit,
};
use llrt_utils::result::ResultExt;
use rquickjs::{prelude::Coerced, Ctx, Exception, FromJs, Result, Value};

use crate::calendar::Calendar;

const CONVERT_ERROR: &str = "Cannot convert value to object";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Overflow {
    Constrain,
    Reject,
}

fn get_string_option(
    ctx: &Ctx<'_>,
    options: Option<&Value<'_>>,
    name: &str,
) -> Result<Option<String>> {
    let Some(options) = options.filter(|value| !value.is_undefined()) else {
        return Ok(None);
    };
    let obj = options.as_object().or_throw_type(ctx, CONVERT_ERROR)?;
    let value = obj.get::<_, Value>(name)?;
    if value.is_undefined() {
        return Ok(None);
    }
    Ok(Some(Coerced::<String>::from_js(obj.ctx(), value)?.0))
}

pub(crate) fn get_overflow(ctx: &Ctx<'_>, options: Option<&Value<'_>>) -> Result<Overflow> {
    match get_string_option(ctx, options, "overflow")?.as_deref() {
        None | Some("constrain") => Ok(Overflow::Constrain),
        Some("reject") => Ok(Overflow::Reject),
        _ => Err(Exception::throw_range(ctx, "Invalid overflow option")),
    }
}

pub(crate) fn get_disambiguation(
    ctx: &Ctx<'_>,
    options: Option<&Value<'_>>,
) -> Result<Disambiguation> {
    match get_string_option(ctx, options, "disambiguation")?.as_deref() {
        None | Some("compatible") => Ok(Disambiguation::Compatible),
        Some("earlier") => Ok(Disambiguation::Earlier),
        Some("later") => Ok(Disambiguation::Later),
        Some("reject") => Ok(Disambiguation::Reject),
        _ => Err(Exception::throw_range(ctx, "Invalid disambiguation option")),
    }
}

pub(crate) fn get_offset_conflict(
    ctx: &Ctx<'_>,
    options: Option<&Value<'_>>,
    default: OffsetConflict,
) -> Result<OffsetConflict> {
    match get_string_option(ctx, options, "offset")?.as_deref() {
        None => Ok(default),
        Some("prefer") => Ok(OffsetConflict::PreferOffset),
        Some("ignore") => Ok(OffsetConflict::AlwaysTimeZone),
        Some("use") => Ok(OffsetConflict::AlwaysOffset),
        Some("reject") => Ok(OffsetConflict::Reject),
        _ => Err(Exception::throw_range(ctx, "Invalid offset option")),
    }
}

pub(crate) trait RoundBuilder: Sized {
    fn new() -> Self;
    fn smallest(self, unit: Unit) -> Self;
    fn mode(self, mode: RoundMode) -> Self;
    fn increment(self, increment: i64) -> Self;
}

pub(crate) struct RoundOption<T> {
    inner: T,
}

impl<T: RoundBuilder> RoundOption<T> {
    pub(crate) fn from_value(ctx: &Ctx<'_>, value: &Value<'_>) -> Result<Self> {
        if let Some(obj) = value.as_object() {
            let unit = obj
                .get::<_, String>("smallestUnit")
                .or_throw_range(ctx, "")?;
            let mode = obj.get::<_, String>("roundingMode").ok();
            let increment = obj.get::<_, i64>("roundingIncrement").ok();
            let round = Self::from(ctx, &unit, mode.as_ref(), &increment)?;
            return Ok(Self { inner: round });
        }

        let unit = value
            .as_string()
            .and_then(|s| s.to_string().ok())
            .or_throw_type(ctx, "Cannot convert value to string")?;
        let round = Self::from(ctx, &unit, None, &None)?;
        Ok(Self { inner: round })
    }

    pub(crate) fn into_inner(self) -> T {
        self.inner
    }

    fn from(ctx: &Ctx, unit: &str, mode: Option<&String>, increment: &Option<i64>) -> Result<T> {
        let unit = get_unit(ctx, unit).or_throw_range(ctx, "")?;
        let mode = get_round_mode(ctx, mode)?;
        let increment = increment.unwrap_or(1);
        Ok(T::new().smallest(unit).mode(mode).increment(increment))
    }
}

pub(super) fn get_unit(ctx: &Ctx, unit: &str) -> Result<Unit> {
    let unit = match unit {
        "day" => Unit::Day,
        "hour" => Unit::Hour,
        "minute" => Unit::Minute,
        "second" => Unit::Second,
        "millisecond" => Unit::Millisecond,
        "microsecond" => Unit::Microsecond,
        "nanosecond" => Unit::Nanosecond,
        _ => return Err(Exception::throw_type(ctx, "Cannot convert to unit")),
    };
    Ok(unit)
}

pub(super) fn get_duration_unit(ctx: &Ctx, unit: Option<&String>) -> Result<Option<Unit>> {
    let Some(unit) = unit else {
        return Ok(None);
    };
    let unit = match unit.as_str() {
        "years" => Unit::Year,
        "months" => Unit::Month,
        "weeks" => Unit::Week,
        "days" => Unit::Day,
        "hours" => Unit::Hour,
        "minutes" => Unit::Minute,
        "seconds" => Unit::Second,
        "milliseconds" => Unit::Millisecond,
        "microseconds" => Unit::Microsecond,
        "nanoseconds" => Unit::Nanosecond,
        _ => return Err(Exception::throw_type(ctx, "Cannot convert to unit")),
    };
    Ok(Some(unit))
}

pub(super) fn get_round_mode(ctx: &Ctx, mode: Option<&String>) -> Result<RoundMode> {
    let mode = match mode.map(String::as_str).unwrap_or("halfExpand") {
        "ceil" => RoundMode::Ceil,
        "floor" => RoundMode::Floor,
        "expand" => RoundMode::Expand,
        "trunc" => RoundMode::Trunc,
        "halfCeil" => RoundMode::HalfCeil,
        "halfFloor" => RoundMode::HalfFloor,
        "halfExpand" => RoundMode::HalfExpand,
        "halfTrunc" => RoundMode::HalfTrunc,
        "halfEven" => RoundMode::HalfEven,
        _ => return Err(Exception::throw_type(ctx, "Cannot convert to RoundMode")),
    };
    Ok(mode)
}

pub(crate) fn parse_temporal_calendar(ctx: &Ctx<'_>, calendar: Option<String>) -> Result<Calendar> {
    let id = calendar.unwrap_or_else(|| "iso8601".into());
    Calendar::from_str(&id).map_err(|err| Exception::throw_range(ctx, &err.to_string()))
}
