// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use std::{cmp::Ordering, str::FromStr};

use jiff::{civil::DateTime, tz::TimeZone, Timestamp};
use llrt_utils::result::ResultExt;
use rquickjs::{
    atom::PredefinedAtom,
    class::Trace,
    prelude::{Opt, Rest},
    Class, Ctx, Exception, JsLifetime, Object, Result, Value,
};

use crate::options::difference::DifferenceOptions;
use crate::options::round::RoundOptions;
use crate::utils::date::fill_from_iter as fill_date_from_iter;
use crate::utils::date_time::DateTimeExt;
use crate::utils::span::SpanExt;
use crate::utils::time::fill_from_iter as fill_time_from_iter;
use crate::utils::time_zone::parse_temporal_time_zone_value;
use crate::utils::{get_disambiguation, get_overflow, parse_temporal_calendar};

use super::calendar::{split_calendar_annotation, Calendar, CalendarDateFields, CalendarOps};
use super::duration::Duration;
use super::plain_date::PlainDate;
use super::plain_time::{time_or_midnight, PlainTime};
use super::zoned_date_time::ZonedDateTime;

#[derive(Clone, JsLifetime, Trace)]
#[rquickjs::class]
pub(crate) struct PlainDateTime {
    #[qjs(skip_trace)]
    inner: DateTime,
    #[qjs(skip_trace)]
    ca: Calendar,
}

#[rquickjs::methods(rename_all = "camelCase")]
impl PlainDateTime {
    #[qjs(constructor)]
    fn new<'js>(ctx: Ctx<'js>, args: Rest<Value<'js>>) -> Result<Self> {
        let obj = Self::fill_object(&ctx, &args)?;
        let dt = DateTime::from_object(&ctx, &obj)?;
        let ca = Calendar::from_object(&ctx, &obj)?;
        Ok(Self { inner: dt, ca })
    }

    #[qjs(static)]
    fn compare(ctx: Ctx<'_>, datetime1: Value<'_>, datetime2: Value<'_>) -> Result<i8> {
        let pdt1 = Self::from(ctx.clone(), datetime1, Opt(None))?;
        let pdt2 = Self::from(ctx.clone(), datetime2, Opt(None))?;
        Ok(match pdt1.inner.cmp(&pdt2.inner) {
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
        let dt = DateTime::from_parts(date, self.inner.time())
            .checked_add(span.time_part())
            .or_throw_range(&ctx, "")?;
        let ca = self.ca.clone();
        Ok(Self { inner: dt, ca })
    }

    fn equals(&self, ctx: Ctx<'_>, other: Value<'_>) -> Result<bool> {
        let other = Self::from(ctx, other, Opt(None))?;
        Ok(self.inner == other.inner && self.ca == other.ca)
    }

    fn round(&self, ctx: Ctx<'_>, options: Value<'_>) -> Result<Self> {
        let options = RoundOptions::from_value(&ctx, &options)?;
        let dt = options.date_time_round(&ctx, self.inner)?;
        let ca = self.ca.clone();
        Ok(Self { inner: dt, ca })
    }

    fn since(&self, ctx: Ctx<'_>, other: Value<'_>, options: Opt<Value<'_>>) -> Result<Duration> {
        let other = Self::from(ctx.clone(), other, Opt(None))?;
        if self.ca != other.ca {
            return Err(Exception::throw_range(&ctx, "Calendars do not match"));
        }
        let options = DifferenceOptions::from_value(&ctx, options.0.as_ref())?;
        let span = options.date_time_since(&ctx, &self.ca, self.inner, other.inner)?;
        Ok(Duration::new_object(span))
    }

    fn subtract(&self, ctx: Ctx<'_>, duration: Value<'_>, options: Opt<Value<'_>>) -> Result<Self> {
        let duration = Duration::from_value(&ctx, &duration)?;
        let span = duration.into_inner();
        let overflow = get_overflow(&ctx, options.0.as_ref())?;
        let date =
            self.get_ops()
                .date_subtract(&ctx, &self.inner.date(), span.date_part(), overflow)?;
        let dt = DateTime::from_parts(date, self.inner.time())
            .checked_sub(span.time_part())
            .or_throw_range(&ctx, "")?;
        let ca = self.ca.clone();
        Ok(Self { inner: dt, ca })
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

    pub(crate) fn to_plain_time(&self) -> PlainTime {
        let time = self.inner.time();
        PlainTime::new_object(time)
    }

    #[allow(clippy::inherent_to_string)]
    #[qjs(rename = PredefinedAtom::ToString)]
    fn to_string(&self) -> String {
        self.inner.to_string()
    }

    fn to_zoned_date_time(
        &self,
        ctx: Ctx<'_>,
        tz: Value<'_>,
        options: Opt<Value<'_>>,
    ) -> Result<ZonedDateTime> {
        let tz = parse_temporal_time_zone_value(&ctx, &tz)?;
        let disambiguation = get_disambiguation(&ctx, options.0.as_ref())?;
        let zoned = tz
            .into_ambiguous_zoned_datetime(self.inner)
            .disambiguate(disambiguation)
            .or_throw_range(&ctx, "")?;
        let ca = self.ca.clone();
        Ok(ZonedDateTime::new_object(zoned, ca))
    }

    fn until(&self, ctx: Ctx<'_>, other: Value<'_>, options: Opt<Value<'_>>) -> Result<Duration> {
        let other = Self::from(ctx.clone(), other, Opt(None))?;
        if self.ca != other.ca {
            return Err(Exception::throw_range(&ctx, "Calendars do not match"));
        }
        let options = DifferenceOptions::from_value(&ctx, options.0.as_ref())?;
        let span = options.date_time_until(&ctx, &self.ca, self.inner, other.inner)?;
        Ok(Duration::new_object(span))
    }

    fn value_of(&self, ctx: Ctx<'_>) -> Result<()> {
        Err(Exception::throw_type(
            &ctx,
            "can't convert PlainDateTime to primitive type",
        ))
    }

    fn with(&self, ctx: Ctx<'_>, info: Value<'_>, options: Opt<Value<'_>>) -> Result<Self> {
        let dt = self
            .inner
            .date_time_with_calendar(&ctx, &info, &self.ca, options.0.as_ref())?;
        let ca = self.ca.clone();
        Ok(Self { inner: dt, ca })
    }

    fn with_calendar(&self, ctx: Ctx<'_>, calendar: Value<'_>) -> Result<Self> {
        let dt = self.inner;
        let ca = Calendar::from_value(&ctx, &calendar)?;
        Ok(Self { inner: dt, ca })
    }

    fn with_plain_time(&self, ctx: Ctx<'_>, val: Opt<Value<'_>>) -> Result<Self> {
        let time = time_or_midnight(&ctx, val.0.as_ref())?;
        let dt = DateTime::from_parts(self.inner.date(), time);
        let ca = self.ca.clone();
        Ok(Self { inner: dt, ca })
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
    fn hour(&self) -> i8 {
        self.inner.hour()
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
    fn second(&self) -> i8 {
        self.inner.second()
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
        "Temporal.PlainDateTime"
    }
}

impl PlainDateTime {
    pub(crate) fn calendar(&self) -> &Calendar {
        &self.ca
    }

    fn fill_object<'js>(ctx: &Ctx<'js>, args: &Rest<Value<'js>>) -> Result<Object<'js>> {
        let obj = Object::new(ctx.clone())?;
        let mut iter = args.0.iter().cloned();
        fill_date_from_iter(&obj, &mut iter, false)?;
        fill_time_from_iter(&obj, &mut iter, true)?;
        Ok(obj)
    }

    fn from_object(ctx: &Ctx<'_>, obj: &Object<'_>, options: Option<&Value<'_>>) -> Result<Self> {
        if let Some(cls) = Class::<Self>::from_object(obj) {
            let _ = get_overflow(ctx, options)?;
            return Ok(cls.borrow().clone());
        }
        let ca = Calendar::from_object(ctx, obj)?;
        let dt = DateTime::from_object_with_calendar(ctx, obj, &ca, options)?;
        Ok(Self { inner: dt, ca })
    }

    fn from_str(ctx: &Ctx<'_>, str: &str, options: Option<&Value<'_>>) -> Result<Self> {
        let (str, ca) = split_calendar_annotation(str);
        let ca = parse_temporal_calendar(ctx, ca)?;
        let dt = DateTime::from_str(&str).or_throw_range(ctx, "")?;
        let _ = get_overflow(ctx, options)?;
        Ok(Self { inner: dt, ca })
    }

    pub(crate) fn from_parts(ts: &Timestamp, tz: TimeZone, ca: Calendar) -> Result<Self> {
        let zoned = ts.to_zoned_datetime(tz);
        let zdt = ZonedDateTime::new_object(zoned, ca);
        Ok(zdt.to_plain_date_time())
    }

    pub(crate) fn into_inner(self) -> DateTime {
        self.inner
    }

    pub(crate) fn new_object(dt: DateTime, ca: Calendar) -> Self {
        Self { inner: dt, ca }
    }

    fn get_ops(&self) -> &dyn CalendarOps {
        self.ca.ops()
    }

    fn get_date_fields(&self, ctx: &Ctx<'_>) -> Result<CalendarDateFields> {
        self.get_ops().fields(ctx, &self.inner.date())
    }
}
