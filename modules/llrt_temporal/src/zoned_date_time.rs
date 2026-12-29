// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use std::cmp::Ordering;

use jiff::{
    civil::Date,
    fmt::temporal::DateTimeParser,
    tz::{OffsetConflict, TimeZone, TimeZoneTransition},
    SignedDuration, Timestamp, ZonedDateTime as Zoned, ZonedDateTimeDifference as ZonedDifference,
};
use llrt_utils::result::ResultExt;
use rquickjs::{
    atom::PredefinedAtom, class::Trace, prelude::Opt, BigInt, Class, Ctx, Exception, JsLifetime,
    Object, Result, Value,
};

use crate::utils::span::SpanExt;
use crate::utils::time_zone::parse_temporal_time_zone;
use crate::utils::zoned::ZonedExt;
use crate::utils::zoned_difference::ZonedDifferenceExt;
use crate::utils::zoned_round::ZonedRoundOption;
use crate::utils::{
    get_disambiguation, get_offset_conflict, get_overflow, parse_temporal_calendar,
};

use super::calendar::{split_calendar_annotation, Calendar, CalendarDateFields, CalendarOps};
use super::duration::Duration;
use super::extract_bigint_or_number;
use super::instant::Instant;
use super::plain_date::PlainDate;
use super::plain_date_time::PlainDateTime;
use super::plain_time::PlainTime;

#[derive(Clone, JsLifetime, Trace)]
#[rquickjs::class]
pub(crate) struct ZonedDateTime {
    #[qjs(skip_trace)]
    inner: Zoned,
    #[qjs(skip_trace)]
    ca: Calendar,
}

#[rquickjs::methods(rename_all = "camelCase")]
impl ZonedDateTime {
    #[qjs(constructor)]
    fn new(ctx: Ctx<'_>, nanos: Value<'_>, tz: Opt<String>, ca: Opt<String>) -> Result<Self> {
        Self::from_epoch_nanoseconds(&ctx, &nanos, tz.0.as_ref(), ca.0.as_ref())
    }

    #[qjs(static)]
    fn compare(ctx: Ctx<'_>, datetime1: Value<'_>, datetime2: Value<'_>) -> Result<i8> {
        let zdt1 = Self::from(ctx.clone(), datetime1, Opt(None))?;
        let zdt2 = Self::from(ctx.clone(), datetime2, Opt(None))?;
        Ok(match zdt1.inner.cmp(&zdt2.inner) {
            Ordering::Less => -1,
            Ordering::Equal => 0,
            Ordering::Greater => 1,
        })
    }

    #[qjs(static)]
    fn from(ctx: Ctx<'_>, info: Value<'_>, options: Opt<Value<'_>>) -> Result<Self> {
        if let Some(obj) = info.as_object() {
            return Self::from_object(&ctx, obj, options.0.as_ref());
        }

        let str = info
            .as_string()
            .and_then(|s| s.to_string().ok())
            .or_throw_type(&ctx, "Cannot convert value to string")?;

        Self::from_str(&ctx, &str, options.0.as_ref())
    }

    fn add(&self, ctx: Ctx<'_>, duration: Value<'_>, options: Opt<Value<'_>>) -> Result<Self> {
        let duration = Duration::from_value(&ctx, &duration)?;
        let span = duration.into_inner();
        let overflow = get_overflow(&ctx, options.0.as_ref())?;
        let date = self
            .get_ops()
            .date_add(&ctx, &self.inner.date(), span.date_part(), overflow)?;
        let zoned = with_calendar_date(&ctx, &self.inner, &date)?
            .checked_add(span.time_part())
            .or_throw_range(&ctx, "")?;
        let ca = self.ca.clone();
        Ok(Self { inner: zoned, ca })
    }

    fn equals(&self, ctx: Ctx<'_>, other: Value<'_>) -> Result<bool> {
        let other = Self::from(ctx, other, Opt(None))?;
        Ok(self.inner.timestamp() == other.inner.timestamp()
            && self.inner.time_zone().primary_iana_name()
                == other.inner.time_zone().primary_iana_name()
            && self.ca == other.ca)
    }

    #[qjs(rename = "getTimeZoneTransition")]
    fn get_tz_transition<'js>(&self, ctx: Ctx<'js>, options: Value<'_>) -> Result<Value<'js>> {
        let tz = self.inner.time_zone();
        let ts = self.inner.timestamp();
        let timestamp = match get_timezone_direction(&ctx, &options)? {
            Direction::Next => find_offset_transition(&ctx, tz, tz.following(ts)),
            Direction::Previous => find_offset_transition(&ctx, tz, tz.preceding(ts)),
        }?;
        let Some(timestamp) = timestamp else {
            return Ok(Value::new_null(ctx.clone()));
        };
        let zoned = timestamp.to_zoned_datetime(tz.clone());
        let ca = self.ca.clone();
        Self::new_instance(&ctx, zoned, ca)
    }

    fn round(&self, ctx: Ctx<'_>, options: Value<'_>) -> Result<Self> {
        let round = ZonedRoundOption::from_value(&ctx, &options)?;
        let round = round.into_inner();
        let zoned = self.inner.round(round).or_throw_range(&ctx, "")?;
        let ca = self.ca.clone();
        Ok(Self { inner: zoned, ca })
    }

    fn since(&self, ctx: Ctx<'_>, other: &Self, opt: Opt<Value<'_>>) -> Result<Duration> {
        let span = if let Some(ref opt) = opt.0 {
            let diff = ZonedDifference::from_value(&ctx, &other.inner, opt)?;
            self.inner.since(diff).or_throw_range(&ctx, "")?
        } else {
            self.inner.clone() - other.inner.clone()
        };
        Ok(Duration::new_object(span))
    }

    fn start_of_day(&self, ctx: Ctx<'_>) -> Result<Self> {
        let zoned = self.inner.start_of_day().or_throw_range(&ctx, "")?;
        let ca = self.ca.clone();
        Ok(Self { inner: zoned, ca })
    }

    fn subtract(&self, ctx: Ctx<'_>, duration: Value<'_>, options: Opt<Value<'_>>) -> Result<Self> {
        let duration = Duration::from_value(&ctx, &duration)?;
        let span = duration.into_inner();
        let overflow = get_overflow(&ctx, options.0.as_ref())?;
        let date =
            self.get_ops()
                .date_subtract(&ctx, &self.inner.date(), span.date_part(), overflow)?;
        let zoned = with_calendar_date(&ctx, &self.inner, &date)?
            .checked_sub(span.time_part())
            .or_throw_range(&ctx, "")?;
        let ca = self.ca.clone();
        Ok(Self { inner: zoned, ca })
    }

    fn to_instant(&self) -> Instant {
        Instant::from_zoned(&self.inner)
    }

    #[allow(clippy::inherent_to_string)]
    #[qjs(rename = PredefinedAtom::ToJSON)]
    fn to_json(&self) -> String {
        self.inner.to_string()
    }

    pub(crate) fn to_plain_date(&self) -> PlainDate {
        let date = self.inner.date();
        let ca = self.ca.clone();
        PlainDate::new_object(date, ca)
    }

    pub(crate) fn to_plain_date_time(&self) -> PlainDateTime {
        let dt = self.inner.datetime();
        let ca = self.ca.clone();
        PlainDateTime::new_object(dt, ca)
    }

    pub(crate) fn to_plain_time(&self) -> PlainTime {
        let time = self.inner.time();
        PlainTime::new_object(time)
    }

    #[allow(clippy::inherent_to_string)]
    #[qjs(rename = PredefinedAtom::ToString)]
    fn to_string(&self) -> String {
        self.inner.to_string()
    }

    fn until(&self, ctx: Ctx<'_>, other: &Self, opt: Opt<Value<'_>>) -> Result<Duration> {
        let span = if let Some(ref opt) = opt.0 {
            let diff = ZonedDifference::from_value(&ctx, &other.inner, opt)?;
            self.inner.until(diff).or_throw_range(&ctx, "")?
        } else {
            other.inner.clone() - self.inner.clone()
        };
        Ok(Duration::new_object(span))
    }

    fn value_of(&self, ctx: Ctx<'_>) -> Result<()> {
        Err(Exception::throw_type(
            &ctx,
            "can't convert ZonedDateTime to primitive type",
        ))
    }

    fn with(&self, ctx: Ctx<'_>, info: Value<'_>, options: Opt<Value<'_>>) -> Result<Self> {
        let zoned = self
            .inner
            .zoned_with_calendar(&ctx, &info, &self.ca, options.0.as_ref())?;
        let ca = self.ca.clone();
        Ok(Self { inner: zoned, ca })
    }

    fn with_calendar(&self, ctx: Ctx<'_>, calendar: Value<'_>) -> Result<Self> {
        let zoned = self.inner.clone();
        let ca = Calendar::from_value(&ctx, &calendar)?;
        Ok(Self { inner: zoned, ca })
    }

    fn with_plain_time(&self, ctx: Ctx<'_>, time: Opt<Value<'_>>) -> Result<Self> {
        let Some(value) = time.0.filter(|value| !value.is_undefined()) else {
            return self.start_of_day(ctx);
        };
        let pt = PlainTime::from(ctx.clone(), value, Opt(None))?;
        let zoned = self
            .inner
            .date()
            .to_datetime(pt.into_inner())
            .to_zoned_datetime(self.inner.time_zone().clone())
            .or_throw_range(&ctx, "")?;
        let ca = self.ca.clone();
        Ok(Self { inner: zoned, ca })
    }

    fn with_time_zone(&self, ctx: Ctx<'_>, tz: String) -> Result<Self> {
        let tz = parse_temporal_time_zone(&ctx, Some(&tz))?;
        let zoned = self.inner.with_time_zone(tz);
        let ca = self.ca.clone();
        Ok(Self { inner: zoned, ca })
    }

    #[qjs(get)]
    fn calendar_id(&self) -> &'static str {
        self.ca.id()
    }

    #[qjs(get)]
    fn day(&self, ctx: Ctx<'_>) -> Result<i8> {
        Ok(self.get_date_fields(&ctx)?.day)
    }

    #[qjs(get)]
    fn day_of_week(&self, ctx: Ctx<'_>) -> Result<i8> {
        Ok(self.get_date_fields(&ctx)?.day_of_week)
    }

    #[qjs(get)]
    fn day_of_year(&self, ctx: Ctx<'_>) -> Result<i16> {
        Ok(self.get_date_fields(&ctx)?.day_of_year)
    }

    #[qjs(get)]
    fn days_in_month(&self, ctx: Ctx<'_>) -> Result<i8> {
        Ok(self.get_date_fields(&ctx)?.days_in_month)
    }

    #[qjs(get)]
    fn days_in_week(&self, ctx: Ctx<'_>) -> Result<i8> {
        Ok(self.get_date_fields(&ctx)?.days_in_week)
    }

    #[qjs(get)]
    fn days_in_year(&self, ctx: Ctx<'_>) -> Result<i16> {
        Ok(self.get_date_fields(&ctx)?.days_in_year)
    }

    #[qjs(get)]
    fn era(&self, ctx: Ctx<'_>) -> Result<Option<String>> {
        Ok(self.get_date_fields(&ctx)?.era)
    }

    #[qjs(get)]
    fn era_year(&self, ctx: Ctx<'_>) -> Result<Option<i32>> {
        Ok(self.get_date_fields(&ctx)?.era_year)
    }

    #[qjs(get)]
    fn epoch_milliseconds(&self) -> i64 {
        self.inner.timestamp().as_millisecond()
    }

    #[qjs(get)]
    fn epoch_nanoseconds<'js>(&self, ctx: Ctx<'js>) -> Result<BigInt<'js>> {
        let ns = self.inner.timestamp().as_nanosecond();
        let ns = ns.try_into().or_throw_range(&ctx, "")?;
        BigInt::from_i64(ctx, ns)
    }

    #[qjs(get)]
    fn hour(&self) -> i8 {
        self.inner.hour()
    }

    #[qjs(get)]
    fn hours_in_day(&self, ctx: Ctx<'_>) -> Result<f64> {
        let start = self.inner.start_of_day().or_throw_range(&ctx, "")?;
        let tomorrow = self.inner.date().tomorrow().or_throw_range(&ctx, "")?;
        let tz = self.inner.time_zone().clone();
        let end = tomorrow.to_zoned_datetime(tz).or_throw_range(&ctx, "")?;
        let nanos = end.timestamp().as_nanosecond() - start.timestamp().as_nanosecond();
        Ok(nanos as f64 / 3_600_000_000_000.0)
    }

    #[qjs(get)]
    fn in_leap_year(&self, ctx: Ctx<'_>) -> Result<bool> {
        Ok(self.get_date_fields(&ctx)?.in_leap_year)
    }

    #[qjs(get)]
    fn microsecond(&self) -> i16 {
        self.inner.microsecond()
    }

    #[qjs(get)]
    fn millisecond(&self) -> i16 {
        self.inner.millisecond()
    }

    #[qjs(get)]
    fn minute(&self) -> i8 {
        self.inner.minute()
    }

    #[qjs(get)]
    fn month(&self, ctx: Ctx<'_>) -> Result<i8> {
        Ok(self.get_date_fields(&ctx)?.month)
    }

    #[qjs(get)]
    fn month_code(&self) -> Result<String> {
        Ok(self.get_ops().month_code(&self.inner.date()))
    }

    #[qjs(get)]
    fn months_in_year(&self, ctx: Ctx<'_>) -> Result<i8> {
        Ok(self.get_date_fields(&ctx)?.months_in_year)
    }

    #[qjs(get)]
    fn nanosecond(&self) -> i16 {
        self.inner.nanosecond()
    }

    #[qjs(get)]
    fn offset(&self) -> String {
        let offset = self.inner.offset().to_string();
        match offset.len() {
            3 => [&offset, ":00"].concat(),
            _ => offset.to_string(),
        }
    }

    #[qjs(get)]
    fn offset_nanoseconds(&self) -> i64 {
        i64::from(self.inner.offset().seconds()) * 1_000_000_000
    }

    #[qjs(get)]
    fn second(&self) -> i8 {
        self.inner.second()
    }

    #[qjs(get)]
    fn time_zone_id(&self) -> String {
        let tz = self.inner.time_zone();
        if let Some(name) = tz.iana_name() {
            return name.to_string();
        }
        if tz.to_fixed_offset().is_ok() {
            return self.offset();
        }
        "Etc/Unknown".to_string()
    }

    #[qjs(get)]
    fn week_of_year(&self, ctx: Ctx<'_>) -> Result<Option<i8>> {
        Ok(self.get_date_fields(&ctx)?.week_of_year)
    }

    #[qjs(get)]
    fn year(&self, ctx: Ctx<'_>) -> Result<i32> {
        Ok(self.get_date_fields(&ctx)?.year)
    }

    #[qjs(get)]
    fn year_of_week(&self, ctx: Ctx<'_>) -> Result<Option<i16>> {
        Ok(self.get_date_fields(&ctx)?.year_of_week)
    }

    #[qjs(prop, rename = PredefinedAtom::SymbolToStringTag, configurable)]
    fn to_string_tag() -> &'static str {
        "Temporal.ZonedDateTime"
    }
}

impl ZonedDateTime {
    pub(crate) fn calendar(&self) -> &Calendar {
        &self.ca
    }

    fn from_epoch_nanoseconds(
        ctx: &Ctx<'_>,
        ns: &Value<'_>,
        tz: Option<&String>,
        ca: Option<&String>,
    ) -> Result<Self> {
        let nanos = extract_bigint_or_number(ctx, ns)?;
        Self::from_nanosecond(ctx, nanos, tz, ca)
    }

    fn from_nanosecond(
        ctx: &Ctx<'_>,
        ns: i128,
        tz: Option<&String>,
        ca: Option<&String>,
    ) -> Result<Self> {
        let ts = Timestamp::from_nanosecond(ns).or_throw_range(ctx, "")?;
        let tz = parse_temporal_time_zone(ctx, tz)?;
        let ca = parse_temporal_calendar(ctx, ca.cloned())?;
        Self::from_parts(&ts, tz, ca)
    }

    fn from_object(ctx: &Ctx<'_>, obj: &Object<'_>, options: Option<&Value<'_>>) -> Result<Self> {
        if let Some(cls) = Class::<Self>::from_object(obj) {
            let _ = get_disambiguation(ctx, options)?;
            let _ = get_offset_conflict(ctx, options, OffsetConflict::Reject)?;
            let _ = get_overflow(ctx, options)?;
            return Ok(cls.borrow().clone());
        }
        let ca = Calendar::from_object(ctx, obj)?;
        let zoned = Zoned::from_object_with_calendar(ctx, obj, &ca, options)?;
        Ok(Self { inner: zoned, ca })
    }

    pub(crate) fn from_parts(ts: &Timestamp, tz: TimeZone, ca: Calendar) -> Result<Self> {
        let zoned = ts.to_zoned_datetime(tz);
        Ok(Self { inner: zoned, ca })
    }

    pub(crate) fn from_str(ctx: &Ctx<'_>, str: &str, options: Option<&Value<'_>>) -> Result<Self> {
        let (str, ca) = split_calendar_annotation(str);
        let ca = parse_temporal_calendar(ctx, ca)?;
        let pieces = DateTimeParser::new()
            .parse_pieces(&str)
            .or_throw_range(ctx, "")?;
        let tz = pieces.to_time_zone().or_throw_range(ctx, "")?;
        let tz = tz.or_throw_range(ctx, "Cannot parse into a TimeZone")?;
        let disambiguation = get_disambiguation(ctx, options)?;
        let offset_conflict = get_offset_conflict(ctx, options, OffsetConflict::Reject)?;
        let _ = get_overflow(ctx, options)?;
        let zoned = if pieces.time().is_none() {
            pieces
                .date()
                .to_zoned_datetime(tz)
                .or_throw_range(ctx, "")?
        } else {
            DateTimeParser::new()
                .disambiguation(disambiguation)
                .offset_conflict(offset_conflict)
                .parse_zoned_datetime(&str)
                .or_throw_range(ctx, "")?
        };
        Ok(Self { inner: zoned, ca })
    }

    pub(crate) fn into_inner(self) -> Zoned {
        self.inner
    }

    fn new_instance<'js>(ctx: &Ctx<'js>, zoned: Zoned, ca: Calendar) -> Result<Value<'js>> {
        let zdt = Class::instance(ctx.clone(), Self { inner: zoned, ca })?;
        Ok(zdt.into_value())
    }

    pub(crate) fn new_object(zoned: Zoned, ca: Calendar) -> Self {
        Self { inner: zoned, ca }
    }

    fn get_ops(&self) -> &dyn CalendarOps {
        self.ca.ops()
    }

    fn get_date_fields(&self, ctx: &Ctx<'_>) -> Result<CalendarDateFields> {
        self.get_ops().fields(ctx, &self.inner.date())
    }
}

enum Direction {
    Next,
    Previous,
}

fn get_timezone_direction(ctx: &Ctx<'_>, val: &Value<'_>) -> Result<Direction> {
    fn matching(ctx: &Ctx, str: &str) -> Result<Direction> {
        match str {
            "next" => Ok(Direction::Next),
            "previous" => Ok(Direction::Previous),
            _ => Err(Exception::throw_type(ctx, "Invalid direction")),
        }
    }

    if let Some(str) = val.as_string() {
        if let Ok(v) = str.to_string() {
            return matching(ctx, v.as_str());
        }
    } else if let Some(obj) = val.as_object() {
        if let Ok(v) = obj.get::<_, String>("direction") {
            return matching(ctx, v.as_str());
        }
    }
    Err(Exception::throw_type(ctx, "Invalid direction"))
}

fn find_offset_transition<'a>(
    ctx: &Ctx<'_>,
    tz: &TimeZone,
    transitions: impl IntoIterator<Item = TimeZoneTransition<'a>>,
) -> Result<Option<Timestamp>> {
    let one_nanos = SignedDuration::from_nanos(1);
    for transition in transitions {
        let timestamp = transition.timestamp();
        let before = timestamp.checked_sub(one_nanos).or_throw_range(ctx, "")?;
        // Time zone data also lists transitions that only change the abbreviation
        // or DST flag, but Temporal only counts changes to the UTC offset.
        if tz.to_offset(before) != tz.to_offset(timestamp) {
            return Ok(Some(timestamp));
        }
    }
    Ok(None)
}

fn with_calendar_date(ctx: &Ctx<'_>, zoned: &Zoned, date: &Date) -> Result<Zoned> {
    zoned
        .with()
        .year(date.year())
        .month(date.month())
        .day(date.day())
        .build()
        .or_throw_range(ctx, "")
}
