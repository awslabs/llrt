// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
mod fields;
mod gregorian;
mod iso8601;

use std::{borrow::Cow, error::Error, fmt, str::FromStr};

use jiff::{civil::Date, Span};
use rquickjs::{Ctx, Exception, FromJs, Object, Result, Value};

use crate::utils::parse_temporal_calendar;

pub(crate) use fields::{DateFields, FieldSet, PreparedFields};
use gregorian::GregorianCalendar;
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

const INVALID_GREGORIAN_DATE: &str = "Invalid Gregorian date";
const INVALID_ISO_DATE: &str = "Invalid ISO date";
const INVALID_TIME: &str = "Invalid time";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CalendarDateFields {
    pub(crate) era: Option<&'static str>,
    pub(crate) era_year: Option<i32>,
    pub(crate) year: i16,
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
    fn date_from_fields(&self, ctx: &Ctx<'_>, fields: &DateFields) -> Result<Date>;
    fn date_with_fields(&self, ctx: &Ctx<'_>, date: &Date, fields: &DateFields) -> Result<Date>;
    fn fields(&self, date: &Date) -> CalendarDateFields;
    fn month_code(&self, date: &Date) -> String;
    fn date_add(&self, ctx: &Ctx<'_>, date: &Date, span: Span) -> Result<Date>;
    fn date_subtract(&self, ctx: &Ctx<'_>, date: &Date, span: Span) -> Result<Date>;
    fn date_until(&self, one: &Date, two: &Date) -> Span;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalendarError {
    UnknownCalendar(String),
}
impl fmt::Display for CalendarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownCalendar(id) => {
                write!(f, "Unknown calendar: {id}")
            },
        }
    }
}
impl Error for CalendarError {}

macro_rules! define_calendar_kinds {
    ($( $kind:ident $(($calendar:ident))? => $id:literal, )+) => {
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub(crate) enum Calendar {
            $( $kind $(($calendar))?, )+
        }
        impl Calendar {
            fn from_id(id: &str) -> Option<Self> {
                match id {
                    $( $id => Some(Self::$kind $(($calendar))?), )+
                    _ => None,
                }
            }
            pub(crate) const fn id(&self) -> &'static str {
                match self {
                    $( Self::$kind $(($calendar))? => $id, )+
                }
            }
        }
    };
}

define_calendar_kinds! {
    Iso8601(Iso8601Calendar) => "iso8601",
    Buddhist => "buddhist",
    Chinese => "chinese",
    Coptic => "coptic",
    Dangi => "dangi",
    Ethiopian => "ethiopic",
    EthiopianAmeteAlem => "ethioaa",
    Gregorian(GregorianCalendar) => "gregory",
    Hebrew => "hebrew",
    Indian => "indian",
    IslamicCivil => "islamic-civil",
    IslamicTabular => "islamic-tbla",
    IslamicUmalqura => "islamic-umalqura",
    Japanese => "japanese",
    Persian => "persian",
    Roc => "roc",
}

impl FromStr for Calendar {
    type Err = CalendarError;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let s = canonicalize_calendar_identifier(s);
        Self::from_id(&s).ok_or_else(|| CalendarError::UnknownCalendar(s.into_owned()))
    }
}
impl Calendar {
    pub(crate) fn ops(&self, ctx: &Ctx<'_>) -> Result<&dyn CalendarOps> {
        match self {
            Self::Iso8601(calendar) => Ok(calendar),
            Self::Gregorian(calendar) => Ok(calendar),
            _ => Err(Exception::throw_message(
                ctx,
                &["Calendar ", self.id(), " is not implemented"].concat(),
            )),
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
}

pub(crate) fn split_calendar_annotation(s: &str) -> (String, Option<String>) {
    if let Some(start) = s.rfind("[u-ca=") {
        if s.ends_with(']') {
            let jiff = s[..start].to_owned();
            let calendar = s[start + "[u-ca=".len()..s.len() - 1].to_owned();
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
