// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use jiff::{RoundMode, Unit};

#[derive(Clone, Copy)]
pub(crate) struct DateDifferenceSettings {
    pub(crate) largest_unit: Unit,
    pub(crate) smallest_unit: Unit,
    pub(crate) increment: i64,
    pub(crate) mode: RoundMode,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Overflow {
    Constrain,
    Reject,
}
