// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
mod fields;
mod gregorian;
#[cfg(feature = "extended-icu")]
mod icu;
mod iso8601;

use std::{borrow::Cow, error::Error, fmt, str::FromStr};

use jiff::{
    civil::{Date, DateDifference},
    fmt::temporal::DateTimeParser,
    Span,
};
use llrt_utils::result::ResultExt;
use rquickjs::{Class, Ctx, Exception, FromJs, Object, Result, Value};

use crate::plain_date::PlainDate;
use crate::plain_date_time::PlainDateTime;
use crate::types::{DateDifferenceSettings, Overflow};
use crate::utils::parse_temporal_calendar;
use crate::zoned_date_time::ZonedDateTime;

pub(crate) use fields::{DateFields, FieldSet, PreparedFields, TimeFields};
use gregorian::GregorianCalendar;
#[cfg(feature = "extended-icu")]
use icu::{IcuCalendar, IcuCalendarKind};
use iso8601::Iso8601Calendar;

const MISSING_YEAR: &str = "Missing year";
const MISSING_YEAR_OR_ERA_AND_ERA_YEAR: &str = "Missing year or era and eraYear";
const MISSING_MONTH_OR_MONTH_CODE: &str = "Missing month or monthCode";
const MISSING_DAY: &str = "Missing day";

const YEAR_OUT_OF_RANGE: &str = "year out of range";
const ERA_YEAR_OUT_OF_RANGE: &str = "eraYear out of range";
const MONTH_OUT_OF_RANGE: &str = "month out of range";
const DAY_OUT_OF_RANGE: &str = "day out of range";
const HOUR_OUT_OF_RANGE: &str = "hour out of range";
const MINUTE_OUT_OF_RANGE: &str = "minute out of range";
const SECOND_OUT_OF_RANGE: &str = "second out of range";
const MILLISECOND_OUT_OF_RANGE: &str = "millisecond out of range";
const MICROSECOND_OUT_OF_RANGE: &str = "microsecond out of range";
const NANOSECOND_OUT_OF_RANGE: &str = "nanosecond out of range";

const INVALID_DATE: &str = "Invalid date";
const INVALID_TIME: &str = "Invalid time";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CalendarDateFields {
    pub(crate) era: Option<String>,
    pub(crate) era_year: Option<i32>,
    pub(crate) year: i32,
    pub(crate) month: i8,
    pub(crate) day: i8,
    pub(crate) day_of_week: i8,
    pub(crate) day_of_year: i16,
    pub(crate) days_in_week: i8,
    pub(crate) days_in_month: i8,
    pub(crate) days_in_year: i16,
    pub(crate) months_in_year: i8,
    pub(crate) week_of_year: Option<i8>,
    pub(crate) year_of_week: Option<i16>,
    pub(crate) in_leap_year: bool,
}

pub(crate) trait CalendarOps {
    fn has_era(&self) -> bool {
        false
    }
    fn date_from_fields(&self, ctx: &Ctx<'_>, fields: &DateFields, opt: Overflow) -> Result<Date>;
    fn date_with_fields(
        &self,
        ctx: &Ctx<'_>,
        date: &Date,
        fields: &DateFields,
        opt: Overflow,
    ) -> Result<Date>;
    fn fields(&self, ctx: &Ctx<'_>, date: &Date) -> Result<CalendarDateFields>;
    fn month_code(&self, date: &Date) -> String;
    fn date_add(&self, ctx: &Ctx<'_>, date: &Date, span: Span, opt: Overflow) -> Result<Date>;
    fn date_subtract(&self, ctx: &Ctx<'_>, date: &Date, span: Span, opt: Overflow) -> Result<Date>;
    fn date_until(
        &self,
        ctx: &Ctx<'_>,
        one: &Date,
        two: &Date,
        settings: DateDifferenceSettings,
    ) -> Result<Span> {
        let difference = DateDifference::new(*two)
            .largest(settings.largest_unit)
            .smallest(settings.smallest_unit)
            .increment(settings.increment)
            .mode(settings.mode);
        one.until(difference).or_throw_range(ctx, "")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalendarError {
    UnknownCalendar(String),
}
impl fmt::Display for CalendarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownCalendar(id) => {
                write!(f, "Calendar {id} is not supported")
            },
        }
    }
}
impl Error for CalendarError {}

macro_rules! define_calendar_kinds {
    ($( $(#[$meta:meta])* $kind:ident($calendar:ident => $constructor:expr) => $id:literal, )+) => {
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub(crate) enum Calendar {
            $( $(#[$meta])* $kind($calendar), )+
        }
        impl Calendar {
            fn from_id(id: &str) -> Option<Self> {
                match id {
                    $( $(#[$meta])* $id => Some(Self::$kind($constructor)), )+
                    _ => None,
                }
            }
            pub(crate) const fn id(&self) -> &'static str {
                match self {
                    $( $(#[$meta])* Self::$kind(..) => $id, )+
                }
            }
        }
    };
}

#[cfg(not(feature = "extended-icu"))]
define_calendar_kinds! {
    Iso8601(Iso8601Calendar => Iso8601Calendar) => "iso8601",
    Gregorian(GregorianCalendar => GregorianCalendar) => "gregory",
}

#[cfg(feature = "extended-icu")]
define_calendar_kinds! {
    Iso8601(Iso8601Calendar => Iso8601Calendar) => "iso8601",
    Gregorian(GregorianCalendar => GregorianCalendar) => "gregory",
    Buddhist(IcuCalendar => IcuCalendar::new(IcuCalendarKind::Buddhist)) => "buddhist",
    Chinese(IcuCalendar => IcuCalendar::new(IcuCalendarKind::Chinese)) => "chinese",
    Coptic(IcuCalendar => IcuCalendar::new(IcuCalendarKind::Coptic)) => "coptic",
    Dangi(IcuCalendar => IcuCalendar::new(IcuCalendarKind::Dangi)) => "dangi",
    Ethiopian(IcuCalendar => IcuCalendar::new(IcuCalendarKind::Ethiopian)) => "ethiopic",
    EthiopianAmeteAlem(IcuCalendar => IcuCalendar::new(IcuCalendarKind::EthiopianAmeteAlem)) => "ethioaa",
    Hebrew(IcuCalendar => IcuCalendar::new(IcuCalendarKind::Hebrew)) => "hebrew",
    Indian(IcuCalendar => IcuCalendar::new(IcuCalendarKind::Indian)) => "indian",
    IslamicCivil(IcuCalendar => IcuCalendar::new(IcuCalendarKind::HijriTabularTypeIIFriday)) => "islamic-civil",
    IslamicTabular(IcuCalendar => IcuCalendar::new(IcuCalendarKind::HijriTabularTypeIIThursday)) => "islamic-tbla",
    IslamicUmalqura(IcuCalendar => IcuCalendar::new(IcuCalendarKind::HijriUmmAlQura)) => "islamic-umalqura",
    Japanese(IcuCalendar => IcuCalendar::new(IcuCalendarKind::Japanese)) => "japanese",
    Persian(IcuCalendar => IcuCalendar::new(IcuCalendarKind::Persian)) => "persian",
    Roc(IcuCalendar => IcuCalendar::new(IcuCalendarKind::Roc)) => "roc",
}

impl FromStr for Calendar {
    type Err = CalendarError;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let s = canonicalize_calendar_identifier(s);
        Self::from_id(&s).ok_or_else(|| CalendarError::UnknownCalendar(s.into_owned()))
    }
}
impl Calendar {
    pub(crate) fn uses_native_date_arithmetic(&self) -> bool {
        matches!(self.id(), "iso8601" | "gregory")
    }

    pub(crate) fn ops(&self) -> &dyn CalendarOps {
        match self {
            Self::Iso8601(calendar) => calendar,
            Self::Gregorian(calendar) => calendar,
            #[cfg(feature = "extended-icu")]
            Self::Buddhist(calendar)
            | Self::Chinese(calendar)
            | Self::Coptic(calendar)
            | Self::Dangi(calendar)
            | Self::Ethiopian(calendar)
            | Self::EthiopianAmeteAlem(calendar)
            | Self::Hebrew(calendar)
            | Self::Indian(calendar)
            | Self::IslamicCivil(calendar)
            | Self::IslamicTabular(calendar)
            | Self::IslamicUmalqura(calendar)
            | Self::Japanese(calendar)
            | Self::Persian(calendar)
            | Self::Roc(calendar) => calendar,
        }
    }

    pub fn from_object(ctx: &Ctx<'_>, obj: &Object<'_>) -> Result<Self> {
        let value = obj.get::<_, Value>("calendar")?;
        let ca = if value.is_undefined() {
            None
        } else {
            Some(String::from_js(obj.ctx(), value)?)
        };
        parse_temporal_calendar(ctx, ca)
    }

    pub(crate) fn from_value(ctx: &Ctx<'_>, value: &Value<'_>) -> Result<Self> {
        if let Some(obj) = value.as_object() {
            if let Some(cls) = Class::<PlainDate>::from_object(obj) {
                return Ok(cls.borrow().calendar().clone());
            }
            if let Some(cls) = Class::<PlainDateTime>::from_object(obj) {
                return Ok(cls.borrow().calendar().clone());
            }
            if let Some(cls) = Class::<ZonedDateTime>::from_object(obj) {
                return Ok(cls.borrow().calendar().clone());
            }
        }

        let str = value
            .as_string()
            .and_then(|s| s.to_string().ok())
            .or_throw_type(ctx, "Cannot convert value to string")?;
        if let Ok(calendar) = Self::from_str(&str) {
            return Ok(calendar);
        }

        let (datetime, annotation) = split_calendar_annotation(&str);
        let parser = DateTimeParser::new();
        if parser.parse_pieces(&datetime).is_ok() || parser.parse_time(&datetime).is_ok() {
            return parse_temporal_calendar(ctx, annotation);
        }
        Err(Exception::throw_range(ctx, "Invalid calendar string"))
    }
}

pub(crate) fn split_calendar_annotation(s: &str) -> (String, Option<String>) {
    let annotation = s
        .rfind("[u-ca=")
        .map(|start| (start, "[u-ca=".len()))
        .or_else(|| s.rfind("[!u-ca=").map(|start| (start, "[!u-ca=".len())));
    if let Some((start, prefix_len)) = annotation {
        if s.ends_with(']') {
            let jiff = s[..start].to_owned();
            let calendar = s[start + prefix_len..s.len() - 1].to_owned();
            return (jiff, Some(calendar));
        }
    }
    (s.to_owned(), None)
}

pub(crate) fn canonicalize_calendar_identifier<'a>(id: &'a str) -> Cow<'a, str> {
    let normalized = id.trim().to_ascii_lowercase();
    match normalized.as_str() {
        "gregorian" => Cow::Borrowed("gregory"),
        "ethiopian" => Cow::Borrowed("ethiopic"),
        "ethiopic-amete-alem" => Cow::Borrowed("ethioaa"),
        "islamicc" => Cow::Borrowed("islamic-civil"),
        _ if normalized == id => Cow::Borrowed(id),
        _ => Cow::Owned(normalized),
    }
}

fn iso_date_from_fields(
    ctx: &Ctx<'_>,
    year: i32,
    month: i32,
    day: i32,
    opt: Overflow,
) -> Result<Date> {
    let year = i16::try_from(year).or_throw_range(ctx, YEAR_OUT_OF_RANGE)?;
    let month = if opt == Overflow::Constrain {
        month.clamp(1, 12)
    } else {
        month
    };
    let month = i8::try_from(month).or_throw_range(ctx, MONTH_OUT_OF_RANGE)?;
    let first = Date::new(year, month, 1).or_throw_range(ctx, INVALID_DATE)?;
    let day = if opt == Overflow::Constrain {
        day.clamp(1, i32::from(first.days_in_month()))
    } else {
        day
    };
    let day = i8::try_from(day).or_throw_range(ctx, DAY_OUT_OF_RANGE)?;
    Date::new(year, month, day).or_throw_range(ctx, INVALID_DATE)
}
