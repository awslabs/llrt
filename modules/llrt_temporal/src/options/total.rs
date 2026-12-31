// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use jiff::{Span, SpanTotal, Unit};
use llrt_utils::result::ResultExt;
use rquickjs::{Ctx, Result, Value};

use crate::{relative_to::RelativeTo, utils::get_duration_unit};

pub(crate) struct TotalOptions {
    unit: Unit,
    relative_to: Option<RelativeTo>,
}

impl TotalOptions {
    pub(crate) fn from_value(ctx: &Ctx<'_>, value: &Value<'_>) -> Result<Self> {
        let (relative_to, unit) = if let Some(obj) = value.as_object() {
            let relative_to = Some(obj.get::<_, Value>("relativeTo")?);
            let unit = obj.get::<_, String>("unit").ok();
            (relative_to, unit)
        } else {
            let unit = value
                .as_string()
                .and_then(|s| s.to_string().ok())
                .or_throw_type(ctx, "Cannot convert value to string")?;
            (None, Some(unit))
        };

        let relative_to = RelativeTo::from(ctx, relative_to.as_ref())?;
        let unit = get_duration_unit(ctx, unit.as_ref())?.or_throw_range(ctx, "Invalid unit")?;

        Ok(Self { unit, relative_to })
    }

    pub(crate) fn duration_total(&self, ctx: &Ctx<'_>, span: &Span) -> Result<f64> {
        span.total(self.build_span_total()).or_throw_range(ctx, "")
    }

    fn build_span_total(&self) -> SpanTotal<'_> {
        let total = SpanTotal::from(self.unit);
        let mut total = if self.relative_to.is_none() && self.unit < Unit::Day {
            total.days_are_24_hours()
        } else {
            total
        };
        if let Some(relative) = &self.relative_to {
            total = total.relative(relative.as_relative());
        }
        total
    }
}
