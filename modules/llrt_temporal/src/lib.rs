// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
mod calendar;
mod duration;
mod instant;
mod now;
mod options;
mod plain_date;
mod plain_date_time;
mod plain_time;
mod relative_to;
mod types;
mod utils;
mod zoned_date_time;

use rquickjs::{Class, Ctx, Exception, Object, Result, Value};

use crate::duration::Duration;
use crate::instant::Instant;
use crate::plain_date::PlainDate;
use crate::plain_date_time::PlainDateTime;
use crate::plain_time::PlainTime;
use crate::zoned_date_time::ZonedDateTime;

pub fn init(ctx: &Ctx<'_>) -> Result<()> {
    let temporal = Object::new(ctx.clone())?;

    Class::<Duration>::define(&temporal)?;
    Class::<Instant>::define(&temporal)?;
    Class::<PlainDate>::define(&temporal)?;
    Class::<PlainDateTime>::define(&temporal)?;
    Class::<PlainTime>::define(&temporal)?;
    Class::<ZonedDateTime>::define(&temporal)?;
    temporal.set("Now", now::define_object(ctx)?)?;

    ctx.globals().set("Temporal", temporal)?;
    Ok(())
}
pub(crate) fn extract_bigint_or_number(ctx: &Ctx<'_>, value: &Value<'_>) -> Result<i128> {
    if let Some(num) = value.as_number() {
        if !num.is_finite() {
            return Err(Exception::throw_message(ctx, "Invalid value"));
        }
        Ok(num as i128)
    } else if let Some(bigint) = value.as_big_int() {
        match bigint.clone().to_i64() {
            Ok(v) => Ok(v as i128),
            Err(_) => Err(Exception::throw_message(ctx, "BigInt value out of range")),
        }
    } else {
        Err(Exception::throw_message(ctx, "Expected number or BigInt"))
    }
}
