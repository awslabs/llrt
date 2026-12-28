// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use jiff::{
    fmt::temporal::{DateTimeParser, Pieces, PiecesOffset},
    tz::{Offset, TimeZone},
};
use llrt_utils::result::ResultExt;
use rquickjs::{Class, Ctx, Exception, Result, Value};

use crate::zoned_date_time::ZonedDateTime;

pub(crate) fn parse_temporal_time_zone(
    ctx: &Ctx<'_>,
    timezone: Option<&String>,
) -> Result<TimeZone> {
    let Some(s) = timezone else {
        return Ok(TimeZone::UTC);
    };

    if let Some(offset) = parse_temporal_offset(s, false) {
        return Ok(TimeZone::fixed(offset));
    }

    if let Ok(tz) = TimeZone::get(s) {
        return Ok(tz);
    }

    let pieces = Pieces::parse(s).or_throw_range(ctx, "")?;
    if let Some(tz) = pieces.to_time_zone().or_throw_range(ctx, "")? {
        return Ok(tz);
    }

    match pieces.offset() {
        Some(PiecesOffset::Zulu) => Ok(TimeZone::UTC),
        Some(PiecesOffset::Numeric(_)) => {
            let datetime = s.split('[').next().unwrap_or(s);
            let offset = datetime
                .rfind(['+', '-'])
                .map(|index| &datetime[index..])
                .and_then(|offset| parse_temporal_offset(offset, false))
                .or_throw_range(ctx, "Invalid time zone offset")?;
            Ok(TimeZone::fixed(offset))
        },
        _ => Err(Exception::throw_range(
            ctx,
            "Missing time zone in date-time string",
        )),
    }
}

pub(crate) fn parse_temporal_time_zone_value(ctx: &Ctx<'_>, value: &Value<'_>) -> Result<TimeZone> {
    if let Some(obj) = value.as_object() {
        if let Some(cls) = Class::<ZonedDateTime>::from_object(obj) {
            let zdt = cls.borrow().clone();
            return Ok(zdt.into_inner().time_zone().clone());
        }
    }

    let str = value
        .as_string()
        .and_then(|s| s.to_string().ok())
        .or_throw_type(ctx, "Cannot convert value to string")?;

    parse_temporal_time_zone(ctx, Some(&str))
}

pub(crate) fn parse_temporal_offset(s: &str, allow_seconds: bool) -> Option<Offset> {
    if !s.is_ascii() || !s.starts_with(['+', '-']) {
        return None;
    }

    let (main, fraction) = match s.split_once(['.', ',']) {
        Some((main, fraction)) => (main, Some(fraction)),
        None => (s, None),
    };
    let with_seconds = match main.len() {
        3 | 5 | 6 => false,
        7 | 9 if allow_seconds => true,
        _ => return None,
    };
    if let Some(fraction) = fraction {
        // Jiff time zones have whole-second offsets, so a nonzero fraction
        // cannot exactly match any candidate.
        if !with_seconds
            || fraction.is_empty()
            || fraction.len() > 9
            || !fraction.bytes().all(|b| b == b'0')
        {
            return None;
        }
    }
    let offset = DateTimeParser::new()
        .parse_time_zone(main)
        .ok()?
        .to_fixed_offset()
        .ok()?;
    (offset.seconds().abs() < 24 * 60 * 60).then_some(offset)
}
