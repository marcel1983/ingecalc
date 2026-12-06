// SPDX-License-Identifier: GPL-3.0-or-later
#![allow(clippy::needless_range_loop)]

include!("core.rs");
include!("matrix.rs");
include!("calls.rs");
include!("data.rs");
include!("unit_matrix.rs");
include!("helpers.rs");
include!("document.rs");

#[cfg(test)]
mod tests;
