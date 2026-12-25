// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! `walk_agrees`: recompute every line of the Sage reference's walks
//! files and compare every cell.
//!
//!     agree DIR [SET…]
//!
//! `DIR` holds `<set>.tsv` as `sage/agree.py walks` writes them; with no
//! `SET` all five are read. On a
//! difference it names the first differing walk and its first differing
//! value, and exits with status 1.

use prism_field::Field;
use rerandomizable_keys_walk::at_set;
use rerandomizable_keys_walk::check_public;
use rerandomizable_keys_walk::vectors::{compare_walk, rows, unhex, SETS};
use rerandomizable_keys_walk::walk::second_point_b0;
use rerandomizable_keys_walk::xonly::Scale;
use std::collections::BTreeMap;
use std::path::Path;

fn run<L: prism_field::ParameterSet>(name: &str, text: &str) -> bool {
    let mut d_counts: BTreeMap<String, u64> = BTreeMap::new();
    let mut n_counts: BTreeMap<u64, u64> = BTreeMap::new();
    let mut keys: BTreeMap<String, u64> = BTreeMap::new();
    let (mut walks, mut refusals) = (0u64, 0u64);
    let (mut dual, mut second, mut forward) = (0u64, 0u64, 0u64);
    let (mut is_key, mut zero_candidates) = (0u64, 0u64);
    let b0 = L::Ext::from_u64(second_point_b0::<L>().expect("b0"));
    let u = L::Ext::one().add(L::ext_i().mul(b0));
    for (index, cells) in rows(text).iter().enumerate() {
        match compare_walk::<L>(cells, &mut Scale::none()) {
            Err(mismatch) => {
                println!(
                    "DISAGREE {name}: walk {index} (key {}…, tweak {}): first differing value is {}\n  sage {}\n  rust {}",
                    &cells[1][..16.min(cells[1].len())],
                    cells[2],
                    mismatch.column,
                    mismatch.sage,
                    mismatch.rust
                );
                return false;
            }
            Ok(compared) => {
                walks += 1;
                *keys.entry(cells[1].to_string()).or_default() += 1;
                match &compared.derived {
                    None => refusals += 1,
                    // derived_is_a_key: every row of `check_public`.
                    Some(derived) => is_key += u64::from(check_public::<L>(derived).is_ok()),
                }
                // P7: a candidate before `n` whose test value is zero.
                if let (Some(a1), Ok(n)) = (
                    unhex(cells[11]).and_then(|bytes| L::ext_decode(&bytes)),
                    u64::from_str_radix(cells[13], 16),
                ) {
                    let mut x = L::Ext::zero();
                    for _ in 1..n {
                        x = x.add(u);
                        zero_candidates +=
                            u64::from(x.square().add(a1.mul(x)).add(L::Ext::one()).is_zero());
                    }
                }
                let trace = compared.trace;
                *d_counts.entry(trace.d.unwrap_or_default()).or_default() += 1;
                if let Some(n) = trace.n.and_then(|n| u64::from_str_radix(&n, 16).ok()) {
                    *n_counts.entry(n).or_default() += 1;
                }
                dual += u64::from(trace.codomain_zero_is_dual == Some(true));
                second += u64::from(trace.second_point_ok == Some(true));
                forward += u64::from(trace.never_backtracks == Some(true));
            }
        }
    }
    println!(
        "AGREE {name}: {walks} walks on {} keys, every cell equal; refusals {refusals}; d {d_counts:?}; n {n_counts:?}; \
         (0,0) is the dual's kernel on {dual}; second_point holds on {second}; hop2_never_backtracks holds on {forward}; \
         derived_is_a_key (check_public) holds on {is_key}; passed-over candidates with a zero test value: {zero_candidates}",
        keys.len()
    );
    dual == walks
        && second + refusals >= walks
        && forward + refusals >= walks
        && is_key + refusals == walks
}

fn main() {
    let directory = std::env::args().nth(1).expect("usage: agree DIR [SET…]");
    let chosen: Vec<String> = std::env::args().skip(2).collect();
    let mut ok = true;
    for name in SETS {
        if !chosen.is_empty() && !chosen.iter().any(|set| set == name) {
            continue;
        }
        let path = Path::new(&directory).join(format!("{name}.tsv"));
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|_| panic!("cannot read {}", path.display()));
        ok &= at_set!(name, run(name, &text));
    }
    if !ok {
        std::process::exit(1);
    }
}
