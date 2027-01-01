// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! The measurements of part 3d (`docs/SIGNER_SPEC.md` 3.10; R20), as
//! ignored tests of the crate.
//!
//! ```text
//! cargo test --release -p prism-norm-equation --lib -- --ignored --nocapture measure::tests::p248
//! ```
//!
//! Part 3c's measurements are an example on the public surface. These
//! are inside the crate for two reasons. The paired run of O-3.3
//! switches on two conditions of the reference and a third that 3.6
//! derives, and that switch, [`Conditions`], is not on the public
//! surface. And the counts of a
//! call that ends at a cap are in a tally the public function does not
//! return. So every call here goes through the search's private entry,
//! [`attempt`], after the same exit from the secret type the public
//! function uses; with the conditions off that is the public function's
//! path, which the crate's tests hold to the oracle line by line.
//!
//! **The keys and the challenges are part 3c's.** The stream of the
//! example `measure_3c` for its keys is read again, with the same draws
//! in the same order: for each key an ideal of norm `D` by F7, F8 on it,
//! and eight challenge ideals by F7 at the oracle's three challenge
//! degrees in turn. So the 512 keys and 4,096 intersections are the ones
//! the notebook's entry of 2026-12-25 measured F9 on, and F9's figures
//! there are these inputs'. A run fails before its first call of F10
//! unless two figures of that entry are counted again: the candidates F8
//! drew over the 512 keys, and the intersections whose least norm is
//! even. F10 draws from a stream of its own for each call, named by the
//! set, the input and the exponent, so the arms of a call start from the
//! same bytes.
//!
//! **What is printed**, tab-separated, one fact a line:
//!
//! - the pooled row of 3.10, for each input kind (`key`, the ideal F8
//!   returns; `signing`, a key's intersection with a challenge ideal),
//!   each exponent (`e` and `e − 2`) and each arm: calls, witnesses,
//!   calls that ended at the cap `passes`, every other end by its name,
//!   passes and generators in total and at most, their spread by powers
//!   of two, every event, the three conditions' refusals, and the
//!   outputs with `b = 1`. The arms are `plain`, which is 3.6, and
//!   `both`, with the reference's two conditions on; the keys, and the
//!   signing inputs at `t = e`, are also run with each of those alone,
//!   `generator` and `sum`, and with `derived`, the refusal before F5
//!   that 3.6 derives (`M ≡ 0` modulo 8, or `M ≡ 0` modulo 4 with `n`
//!   even). Each call that returns no
//!   witness is a line with its key, and each arm but `plain` has the
//!   calls that took fewer passes than the plain arm's call on the same
//!   input and stream, the same, and more, and the calls that returned
//!   the plain arm's witness, another, none where the plain arm returned
//!   one, one where it returned none, and none where it returned none.
//!   Each arm is also split by
//!   whether the input's least norm `n` is even: the third condition
//!   acts on those inputs alone;
//! - the discard rate of a signing draw, for each of the first
//!   [`DEEP_KEYS`] keys on [`DEEP_CHALLENGES`] further challenge ideals,
//!   at `t = e` with the conditions off, by kind: the intersection
//!   refused, F9's refusal, F10 at the cap `passes`, and any other end;
//!   then the key's passes in total and at most.
//!
//! Every value printed is a count over public fixtures: the streams are
//! SHAKE256 of fixed labels, and no key is made here. The counts do not
//! depend on the machine or on how many threads run.
//!
//! **Two checks of the harness**, ignored tests too, which CI runs in
//! release by name. `public_path_at_every_set`: on a set's first key and
//! its first intersection the plain arm counts what the public function
//! counts. `each_kind_of_discard_is_counted_at_every_set`: each kind of
//! discarded draw is made to happen and is counted under its own name,
//! the kinds in unequal numbers, so a run that
//! counts none of a kind had none.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};

use prism_field::DegreeLimbs;
use prism_ideal::reduce::{Basis, Bounds, Class, Reduced, ReductionSet, Schedule};
use prism_ideal::{GenericHnf, GuardedIdeal};
use prism_int::{Int, SecretInt};
use sha3::digest::{ExtendableOutput, Update, XofReader};
use sha3::Shake256;

use crate::equation::{
    attempt, norm_equation, Caps, Conditions, Event, Tally, GENERATOR_PASSES, PASSES,
    PER_GENERATOR, PLAIN,
};
use crate::equivalent::{leave, leave_each, shortest_equivalent, small_prime_equivalent};
use crate::error::{Cap, Error};
use crate::sample::sample_root;
use crate::source::{RandomSource, SourceRefused};

/// The keys of a set: part 3c's count.
const KEYS: usize = 512;

/// The challenge ideals each key is intersected with, and the oracle's
/// challenge degrees they are sampled at in turn: part 3c's.
const CHALLENGE_IDEALS: usize = 8;
const CHALLENGE_DEGREES: usize = 3;

/// The keys whose discard rate is measured apart, and the further
/// challenge ideals of each. A key that discards one draw in a hundred
/// shows at least one discard among 256 with probability 0.92, and a key
/// with none among them has a rate below `3/256` at 95 % confidence.
const DEEP_KEYS: usize = 32;
const DEEP_CHALLENGES: usize = 256;

/// The width of the primality tests: 1,024 bits, above F8's bound and
/// F10's `e + 2` at every set.
type Test = DegreeLimbs<16>;

/// SHAKE256 of a prefix and a label, read as a stream.
///
/// **Public.** The prefix and the label are fixed text.
struct Stream(sha3::Shake256Reader);

impl Stream {
    /// The stream `measure_3c` names `label`.
    fn of_3c(label: &str) -> Self {
        Self::new(b"shekyl-prism stage 3c measurement: ", label)
    }

    /// A stream of this part.
    fn of_3d(label: &str) -> Self {
        Self::new(b"shekyl-prism stage 3d measurement: ", label)
    }

    fn new(prefix: &[u8], label: &str) -> Self {
        let mut hash = Shake256::default();
        hash.update(prefix);
        hash.update(label.as_bytes());
        Self(hash.finalize_xof())
    }
}

impl RandomSource for Stream {
    fn fill(&mut self, buffer: &mut [u8]) -> Result<(), SourceRefused> {
        self.0.read(buffer);
        Ok(())
    }
}

/// A value of a set's constants file, little-endian hex.
fn constant<const N: usize>(text: &str, name: &str) -> Int<N> {
    let hex = text
        .lines()
        .find_map(|line| line.strip_prefix(name))
        .expect("the constant is in the file")
        .trim();
    let bytes: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).expect("hexadecimal"))
        .collect();
    Int::from_le_bytes(&bytes).expect("the constant fits")
}

/// An integer of the oracle's file.
fn hexadecimal<const N: usize>(hex: &str) -> Int<N> {
    let digits = hex.strip_prefix("0x").expect("hexadecimal");
    let mut limbs = Vec::new();
    let mut end = digits.len();
    while end > 0 {
        let start = end.saturating_sub(16);
        limbs.push(u64::from_str_radix(&digits[start..end], 16).expect("hexadecimal"));
        end = start;
    }
    Int::from_le_limbs(&limbs, false).expect("the value fits")
}

/// A value at another count of limbs: it must fit.
fn resized<const A: usize, const B: usize>(value: &Int<A>) -> Int<B> {
    hexadecimal(&value.public_hex())
}

/// A challenge of the set in the oracle's file: its scalar, as the bytes
/// the intersection takes, and its degree.
fn challenge<const G: usize>(set: &str, index: usize, length: usize) -> (Vec<u8>, Int<G>) {
    let line = include_str!("../tests/data/ideal.tsv")
        .lines()
        .find(|line| line.starts_with(&format!("challenge\t{set}\t{index}\t")))
        .expect("the set has a challenge");
    let mut fields = line.rsplit('\t');
    let degree = hexadecimal::<G>(fields.next().expect("a degree"));
    let scalar = hexadecimal::<G>(fields.next().expect("a scalar"));
    let mut wide = vec![0u8; 8 * G];
    scalar.to_le_bytes(&mut wide).expect("the scalar fits");
    assert!(wide[length..].iter().all(|byte| *byte == 0));
    wide.truncate(length);
    (wide, degree)
}

/// An input of F10: the norm of an ideal and what Stage 2's reducer
/// returned for it.
///
/// **Public.** A fixture made from a public stream. It is in Stage 2's
/// secret type because that is the type F10 takes.
struct Input<const W: usize> {
    key: usize,
    norm: SecretInt<W>,
    reduced: Reduced<W>,
}

/// A key's intersection with the challenge ideal of a root drawn from
/// `source`, reduced as signing reduces it: an input of F10. `None` when
/// Stage 2 refuses the intersection, which is a discarded draw.
fn intersection<S, const W: usize, const D: usize, const G: usize>(
    key: &GuardedIdeal<S, W, D>,
    key_index: usize,
    (scalar, degree): &(Vec<u8>, Int<G>),
    prime: &Int<G>,
    bounds: &Bounds<W, D>,
    source: &mut Stream,
) -> Option<Input<W>>
where
    S: ReductionSet<W, D>,
{
    let root = sample_root(degree, prime, source).expect("a root");
    let residues = root.gaussian::<W>().expect("the residues fit");
    let meet = key.intersection(scalar, &residues)?;
    let total = meet.norm.clone();
    let reduced = Basis::from_intersection(&total, meet.u, meet.v, Class::Guarded, bounds)
        .reduce(Schedule::StepTable);
    Some(Input {
        key: key_index,
        norm: total,
        reduced,
    })
}

/// How a call ended.
///
/// **Public.** A fact of a call on a public fixture.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum End {
    Witness,
    /// The cap `passes`.
    Passes,
    /// One of F9's tests of the input.
    Shortest,
    /// Any other error: another cap, or an identity of F10.
    Other,
}

/// What one call counted.
///
/// **Public.** Counts of a call on a public fixture.
struct Record {
    end: End,
    /// `witness`, or the error as its `Debug` writes it: a variant and a
    /// name, no integer.
    label: String,
    halved: bool,
    passes: u32,
    generators: u32,
    events: [u32; Event::ALL.len()],
    conditions: [u32; 3],
    /// SHAKE256 of the witness's fifteen values as a fixture line has
    /// them, to compare an arm's witness with the plain arm's.
    witness: Option<[u8; 32]>,
}

/// One call of F10 on `input` at `exponent`, with `conditions` and the
/// cap `passes`, from the stream `label` names. Every measured call has
/// the library's cap, [`PASSES`]; [`kinds`] reaches the cap with a smaller.
fn call<S, const W: usize, const D: usize, const G: usize>(
    prime: &Int<G>,
    input: &Input<W>,
    exponent: u32,
    conditions: Conditions,
    passes: u32,
    label: &str,
) -> Record
where
    S: ReductionSet<W, D>,
{
    let caps = Caps {
        passes,
        per_generator: GENERATOR_PASSES,
        conditions,
    };
    let mut source = Stream::of_3d(label);
    let mut tally = Tally::new();
    // As `norm_equation` does it: the one exit, then the search.
    let found = leave::<W, G>(&input.norm).and_then(|norm| {
        let u = leave_each(&input.reduced.u)?;
        let v = leave_each(&input.reduced.v)?;
        let form = leave_each(&input.reduced.form)?;
        attempt::<Test, G>(
            prime,
            &norm,
            &u,
            &v,
            &form,
            exponent,
            S::E,
            &caps,
            &mut source,
            &mut tally,
        )
    });
    let label = match &found {
        Ok(_) => "witness".to_owned(),
        Err(error) => format!("{error:?}"),
    };
    let witness = found.as_ref().ok().map(|witness| {
        let mut hasher = Shake256::default();
        for value in witness.shown() {
            hasher.update(value.as_bytes());
            hasher.update(b"\n");
        }
        let mut digest = [0u8; 32];
        hasher.finalize_xof().read(&mut digest);
        digest
    });
    let (end, halved) = match found {
        Ok(witness) => (End::Witness, *witness.halved),
        Err(Error::Exhausted(Cap::Passes)) => (End::Passes, false),
        // Every name of F9 starts with the function's.
        Err(Error::Invariant(name)) if name.starts_with("shortest_equivalent: ") => {
            (End::Shortest, false)
        }
        Err(_) => (End::Other, false),
    };
    Record {
        end,
        label,
        halved,
        passes: *tally.passes,
        generators: *tally.generators,
        events: *tally.events,
        conditions: *tally.conditions,
        witness,
    }
}

/// `work(index)` for every index below `count`, on every core, in the
/// order of the indexes.
fn each<T: Send>(count: usize, work: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    let mut done: Vec<(usize, T)> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut out = Vec::new();
                    loop {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        if index >= count {
                            return out;
                        }
                        out.push((index, work(index)));
                    }
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| worker.join().expect("a worker"))
            .collect()
    });
    done.sort_by_key(|(index, _)| *index);
    done.into_iter().map(|(_, value)| value).collect()
}

/// The arms of the paired run: 3.6 as written; the reference's
/// conditions, both and each alone; and the refusal 3.6 derives, which
/// is the reference's on the sum with the third condition.
const ARMS: [(&str, [bool; 3]); 5] = [
    ("plain", [false, false, false]),
    ("both", [true, true, false]),
    ("generator", [true, false, false]),
    ("sum", [false, true, false]),
    ("derived", [false, true, true]),
];

/// The arms of the signing inputs at `t = e − 2`: 3.6 and the reference's
/// two conditions together. The other arms are run on the keys at both
/// exponents and on the signing inputs at `t = e`, the exponent the
/// native signer uses.
const PAIR: usize = 2;

/// The calls of each way of ending.
fn ends(name: &str, at: &str, records: &[Record]) {
    let mut labels = BTreeMap::new();
    for record in records {
        *labels.entry(record.label.as_str()).or_insert(0u64) += 1;
    }
    for (label, calls) in labels {
        println!("{name}\t{at}\t{label}\t{calls}");
    }
}

/// The calls that ended each way: with a witness, at the cap `passes`,
/// at one of F9's tests of the input, and any other way. The pooled
/// lines and the discard lines are both written from this count, and
/// [`kinds`] reaches each of the four.
fn by_end(records: &[Record]) -> [u64; 4] {
    [End::Witness, End::Passes, End::Shortest, End::Other]
        .map(|end| records.iter().filter(|record| record.end == end).count() as u64)
}

/// The pooled figures of one kind of input, one exponent and one arm.
fn pooled(set: &str, kind: &str, exponent: u32, arm: &str, records: &[Record]) {
    let at = format!("{set}\t{kind}\t{exponent}\t{arm}");
    let [witnesses, passes, shortest, other] = by_end(records);
    println!("f10-calls\t{at}\t{}", records.len());
    println!("f10-witnesses\t{at}\t{witnesses}");
    println!("f10-exhausted-passes\t{at}\t{passes}");
    println!("f10-refused-by-f9\t{at}\t{shortest}");
    println!("f10-other-ends\t{at}\t{other}");
    ends("f10-end", &at, records);
    let halved = records.iter().filter(|record| record.halved).count();
    println!("f10-halved\t{at}\t{halved}");
    for (name, read) in [
        (
            "passes",
            (|record: &Record| record.passes) as fn(&Record) -> u32,
        ),
        ("generators", |record: &Record| record.generators),
    ] {
        let total: u64 = records.iter().map(|record| u64::from(read(record))).sum();
        let most = records.iter().map(read).max().unwrap_or(0);
        println!("f10-{name}-total\t{at}\t{total}");
        println!("f10-{name}-most\t{at}\t{most}");
        // By the power of two below the count: 1, 2 to 3, 4 to 7, ...
        let mut spread = BTreeMap::new();
        for record in records {
            *spread.entry(read(record).max(1).ilog2()).or_insert(0u64) += 1;
        }
        for (power, calls) in spread {
            println!("f10-{name}-log2\t{at}\t{power}\t{calls}");
        }
    }
    for (index, event) in Event::ALL.iter().enumerate() {
        let total: u64 = records
            .iter()
            .map(|record| u64::from(record.events[index]))
            .sum();
        println!("f10-event\t{at}\t{}\t{total}", event.name());
    }
    for (index, name) in ["generator_norm", "M_zero_mod_8", "M_four_mod_8_n_even"]
        .iter()
        .enumerate()
    {
        let total: u64 = records
            .iter()
            .map(|record| u64::from(record.conditions[index]))
            .sum();
        println!("f10-condition\t{at}\t{name}\t{total}");
    }
}

/// An arm's witnesses against the plain arm's, call by call on the same
/// input and stream: the calls where both return the same witness, where
/// both return one and they differ, where the plain arm alone returns
/// one, where this arm alone does, and where neither does.
fn against_plain<'a>(pairs: impl Iterator<Item = (&'a Record, &'a Record)>) -> [u64; 5] {
    let mut counts = [0u64; 5];
    for (with, without) in pairs {
        let index = match (&with.witness, &without.witness) {
            (Some(ours), Some(plain)) if ours == plain => 0,
            (Some(_), Some(_)) => 1,
            (None, Some(_)) => 2,
            (Some(_), None) => 3,
            (None, None) => 4,
        };
        counts[index] += 1;
    }
    counts
}

/// One arm's calls split by the parity of the input's least norm `n`,
/// which F9 gives: calls, witnesses, passes, generators, the passes that
/// reached F5, the calls with fewer passes than the plain arm's call
/// on the same input and stream, the same, and more, and the five counts
/// of [`against_plain`]. The third condition
/// refuses nothing when `n` is odd, so the arm `derived` is the arm `sum`
/// there, and on the inputs with `n` even it is the refusal of every
/// `M ≡ 0` modulo 4.
fn by_parity(at: &str, even: &[Option<bool>], records: &[Record], plain: &[Record]) {
    const REACHED_F5: [&str; 7] = [
        "F5_none",
        "even_first_degree",
        "untransformed",
        "one_accept",
        "one_drop",
        "i_accept",
        "i_drop",
    ];
    for (name, wanted) in [
        ("even", Some(true)),
        ("odd", Some(false)),
        ("refused-by-f9", None),
    ] {
        let chosen: Vec<(&Record, &Record)> = records
            .iter()
            .zip(plain)
            .zip(even)
            .filter(|(_, parity)| **parity == wanted)
            .map(|(pair, _)| pair)
            .collect();
        let witnesses = chosen
            .iter()
            .filter(|(record, _)| record.end == End::Witness)
            .count();
        let total = |read: fn(&Record) -> u64| -> u64 {
            chosen.iter().map(|(record, _)| read(record)).sum()
        };
        let passes = total(|record| u64::from(record.passes));
        let generators = total(|record| u64::from(record.generators));
        let searched = total(|record| {
            Event::ALL
                .iter()
                .enumerate()
                .filter(|(_, event)| REACHED_F5.contains(&event.name()))
                .map(|(index, _)| u64::from(record.events[index]))
                .sum()
        });
        let (mut fewer, mut equal, mut more) = (0u64, 0u64, 0u64);
        for (with, without) in &chosen {
            match with.passes.cmp(&without.passes) {
                std::cmp::Ordering::Less => fewer += 1,
                std::cmp::Ordering::Equal => equal += 1,
                std::cmp::Ordering::Greater => more += 1,
            }
        }
        let [same, another, lost, gained, neither] = against_plain(chosen.iter().copied());
        println!(
            "f10-by-parity\t{at}\t{name}\t{}\t{witnesses}\t{passes}\t{generators}\t{searched}\t{fewer}\t{equal}\t{more}\t{same}\t{another}\t{lost}\t{gained}\t{neither}",
            chosen.len()
        );
    }
}

/// Every measurement of one set. `candidates` and `even` are two figures
/// of part 3c's measurement on its 512 keys (the notebook's entry of
/// 2026-12-25): the candidates F8 drew in all, and the intersections
/// whose least norm is even. This run must count the same, or its keys
/// are not part 3c's.
fn run<S, const W: usize, const D: usize, const G: usize>(text: &str, candidates: u64, even: u64)
where
    S: ReductionSet<W, D>,
{
    let set = S::NAME;
    let prime_narrow = prism_ideal::field_prime::<S, W, D>().expect("the set has a prime");
    let prime: Int<G> = resized(&prime_narrow);
    let norm = constant::<G>(text, "secret_norm ");
    let narrow = constant::<W>(text, "secret_norm ");
    let bounds = Bounds::<W, D>::new::<S>().expect("the set's bounds fit");
    let secret_norm = SecretInt::from_public(&narrow);
    let challenges: Vec<(Vec<u8>, Int<G>)> = (0..CHALLENGE_DEGREES)
        .map(|index| challenge::<G>(set, index, S::S_LEN))
        .collect();

    // Part 3c's keys and intersections, from its stream, draw for draw.
    let mut source = Stream::of_3c(&format!("{set} F8 keys"));
    let (mut keys, mut signing) = (Vec::new(), Vec::new());
    let mut deep = Vec::new();
    let (mut no_key, mut unmet) = (0u64, 0u64);
    let (mut drawn, mut least_even) = (0u64, 0u64);
    for key_index in 0..KEYS {
        let root = sample_root(&norm, &prime, &mut source).expect("a root");
        let lifted = root.generic::<W>().expect("the lift fits");
        let (u, v) = GenericHnf::from_norm_and_root(&secret_norm, &lifted).generators();
        let reduced = Basis::from_intersection(&secret_norm, u, v, Class::Generic, &bounds)
            .reduce(Schedule::StepTable);
        let found = match small_prime_equivalent::<S, Test, W, D, G>(
            &prime,
            &narrow,
            &reduced,
            &bounds,
            &mut source,
        ) {
            Ok(found) => found,
            Err(Error::Exhausted(Cap::Box) | Error::RefusedClass) => {
                no_key += 1;
                continue;
            }
            Err(error) => panic!("F8 at {set}: {error:?}"),
        };
        drawn += u64::from(found.candidates());
        let key_norm = SecretInt::from_public(&resized::<G, W>(found.norm()));
        let (key, key_reduced) = found.into_ideal();
        keys.push(Input {
            key: key_index,
            norm: key_norm,
            reduced: key_reduced,
        });
        let meet = |source: &mut Stream, index: usize, into: &mut Vec<Input<W>>| {
            let challenge = &challenges[index % CHALLENGE_DEGREES];
            let met = intersection(&key, key_index, challenge, &prime, &bounds, source);
            let kept = met.is_some();
            into.extend(met);
            kept
        };
        for index in 0..CHALLENGE_IDEALS {
            let before = signing.len();
            unmet += u64::from(!meet(&mut source, index, &mut signing));
            if let Some(input) = signing.get(before) {
                let least = shortest_equivalent::<W, G>(&prime, &input.norm, &input.reduced)
                    .expect("F9 on an intersection of part 3c");
                least_even += u64::from(!least.norm().is_odd());
            }
        }
        // The further challenge ideals of the first keys, from a stream
        // of the key's own, so that part 3c's stream is read as it was.
        if deep.len() < DEEP_KEYS {
            let mut own = Stream::of_3d(&format!("{set} challenges of key {key_index}"));
            let mut inputs = Vec::new();
            let mut refused = 0u64;
            for index in 0..DEEP_CHALLENGES {
                refused += u64::from(!meet(&mut own, index, &mut inputs));
            }
            deep.push((key_index, refused, inputs));
        }
    }
    println!("keys\t{set}\t{}", keys.len());
    println!("f8-candidates-total\t{set}\t{drawn}");
    println!("f9-even\t{set}\tsigning\t{least_even}");
    assert_eq!(
        (drawn, least_even),
        (candidates, even),
        "the keys and intersections are not part 3c's"
    );
    println!("keys-not-made\t{set}\t{no_key}");
    println!("signing-intersections\t{set}\t{}", signing.len());
    println!("signing-intersection-refused\t{set}\t{unmet}");
    println!("cap-passes\t{set}\t{PASSES}");
    println!("cap-per-generator\t{set}\t{PER_GENERATOR}");

    // The pooled row of 3.10 and the paired run of O-3.3.
    for (kind, inputs) in [("key", &keys), ("signing", &signing)] {
        // Whether each input's least norm is even, by F9.
        let even: Vec<Option<bool>> = each(inputs.len(), |index| {
            let input = &inputs[index];
            shortest_equivalent::<W, G>(&prime, &input.norm, &input.reduced)
                .ok()
                .map(|least| !least.norm().is_odd())
        });
        for exponent in [S::E, S::E - 2] {
            let arms = if kind == "key" || exponent == S::E {
                ARMS.len()
            } else {
                PAIR
            };
            let mut plain: Vec<Record> = Vec::new();
            for (arm, switches) in &ARMS[..arms] {
                let records = each(inputs.len(), |index| {
                    let input = &inputs[index];
                    let conditions = Conditions {
                        generator_norm: switches[0],
                        sum_modulo_eight: switches[1],
                        sum_even_norm: switches[2],
                    };
                    let label = format!("{set} F10 {kind} {} {index} {exponent}", input.key);
                    call::<S, W, D, G>(&prime, input, exponent, conditions, PASSES, &label)
                });
                pooled(set, kind, exponent, arm, &records);
                let at = format!("{set}\t{kind}\t{exponent}\t{arm}");
                // Each call that returned no witness, with its key.
                for (input, record) in inputs.iter().zip(&records) {
                    if record.end != End::Witness {
                        println!("f10-no-witness\t{at}\t{}\t{}", input.key, record.label);
                    }
                }
                // Against the plain arm, call by call: the same input and
                // the same stream, so the passes are equal until a
                // condition refuses.
                if plain.is_empty() {
                    by_parity(&at, &even, &records, &records);
                    plain = records;
                } else {
                    by_parity(&at, &even, &records, &plain);
                    let (mut fewer, mut equal, mut more) = (0u64, 0u64, 0u64);
                    for (with, without) in records.iter().zip(&plain) {
                        match with.passes.cmp(&without.passes) {
                            std::cmp::Ordering::Less => fewer += 1,
                            std::cmp::Ordering::Equal => equal += 1,
                            std::cmp::Ordering::Greater => more += 1,
                        }
                    }
                    println!("f10-passes-against-plain\t{at}\t{fewer}\t{equal}\t{more}");
                    let [same, another, lost, gained, neither] =
                        against_plain(records.iter().zip(&plain));
                    println!(
                        "f10-witness-against-plain\t{at}\t{same}\t{another}\t{lost}\t{gained}\t{neither}"
                    );
                }
            }
        }
    }

    // The discard rate of a signing draw, key by key, at t = e.
    let (mut draws, mut discards, mut largest) = (0u64, 0u64, 0u64);
    let mut every = Vec::new();
    for (key_index, refused, inputs) in &deep {
        let records = each(inputs.len(), |index| {
            let label = format!("{set} F10 deep {key_index} {index}");
            let plain = PLAIN;
            call::<S, W, D, G>(&prime, &inputs[index], S::E, plain, PASSES, &label)
        });
        let [_, passes, shortest, other] = by_end(&records);
        let discarded = refused + shortest + passes + other;
        let total: u64 = records.iter().map(|record| u64::from(record.passes)).sum();
        let most = records
            .iter()
            .map(|record| record.passes)
            .max()
            .unwrap_or(0);
        println!(
            "discard-key\t{set}\t{key_index}\t{DEEP_CHALLENGES}\t{refused}\t{shortest}\t{passes}\t{other}\t{total}\t{most}"
        );
        every.extend(records);
        draws += DEEP_CHALLENGES as u64;
        discards += discarded;
        largest = largest.max(discarded);
    }
    println!("discard-keys\t{set}\t{}", deep.len());
    println!("discard-draws\t{set}\t{draws}");
    println!("discard-pooled\t{set}\t{discards}");
    println!("discard-largest-for-a-key\t{set}\t{largest}");
    ends("discard-end", set, &every);
}

/// A set's first key and that key's first intersection, as [`run`] makes
/// them, with what made them.
///
/// **Public.** Fixtures from public streams.
struct First<S: ReductionSet<W, D>, const W: usize, const D: usize, const G: usize> {
    prime: Int<G>,
    bounds: Bounds<W, D>,
    challenge: (Vec<u8>, Int<G>),
    ideal: GuardedIdeal<S, W, D>,
    key: Input<W>,
    signing: Input<W>,
}

fn first<S, const W: usize, const D: usize, const G: usize>(text: &str) -> First<S, W, D, G>
where
    S: ReductionSet<W, D>,
{
    let set = S::NAME;
    let prime_narrow = prism_ideal::field_prime::<S, W, D>().expect("the set has a prime");
    let prime: Int<G> = resized(&prime_narrow);
    let norm = constant::<G>(text, "secret_norm ");
    let narrow = constant::<W>(text, "secret_norm ");
    let bounds = Bounds::<W, D>::new::<S>().expect("the set's bounds fit");
    let secret_norm = SecretInt::from_public(&narrow);
    let challenge = challenge::<G>(set, 0, S::S_LEN);
    let mut source = Stream::of_3c(&format!("{set} F8 keys"));
    let root = sample_root(&norm, &prime, &mut source).expect("a root");
    let lifted = root.generic::<W>().expect("the lift fits");
    let (u, v) = GenericHnf::from_norm_and_root(&secret_norm, &lifted).generators();
    let reduced = Basis::from_intersection(&secret_norm, u, v, Class::Generic, &bounds)
        .reduce(Schedule::StepTable);
    let found =
        small_prime_equivalent::<S, Test, W, D, G>(&prime, &narrow, &reduced, &bounds, &mut source)
            .expect("the first key of part 3c");
    let key_norm = SecretInt::from_public(&resized::<G, W>(found.norm()));
    let (ideal, key_reduced) = found.into_ideal();
    let signing = intersection(&ideal, 0, &challenge, &prime, &bounds, &mut source)
        .expect("the first intersection of part 3c");
    First {
        prime,
        bounds,
        challenge,
        ideal,
        key: Input {
            key: 0,
            norm: key_norm,
            reduced: key_reduced,
        },
        signing,
    }
}

/// The harness's path against the public function's. On the set's first
/// key and that key's first intersection, at both exponents, the same
/// input and the same stream go through [`norm_equation`] and through
/// [`call`] with the conditions off: the passes, the generators, every
/// event and the bit `b` must be equal. So what [`run`] counts in its
/// plain arm is what the public function counts.
fn public_path<S, const W: usize, const D: usize, const G: usize>(text: &str)
where
    S: ReductionSet<W, D>,
{
    let set = S::NAME;
    let first = first::<S, W, D, G>(text);
    let prime = &first.prime;
    let mut calls = 0;
    for (kind, input) in [("key", &first.key), ("signing", &first.signing)] {
        for exponent in [S::E, S::E - 2] {
            // The label `run` gives this call.
            let label = format!("{set} F10 {kind} 0 0 {exponent}");
            let record = call::<S, W, D, G>(prime, input, exponent, PLAIN, PASSES, &label);
            let mut stream = Stream::of_3d(&label);
            let solution = norm_equation::<S, Test, W, D, G>(
                prime,
                &input.norm,
                &input.reduced,
                exponent,
                &mut stream,
            )
            .unwrap_or_else(|error| panic!("{label}: {error:?}"));
            assert!(record.end == End::Witness, "{label}");
            assert_eq!(solution.passes(), record.passes, "{label}");
            assert_eq!(solution.generators(), record.generators, "{label}");
            assert_eq!(
                Event::ALL.map(|event| solution.count(event)),
                record.events,
                "{label}"
            );
            assert_eq!(solution.halved(), record.halved, "{label}");
            assert!(record.passes > 0 && record.generators > 0, "{label}");
            calls += 1;
        }
    }
    println!("public-path-agrees\t{set}\t{calls}");
}

/// Each kind of discarded draw, reached once through the code that
/// counts it. [`run`] counts a signing draw as discarded when Stage 2
/// refuses the intersection, when F9 refuses its input, when F10 ends at
/// the cap `passes`, and when a call ends any other way. A measurement
/// that counts none of a kind shows nothing unless that kind would have
/// been counted, so each is made to happen here on the set's first key:
///
/// - the intersection refused: a challenge scalar of no bytes, through
///   [`intersection`], which is what `run` calls;
/// - F9's refusal: the key's norm with the intersection's reduced basis;
/// - the cap `passes`: the first intersection's call with the cap at one
///   pass, where the call `run` makes takes more than one;
/// - any other end: an exponent below F10's range.
///
/// The calls are then counted by [`by_end`] in unequal numbers: one
/// witness, two at the cap, three refused by F9 and four other ends. A
/// count that put one kind under another's name would give one of each
/// for one of each, and does not give these four figures.
fn kinds<S, const W: usize, const D: usize, const G: usize>(text: &str)
where
    S: ReductionSet<W, D>,
{
    let set = S::NAME;
    let First {
        prime,
        bounds,
        challenge,
        ideal,
        key,
        signing,
    } = first::<S, W, D, G>(text);
    let label = format!("{set} F10 signing 0 0 {}", S::E);
    let at = |input: &Input<W>, exponent: u32, passes: u32| {
        call::<S, W, D, G>(&prime, input, exponent, PLAIN, passes, &label)
    };

    let mut own = Stream::of_3d(&format!("{set} a refused intersection"));
    let no_scalar = (Vec::new(), challenge.1.clone());
    let refused = intersection(&ideal, 0, &no_scalar, &prime, &bounds, &mut own).is_none();
    assert!(refused, "{set}: a scalar of no bytes is not refused");
    // The same stream and the set's own scalar: an intersection.
    let mut own = Stream::of_3d(&format!("{set} a refused intersection"));
    assert!(
        intersection(&ideal, 0, &challenge, &prime, &bounds, &mut own).is_some(),
        "{set}: the stream of the refused intersection gives none with the set's scalar"
    );

    let witness = at(&signing, S::E, PASSES);
    assert!(
        witness.end == End::Witness && witness.passes > 1,
        "{set}: {}",
        witness.label
    );
    let capped = at(&signing, S::E, 1);
    assert!(
        capped.end == End::Passes && capped.passes == 1,
        "{set}: {}",
        capped.label
    );
    let outside = at(&signing, 3, PASSES);
    assert!(
        outside.end == End::Other && outside.passes == 0,
        "{set}: {}",
        outside.label
    );
    // The further calls of each kind, for the unequal count below.
    let mut further = vec![at(&signing, S::E, 1)];
    further.extend((0..3).map(|_| at(&signing, 3, PASSES)));
    let mixed = Input {
        key: 0,
        norm: key.norm,
        reduced: signing.reduced,
    };
    let shortest = at(&mixed, S::E, PASSES);
    assert!(
        shortest.end == End::Shortest && shortest.passes == 0,
        "{set}: {}",
        shortest.label
    );

    let labels = [&capped, &shortest, &outside].map(|record| record.label.clone());
    further.extend((0..2).map(|_| at(&mixed, S::E, PASSES)));
    further.extend([witness, capped, shortest, outside]);
    assert_eq!(by_end(&further), [1, 2, 3, 4], "{set}");
    println!(
        "kinds-counted\t{set}\trefused\t{}\t{}\t{}\t{}",
        u8::from(refused),
        labels[0],
        labels[1],
        labels[2]
    );
}

mod tests {
    use super::{kinds, public_path, run};
    use prism_field::{P248, P324, P376, P500, P664};

    #[test]
    #[ignore = "a check of the measurement's path: run by name, in release"]
    fn public_path_at_every_set() {
        public_path::<P248, 11, 22, 26>(include_str!("../../prism-vectors/data/signer/p248.txt"));
        public_path::<P324, 14, 28, 33>(include_str!("../../prism-vectors/data/signer/p324.txt"));
        public_path::<P376, 16, 32, 38>(include_str!("../../prism-vectors/data/signer/p376.txt"));
        public_path::<P500, 21, 42, 49>(include_str!("../../prism-vectors/data/signer/p500.txt"));
        public_path::<P664, 27, 54, 65>(include_str!("../../prism-vectors/data/signer/p664.txt"));
    }

    #[test]
    #[ignore = "a check of the measurement's counts: run by name, in release"]
    fn each_kind_of_discard_is_counted_at_every_set() {
        kinds::<P248, 11, 22, 26>(include_str!("../../prism-vectors/data/signer/p248.txt"));
        kinds::<P324, 14, 28, 33>(include_str!("../../prism-vectors/data/signer/p324.txt"));
        kinds::<P376, 16, 32, 38>(include_str!("../../prism-vectors/data/signer/p376.txt"));
        kinds::<P500, 21, 42, 49>(include_str!("../../prism-vectors/data/signer/p500.txt"));
        kinds::<P664, 27, 54, 65>(include_str!("../../prism-vectors/data/signer/p664.txt"));
    }

    #[test]
    #[ignore = "a measurement: run by name, in release"]
    fn p248() {
        run::<P248, 11, 22, 26>(
            include_str!("../../prism-vectors/data/signer/p248.txt"),
            76_328,
            2_048,
        );
    }

    #[test]
    #[ignore = "a measurement: run by name, in release"]
    fn p324() {
        run::<P324, 14, 28, 33>(
            include_str!("../../prism-vectors/data/signer/p324.txt"),
            98_962,
            2_046,
        );
    }

    #[test]
    #[ignore = "a measurement: run by name, in release"]
    fn p376() {
        run::<P376, 16, 32, 38>(
            include_str!("../../prism-vectors/data/signer/p376.txt"),
            116_875,
            2_064,
        );
    }

    #[test]
    #[ignore = "a measurement: run by name, in release"]
    fn p500() {
        run::<P500, 21, 42, 49>(
            include_str!("../../prism-vectors/data/signer/p500.txt"),
            143_801,
            2_063,
        );
    }

    #[test]
    #[ignore = "a measurement: run by name, in release"]
    fn p664() {
        run::<P664, 27, 54, 65>(
            include_str!("../../prism-vectors/data/signer/p664.txt"),
            203_460,
            2_025,
        );
    }
}
