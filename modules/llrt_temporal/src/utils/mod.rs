// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
pub mod date;
pub mod date_time;
pub mod span;
pub mod time;
pub mod time_zone;
pub mod zoned;

use std::str::FromStr;

use jiff::{
    tz::{Disambiguation, OffsetConflict},
    RoundMode, Unit,
};
use llrt_utils::result::ResultExt;
use rquickjs::{prelude::Coerced, Ctx, Exception, FromJs, Result, Value};

use crate::calendar::Calendar;
use crate::types::Overflow;

const CONVERT_ERROR: &str = "Cannot convert value to object";
const CONVERT_TO_UNIT_ERROR: &str = "Cannot convert to unit";

pub(crate) fn get_string_option(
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

pub(crate) fn get_integer_option(
    ctx: &Ctx<'_>,
    options: Option<&Value<'_>>,
    name: &str,
) -> Result<Option<i64>> {
    let Some(options) = options.filter(|value| !value.is_undefined()) else {
        return Ok(None);
    };
    let obj = options.as_object().or_throw_type(ctx, CONVERT_ERROR)?;
    let value = obj.get::<_, Value>(name)?;
    if value.is_undefined() {
        return Ok(None);
    }
    Ok(Some(Coerced::<i64>::from_js(obj.ctx(), value)?.0))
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

pub(crate) fn get_unit(ctx: &Ctx<'_>, unit: &str) -> Result<Unit> {
    parse_duration_unit(unit, true, false, Unit::Day)
        .ok_or_else(|| Exception::throw_type(ctx, CONVERT_TO_UNIT_ERROR))
}

pub(crate) fn get_duration_unit(ctx: &Ctx, unit: Option<&String>) -> Result<Option<Unit>> {
    let Some(unit) = unit else {
        return Ok(None);
    };
    parse_duration_unit(unit, false, true, Unit::Year)
        .map(Some)
        .ok_or_else(|| Exception::throw_type(ctx, CONVERT_TO_UNIT_ERROR))
}

pub(crate) fn get_difference_duration_unit(
    ctx: &Ctx<'_>,
    unit: Option<String>,
    allow_auto: bool,
) -> Result<Option<Unit>> {
    let Some(unit) = unit else {
        return Ok(None);
    };
    if allow_auto && unit == "auto" {
        return Ok(None);
    }
    parse_duration_unit(&unit, true, true, Unit::Year)
        .map(Some)
        .ok_or_else(|| Exception::throw_range(ctx, CONVERT_TO_UNIT_ERROR))
}

fn parse_duration_unit(
    unit: &str,
    allow_singular: bool,
    allow_plural: bool,
    max_unit: Unit,
) -> Option<Unit> {
    let unit = match unit {
        "years" if allow_plural => Unit::Year,
        "year" if allow_singular => Unit::Year,
        "months" if allow_plural => Unit::Month,
        "month" if allow_singular => Unit::Month,
        "weeks" if allow_plural => Unit::Week,
        "week" if allow_singular => Unit::Week,
        "days" if allow_plural => Unit::Day,
        "day" if allow_singular => Unit::Day,
        "hours" if allow_plural => Unit::Hour,
        "hour" if allow_singular => Unit::Hour,
        "minutes" if allow_plural => Unit::Minute,
        "minute" if allow_singular => Unit::Minute,
        "seconds" if allow_plural => Unit::Second,
        "second" if allow_singular => Unit::Second,
        "milliseconds" if allow_plural => Unit::Millisecond,
        "millisecond" if allow_singular => Unit::Millisecond,
        "microseconds" if allow_plural => Unit::Microsecond,
        "microsecond" if allow_singular => Unit::Microsecond,
        "nanoseconds" if allow_plural => Unit::Nanosecond,
        "nanosecond" if allow_singular => Unit::Nanosecond,
        _ => return None,
    };
    (unit <= max_unit).then_some(unit)
}

pub(crate) fn get_round_mode(ctx: &Ctx, mode: Option<&String>) -> Result<RoundMode> {
    let mode = mode.map(String::as_str).unwrap_or("halfExpand");
    parse_round_mode(mode).ok_or_else(|| Exception::throw_type(ctx, "Cannot convert to RoundMode"))
}

fn parse_round_mode(mode: &str) -> Option<RoundMode> {
    let mode = match mode {
        "ceil" => RoundMode::Ceil,
        "floor" => RoundMode::Floor,
        "expand" => RoundMode::Expand,
        "trunc" => RoundMode::Trunc,
        "halfCeil" => RoundMode::HalfCeil,
        "halfFloor" => RoundMode::HalfFloor,
        "halfExpand" => RoundMode::HalfExpand,
        "halfTrunc" => RoundMode::HalfTrunc,
        "halfEven" => RoundMode::HalfEven,
        _ => return None,
    };
    Some(mode)
}

pub(crate) fn parse_temporal_calendar(ctx: &Ctx<'_>, calendar: Option<String>) -> Result<Calendar> {
    let id = calendar.unwrap_or_else(|| "iso8601".into());
    Calendar::from_str(&id).map_err(|err| Exception::throw_range(ctx, &err.to_string()))
}
