// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use std::{cmp::Ordering, str::FromStr};

use jiff::{
    civil::{Date, DateTime},
    tz::TimeZone,
    Timestamp,
};
use llrt_utils::result::ResultExt;
use rquickjs::{
    atom::PredefinedAtom,
    class::Trace,
    prelude::{Opt, Rest},
    Class, Ctx, Exception, JsLifetime, Object, Result, Value,
};

use crate::options::difference::DifferenceOptions;
use crate::utils::date::{fill_from_iter, DateExt};
use crate::utils::time_zone::parse_temporal_time_zone_value;
use crate::utils::{get_overflow, parse_temporal_calendar};

use super::calendar::{split_calendar_annotation, Calendar, CalendarDateFields, CalendarOps};
use super::duration::Duration;
use super::plain_date_time::PlainDateTime;
use super::plain_time::{time_or_midnight, PlainTime};
use super::zoned_date_time::ZonedDateTime;

#[derive(Clone, JsLifetime, Trace)]
#[rquickjs::class]
pub(crate) struct PlainDate {
    #[qjs(skip_trace)]
    inner: Date,
    #[qjs(skip_trace)]
    ca: Calendar,
}

#[rquickjs::methods(rename_all = "camelCase")]
impl PlainDate {
    #[qjs(constructor)]
    fn new<'js>(ctx: Ctx<'js>, args: Rest<Value<'js>>) -> Result<Self> {
        let obj = Self::fill_object(&ctx, &args)?;
        let date = Date::from_object(&ctx, &obj)?;
        let ca = Calendar::from_object(&ctx, &obj)?;
        Ok(Self { inner: date, ca })
    }

    #[qjs(static)]
    fn compare(ctx: Ctx<'_>, date1: Value<'_>, date2: Value<'_>) -> Result<i8> {
        let pd1 = Self::from(ctx.clone(), date1, Opt(None))?;
        let pd2 = Self::from(ctx.clone(), date2, Opt(None))?;
        Ok(match pd1.inner.cmp(&pd2.inner) {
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
        let date = self.get_ops().date_add(&ctx, &self.inner, span, overflow)?;
        let ca = self.ca.clone();
        Ok(Self { inner: date, ca })
    }

    fn equals(&self, ctx: Ctx<'_>, other: Value<'_>) -> Result<bool> {
        let other = Self::from(ctx, other, Opt(None))?;
        Ok(self.inner == other.inner && self.ca == other.ca)
    }

    fn since(&self, ctx: Ctx<'_>, other: Value<'_>, options: Opt<Value<'_>>) -> Result<Duration> {
        let other = Self::from(ctx.clone(), other, Opt(None))?;
        if self.ca != other.ca {
            return Err(Exception::throw_range(&ctx, "Calendars do not match"));
        }
        let options = DifferenceOptions::from_value(&ctx, options.0.as_ref())?;
        let span = options.date_since(&ctx, &self.ca, &self.inner, &other.inner)?;
        Ok(Duration::new_object(span))
    }

    fn subtract(&self, ctx: Ctx<'_>, duration: Value<'_>, options: Opt<Value<'_>>) -> Result<Self> {
        let duration = Duration::from_value(&ctx, &duration)?;
        let span = duration.into_inner();
        let overflow = get_overflow(&ctx, options.0.as_ref())?;
        let date = self
            .get_ops()
            .date_subtract(&ctx, &self.inner, span, overflow)?;
        let ca = self.ca.clone();
        Ok(Self { inner: date, ca })
    }

    #[allow(clippy::inherent_to_string)]
    #[qjs(rename = PredefinedAtom::ToJSON)]
    fn to_json(&self) -> String {
        self.inner.to_string()
    }

    fn to_plain_date_time(&self, ctx: Ctx<'_>, value: Opt<Value<'_>>) -> Result<PlainDateTime> {
        let time = time_or_midnight(&ctx, value.0.as_ref())?;
        let dt = DateTime::from_parts(self.inner, time);
        let ca = self.ca.clone();
        Ok(PlainDateTime::new_object(dt, ca))
    }

    #[allow(clippy::inherent_to_string)]
    #[qjs(rename = PredefinedAtom::ToString)]
    fn to_string(&self) -> String {
        self.inner.to_string()
    }

    fn to_zoned_date_time(&self, ctx: Ctx<'_>, value: Value<'_>) -> Result<ZonedDateTime> {
        let (tz, time) = if let Some(obj) = value.as_object() {
            let time_zone = obj.get::<_, Value>("timeZone")?;
            if time_zone.is_undefined() {
                (parse_temporal_time_zone_value(&ctx, &value)?, None)
            } else {
                let tz = parse_temporal_time_zone_value(&ctx, &time_zone)?;
                let time = obj.get::<_, Value>("plainTime")?;
                (tz, Some(time))
            }
        } else {
            (parse_temporal_time_zone_value(&ctx, &value)?, None)
        };
        let zoned = match time.filter(|time| !time.is_undefined()) {
            Some(time) => {
                let pt = PlainTime::from(ctx.clone(), time, Opt(None))?;
                DateTime::from_parts(self.inner, pt.into_inner()).to_zoned_datetime(tz)
            },
            None => self.inner.to_zoned_datetime(tz),
        }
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
        let span = options.date_until(&ctx, &self.ca, &self.inner, &other.inner)?;
        Ok(Duration::new_object(span))
    }

    fn value_of(&self, ctx: Ctx<'_>) -> Result<()> {
        Err(Exception::throw_type(
            &ctx,
            "can't convert PlainDate to primitive type",
        ))
    }

    fn with(&self, ctx: Ctx<'_>, info: Value<'_>, options: Opt<Value<'_>>) -> Result<Self> {
        let date = self
            .inner
            .date_with_calendar(&ctx, &info, &self.ca, options.0.as_ref())?;
        let ca = self.ca.clone();
        Ok(Self { inner: date, ca })
    }

    fn with_calendar(&self, ctx: Ctx<'_>, calendar: Value<'_>) -> Result<Self> {
        let date = self.inner;
        let ca = Calendar::from_value(&ctx, &calendar)?;
        Ok(Self { inner: date, ca })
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
    fn in_leap_year(&self, ctx: Ctx<'_>) -> Result<bool> {
        Ok(self.get_date_fields(&ctx)?.in_leap_year)
    }

    #[qjs(get)]
    fn month(&self, ctx: Ctx<'_>) -> Result<i8> {
        Ok(self.get_date_fields(&ctx)?.month)
    }

    #[qjs(get)]
    fn month_code(&self) -> Result<String> {
        Ok(self.get_ops().month_code(&self.inner))
    }

    #[qjs(get)]
    fn months_in_year(&self, ctx: Ctx<'_>) -> Result<i8> {
        Ok(self.get_date_fields(&ctx)?.months_in_year)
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
        "Temporal.PlainDate"
    }
}

impl PlainDate {
    pub(crate) fn calendar(&self) -> &Calendar {
        &self.ca
    }

    fn fill_object<'js>(ctx: &Ctx<'js>, args: &Rest<Value<'js>>) -> Result<Object<'js>> {
        let obj = Object::new(ctx.clone())?;
        let mut iter = args.0.iter().cloned();
        fill_from_iter(&obj, &mut iter, true)?;
        Ok(obj)
    }

    fn from_object(ctx: &Ctx<'_>, obj: &Object<'_>, options: Option<&Value<'_>>) -> Result<Self> {
        if let Some(cls) = Class::<Self>::from_object(obj) {
            let _ = get_overflow(ctx, options)?;
            return Ok(cls.borrow().clone());
        }
        if let Some(cls) = Class::<PlainDateTime>::from_object(obj) {
            let _ = get_overflow(ctx, options)?;
            return Ok(cls.borrow().to_plain_date());
        }
        if let Some(cls) = Class::<ZonedDateTime>::from_object(obj) {
            let _ = get_overflow(ctx, options)?;
            return Ok(cls.borrow().to_plain_date());
        }
        let ca = Calendar::from_object(ctx, obj)?;
        let date = Date::from_object_with_calendar(ctx, obj, &ca, options)?;
        Ok(Self { inner: date, ca })
    }

    pub(crate) fn from_str(ctx: &Ctx<'_>, str: &str, options: Option<&Value<'_>>) -> Result<Self> {
        let (str, ca) = split_calendar_annotation(str);
        let ca = parse_temporal_calendar(ctx, ca)?;
        let date = Date::from_str(&str).or_throw_range(ctx, "")?;
        let _ = get_overflow(ctx, options)?;
        Ok(Self { inner: date, ca })
    }

    pub(crate) fn from_parts(ts: &Timestamp, tz: TimeZone, ca: Calendar) -> Result<Self> {
        let zoned = ts.to_zoned_datetime(tz);
        let zdt = ZonedDateTime::new_object(zoned, ca);
        Ok(zdt.to_plain_date())
    }

    pub(crate) fn into_inner(self) -> Date {
        self.inner
    }

    pub(crate) fn new_object(date: Date, ca: Calendar) -> Self {
        Self { inner: date, ca }
    }

    fn get_ops(&self) -> &dyn CalendarOps {
        self.ca.ops()
    }

    fn get_date_fields(&self, ctx: &Ctx<'_>) -> Result<CalendarDateFields> {
        self.get_ops().fields(ctx, &self.inner)
    }
}
