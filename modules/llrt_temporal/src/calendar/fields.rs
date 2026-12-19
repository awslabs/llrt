// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use jiff::civil::Time;
use llrt_utils::result::ResultExt;
use rquickjs::{Coerced, Ctx, Exception, FromJs, Object, Result, Value};

use crate::utils::Overflow;

use super::{
    CalendarOps, HOUR_OUT_OF_RANGE, INVALID_TIME, MICROSECOND_OUT_OF_RANGE,
    MILLISECOND_OUT_OF_RANGE, MINUTE_OUT_OF_RANGE, NANOSECOND_OUT_OF_RANGE, SECOND_OUT_OF_RANGE,
};

#[derive(Default)]
pub(crate) struct DateFields {
    pub(crate) day: Option<i32>,
    pub(crate) era: Option<String>,
    pub(crate) era_year: Option<i32>,
    pub(crate) month: Option<i32>,
    pub(crate) month_code: Option<String>,
    pub(crate) year: Option<i32>,
}

#[derive(Default)]
pub(crate) struct TimeFields {
    pub(crate) hour: Option<i32>,
    pub(crate) microsecond: Option<i32>,
    pub(crate) millisecond: Option<i32>,
    pub(crate) minute: Option<i32>,
    pub(crate) nanosecond: Option<i32>,
    pub(crate) second: Option<i32>,
}

pub(crate) struct PreparedFields {
    pub(crate) date: DateFields,
    pub(crate) time: TimeFields,
    pub(crate) offset: Option<String>,
    pub(crate) time_zone: Option<String>,
}

#[derive(Clone, Copy)]
pub(crate) enum FieldSet {
    Date,
    DateTime,
    Zoned,
    ZonedWith,
}

impl PreparedFields {
    pub(crate) fn read(
        ctx: &Ctx<'_>,
        obj: &Object<'_>,
        calendar: &dyn CalendarOps,
        set: FieldSet,
        require_at_least_one: bool,
    ) -> Result<Self> {
        let include_time = !matches!(set, FieldSet::Date);
        let day = integer_field(ctx, obj, "day", true)?;
        let (era, era_year) = if calendar.has_era() {
            (
                string_field(obj, "era")?,
                integer_field(ctx, obj, "eraYear", false)?,
            )
        } else {
            (None, None)
        };
        let hour = time_field(ctx, obj, "hour", include_time)?;
        let microsecond = time_field(ctx, obj, "microsecond", include_time)?;
        let millisecond = time_field(ctx, obj, "millisecond", include_time)?;
        let minute = time_field(ctx, obj, "minute", include_time)?;
        let month = integer_field(ctx, obj, "month", true)?;
        let month_code = string_field(obj, "monthCode")?;
        let nanosecond = time_field(ctx, obj, "nanosecond", include_time)?;
        let offset = if matches!(set, FieldSet::Zoned | FieldSet::ZonedWith) {
            string_field(obj, "offset")?
        } else {
            None
        };
        let second = time_field(ctx, obj, "second", include_time)?;
        let time_zone = if matches!(set, FieldSet::Zoned) {
            let value = obj.get::<_, Value>("timeZone")?;
            if value.is_undefined() {
                None
            } else {
                Some(String::from_js(obj.ctx(), value)?)
            }
        } else {
            None
        };
        let year = integer_field(ctx, obj, "year", false)?;
        let fields = Self {
            date: DateFields {
                day,
                era,
                era_year,
                month,
                month_code,
                year,
            },
            time: TimeFields {
                hour,
                microsecond,
                millisecond,
                minute,
                nanosecond,
                second,
            },
            offset,
            time_zone,
        };
        if require_at_least_one {
            fields.require_partial(ctx)?;
        }
        Ok(fields)
    }

    fn require_partial(&self, ctx: &Ctx<'_>) -> Result<()> {
        if self.date.day.is_none()
            && self.date.era.is_none()
            && self.date.era_year.is_none()
            && self.date.month.is_none()
            && self.date.month_code.is_none()
            && self.date.year.is_none()
            && self.time.hour.is_none()
            && self.time.microsecond.is_none()
            && self.time.millisecond.is_none()
            && self.time.minute.is_none()
            && self.time.nanosecond.is_none()
            && self.time.second.is_none()
            && self.offset.is_none()
        {
            return Err(Exception::throw_type(ctx, "No supported fields provided"));
        }
        Ok(())
    }
}

impl DateFields {
    pub(crate) fn iso_month(&self, ctx: &Ctx<'_>) -> Result<Option<i32>> {
        let month_code = match self.month_code.as_deref() {
            Some(code) => {
                let bytes = code.as_bytes();
                Some(match bytes {
                    [b'M', b'0', b'1'..=b'9'] => i32::from(bytes[2] - b'0'),
                    [b'M', b'1', b'0'..=b'2'] => 10 + i32::from(bytes[2] - b'0'),
                    _ => return Err(Exception::throw_range(ctx, "Invalid monthCode")),
                })
            },
            None => None,
        };
        if self.month.is_some() && month_code.is_some() && self.month != month_code {
            return Err(Exception::throw_range(ctx, "month and monthCode disagree"));
        }
        Ok(self.month.or(month_code))
    }
}

impl TimeFields {
    pub(crate) fn read(
        ctx: &Ctx<'_>,
        obj: &Object<'_>,
        require_at_least_one: bool,
    ) -> Result<Self> {
        let fields = Self {
            hour: integer_field(ctx, obj, "hour", false)?,
            microsecond: integer_field(ctx, obj, "microsecond", false)?,
            millisecond: integer_field(ctx, obj, "millisecond", false)?,
            minute: integer_field(ctx, obj, "minute", false)?,
            nanosecond: integer_field(ctx, obj, "nanosecond", false)?,
            second: integer_field(ctx, obj, "second", false)?,
        };
        if require_at_least_one {
            fields.require_partial(ctx)?;
        }
        Ok(fields)
    }

    fn require_partial(&self, ctx: &Ctx<'_>) -> Result<()> {
        if self.hour.is_none()
            && self.microsecond.is_none()
            && self.millisecond.is_none()
            && self.minute.is_none()
            && self.nanosecond.is_none()
            && self.second.is_none()
        {
            return Err(Exception::throw_type(ctx, "No supported fields provided"));
        }
        Ok(())
    }

    pub(crate) fn resolve(&self, ctx: &Ctx<'_>, org: Time, opt: Overflow) -> Result<Time> {
        let mut builder = org.with();
        let regulate = |value: i32, max: i32| {
            if opt == Overflow::Constrain {
                value.clamp(0, max)
            } else {
                value
            }
        };
        if let Some(value) = self.hour {
            builder = builder
                .hour(i8::try_from(regulate(value, 23)).or_throw_range(ctx, HOUR_OUT_OF_RANGE)?);
        }
        if let Some(value) = self.minute {
            builder = builder.minute(
                i8::try_from(regulate(value, 59)).or_throw_range(ctx, MINUTE_OUT_OF_RANGE)?,
            );
        }
        if let Some(value) = self.second {
            builder = builder.second(
                i8::try_from(regulate(value, 59)).or_throw_range(ctx, SECOND_OUT_OF_RANGE)?,
            );
        }
        if let Some(value) = self.millisecond {
            builder = builder.millisecond(
                i16::try_from(regulate(value, 999))
                    .or_throw_range(ctx, MILLISECOND_OUT_OF_RANGE)?,
            );
        }
        if let Some(value) = self.microsecond {
            builder = builder.microsecond(
                i16::try_from(regulate(value, 999))
                    .or_throw_range(ctx, MICROSECOND_OUT_OF_RANGE)?,
            );
        }
        if let Some(value) = self.nanosecond {
            builder = builder.nanosecond(
                i16::try_from(regulate(value, 999)).or_throw_range(ctx, NANOSECOND_OUT_OF_RANGE)?,
            );
        }
        builder.build().or_throw_range(ctx, INVALID_TIME)
    }
}

fn time_field(
    ctx: &Ctx<'_>,
    obj: &Object<'_>,
    name: &str,
    include_time: bool,
) -> Result<Option<i32>> {
    if include_time {
        integer_field(ctx, obj, name, false)
    } else {
        Ok(None)
    }
}

fn integer_field(
    ctx: &Ctx<'_>,
    obj: &Object<'_>,
    name: &str,
    positive: bool,
) -> Result<Option<i32>> {
    let value = obj.get::<_, Value>(name)?;
    if value.is_undefined() {
        return Ok(None);
    }
    let number = Coerced::<f64>::from_js(obj.ctx(), value)?.0;
    if !number.is_finite() {
        return Err(Exception::throw_range(ctx, "Invalid calendar field"));
    }
    let integer = number.trunc() as i32;
    if positive && integer <= 0 {
        return Err(Exception::throw_range(
            ctx,
            "Calendar field must be positive",
        ));
    }
    Ok(Some(integer))
}

fn string_field(obj: &Object<'_>, name: &str) -> Result<Option<String>> {
    let value = obj.get::<_, Value>(name)?;
    if value.is_undefined() {
        return Ok(None);
    }
    Ok(Some(Coerced::<String>::from_js(obj.ctx(), value)?.0))
}
