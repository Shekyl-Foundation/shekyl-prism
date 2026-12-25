// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! Reading the files under `../vectors/` and comparing one walk with
//! the Sage reference's line for it.

use crate::stream::stream;
use crate::walk::{check_public, Stop, Trace};
use crate::xonly::Scale;
use prism_field::ParameterSet;

/// Run a generic function at the set a name selects.
#[macro_export]
macro_rules! at_set {
    ($name:expr, $function:ident ( $($argument:expr),* )) => {
        match $name {
            "p248" => $function::<prism_field::P248>($($argument),*),
            "p324" => $function::<prism_field::P324>($($argument),*),
            "p376" => $function::<prism_field::P376>($($argument),*),
            "p500" => $function::<prism_field::P500>($($argument),*),
            "p664" => $function::<prism_field::P664>($($argument),*),
            other => panic!("unknown set {other}"),
        }
    };
}

/// The five sets' names.
pub const SETS: [&str; 5] = ["p248", "p324", "p376", "p500", "p664"];

/// Hex to bytes; `-` is the empty string. `None` for anything else that
/// is not hex.
pub fn unhex(text: &str) -> Option<Vec<u8>> {
    if text == "-" {
        return Some(Vec::new());
    }
    if !text.len().is_multiple_of(2) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(text.get(index..index + 2)?, 16).ok())
        .collect()
}

/// Bytes to lower-case hex.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The data lines of a tab-separated file: no comment and no empty line.
pub fn rows(text: &str) -> Vec<Vec<&str>> {
    text.lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| line.split('\t').collect())
        .collect()
}

/// A refusal or a counterexample in the form of the vectors files:
/// `-`, or `row:Name`.
pub fn verdict<T>(result: &Result<T, Stop>) -> String {
    match result {
        Ok(_) => "-".to_string(),
        Err(Stop::Refused(refusal)) => format!("{}:{}", refusal.row(), refusal.name()),
        Err(Stop::Counterexample(statement)) => format!("counterexample: {statement}"),
    }
}

/// What one compared walk showed.
#[derive(Clone, Debug)]
pub struct Compared {
    /// The trace of the Rust walk.
    pub trace: Trace,
    /// The derived key, when the walk returned one.
    pub derived: Option<Vec<u8>>,
}

/// The first value on which the Rust walk and a line differ.
#[derive(Clone, Debug)]
pub struct Mismatch {
    /// The column.
    pub column: String,
    /// The Sage reference's value.
    pub sage: String,
    /// This crate's value.
    pub rust: String,
}

/// The columns of a walks file.
pub fn walk_columns() -> Vec<&'static str> {
    let mut columns = vec!["set", "key", "tweak", "stream"];
    columns.extend(Trace::COLUMNS);
    columns.push("refusal");
    columns
}

/// Recompute one line of a walks file and compare every cell, in column
/// order. The first difference is returned.
pub fn compare_walk<L: ParameterSet>(
    cells: &[&str],
    scale: &mut Scale<'_, L::Ext>,
) -> Result<Compared, Mismatch> {
    let columns = walk_columns();
    let differs = |column: &str, sage: &str, rust: String| Mismatch {
        column: column.to_string(),
        sage: sage.to_string(),
        rust,
    };
    if cells.len() != columns.len() {
        return Err(differs(
            "columns",
            &columns.len().to_string(),
            cells.len().to_string(),
        ));
    }
    let key = unhex(cells[1]).ok_or_else(|| differs("key", cells[1], "not hex".into()))?;
    let tweak = unhex(cells[2]).ok_or_else(|| differs("tweak", cells[2], "not hex".into()))?;
    let drawn = stream::<L>(&key, &tweak)
        .map(|bytes| hex(&bytes))
        .unwrap_or_default();
    if drawn != cells[3] {
        return Err(differs("stream", cells[3], drawn));
    }
    let mut trace = Trace::default();
    let checked = crate::walk::check_public_scaled::<L>(&key, scale);
    let result = match checked {
        Ok(checked) => checked.rerandomize(&tweak, scale, Some(&mut trace)),
        Err(stop) => Err(stop),
    };
    for (index, cell) in trace.cells().into_iter().enumerate() {
        if cell != cells[4 + index] {
            return Err(differs(columns[4 + index], cells[4 + index], cell));
        }
    }
    let refusal = verdict(&result);
    if refusal != cells[19] {
        return Err(differs("refusal", cells[19], refusal));
    }
    // The plain entry returns the same bytes as the traced one.
    if scale_free_entry::<L>(&key, &tweak) != result {
        return Err(differs(
            "entry",
            "rerandomize_public",
            "differs from the traced walk".into(),
        ));
    }
    Ok(Compared {
        trace,
        derived: result.ok(),
    })
}

fn scale_free_entry<L: ParameterSet>(key: &[u8], tweak: &[u8]) -> Result<Vec<u8>, Stop> {
    check_public::<L>(key)?.rerandomize(tweak, &mut Scale::none(), None)
}
