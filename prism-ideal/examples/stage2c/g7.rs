// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! Development timing harness for the P248 protocol in SIGNER_SPEC §0.
use super::{corpus_rows::scalar, of_class, reference_runs_first, Fixture};
use prism_ideal::{
    field_prime, geometry,
    reduce::{Basis, Bounds, Class, ReductionSet, Schedule},
    GenericHnf, GuardedIdeal, Vector,
};
use prism_int::SecretInt;
use std::{
    hint::black_box,
    num::{NonZeroU64, NonZeroUsize},
    time::Instant,
};

#[derive(Clone, Copy)]
pub enum Experiment {
    Split(NonZeroUsize, NonZeroU64),
    Matched(NonZeroUsize),
    V2(NonZeroUsize, NonZeroU64),
}

impl Experiment {
    pub fn parse(args: &[String]) -> Self {
        match args {
            [mode, count] if mode == "matched" => {
                Self::Matched(count.parse().expect("positive repeat count"))
            }
            [mode, rounds, seed] if mode == "split" || mode == "v2" => {
                let rounds = rounds.parse().expect("positive round count");
                let seed = seed.parse().expect("nonzero shuffle seed");
                if mode == "split" {
                    Self::Split(rounds, seed)
                } else {
                    Self::V2(rounds, seed)
                }
            }
            _ => {
                panic!("expected bench, timing REPEATS, matched REPEATS, or (split|v2) ROUNDS SEED")
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Phase {
    Constructor,
    Reduction,
    Full,
    Inverse,
    Hermitian,
    Timer,
}
impl Phase {
    const SPLIT: [Self; 6] = [
        Self::Constructor,
        Self::Reduction,
        Self::Full,
        Self::Inverse,
        Self::Hermitian,
        Self::Timer,
    ];
    fn token(self) -> &'static str {
        match self {
            Self::Constructor => "reducer_constructor",
            Self::Reduction => "red",
            Self::Full => "full",
            Self::Inverse => "inv",
            Self::Hermitian => "herm",
            Self::Timer => "nop",
        }
    }
}

#[derive(Clone)]
struct Inputs<const W: usize> {
    norm: SecretInt<W>,
    u: Vector<W>,
    v: Vector<W>,
}

impl<const W: usize> From<&Fixture<W>> for Inputs<W> {
    fn from(case: &Fixture<W>) -> Self {
        Self {
            norm: case.row.norm.clone(),
            u: case.row.u.clone(),
            v: case.row.v.clone(),
        }
    }
}

fn elapsed(work: impl FnOnce(), delay_ns: u128) -> u128 {
    let start = Instant::now();
    work();
    if delay_ns != 0 {
        let spin = Instant::now();
        while spin.elapsed().as_nanos() < delay_ns {
            std::hint::spin_loop();
        }
    }
    start.elapsed().as_nanos()
}

struct Session<'a, const W: usize, const D: usize> {
    bounds: &'a Bounds<W, D>,
    prime: SecretInt<D>,
    class: Class,
}

impl<const W: usize, const D: usize> Session<'_, W, D> {
    fn phase(&self, phase: Phase, input: &Inputs<W>, delay: u128) -> u128 {
        let basis =
            |i: Inputs<W>| Basis::from_intersection(&i.norm, i.u, i.v, self.class, self.bounds);
        match phase {
            Phase::Full | Phase::Constructor => {
                let input = black_box(input.clone());
                elapsed(
                    move || {
                        let basis = Basis::from_intersection(
                            &input.norm,
                            input.u,
                            input.v,
                            self.class,
                            self.bounds,
                        );
                        if matches!(phase, Phase::Full) {
                            drop(black_box(basis.reduce(Schedule::StepTable)));
                        } else {
                            drop(black_box(basis));
                        }
                        drop(input.norm);
                    },
                    delay,
                )
            }
            Phase::Reduction => {
                let basis = black_box(basis(input.clone()));
                elapsed(|| drop(black_box(basis.reduce(Schedule::StepTable))), delay)
            }
            Phase::Inverse => {
                let norm = black_box(input.norm.clone());
                elapsed(
                    move || {
                        drop(black_box(geometry::inverse_odd(&norm)));
                        drop(norm);
                    },
                    delay,
                )
            }
            Phase::Hermitian => {
                let u = black_box(input.u.each_ref().map(SecretInt::resize::<D>));
                let v = black_box(input.v.each_ref().map(SecretInt::resize::<D>));
                elapsed(
                    move || {
                        drop(black_box((
                            geometry::hermitian(&u, &u, &self.prime),
                            geometry::hermitian(&v, &v, &self.prime),
                            geometry::hermitian(&v, &u, &self.prime),
                        )));
                        drop((u, v));
                    },
                    delay,
                )
            }
            Phase::Timer => elapsed(|| black_box(()), delay),
        }
    }
}

// xorshift64* and Fisher-Yates over public experiment cells.
struct Shuffle(u64);
impl Shuffle {
    fn index(&mut self, count: usize) -> usize {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) % count as u64) as usize
    }
    fn reorder<T>(&mut self, cells: &mut [T]) {
        for i in (1..cells.len()).rev() {
            cells.swap(i, self.index(i + 1));
        }
    }
}

fn split<const W: usize, const D: usize>(
    s: &Session<W, D>,
    cases: &[Inputs<W>],
    rounds: usize,
    mut rng: Shuffle,
) {
    for input in cases {
        for phase in Phase::SPLIT {
            black_box(s.phase(phase, input, 0));
        }
    }
    let mut cells: Vec<_> = (0..=cases.len())
        .flat_map(|i| Phase::SPLIT.map(|p| (i, p)))
        .collect();
    for round in 0..rounds {
        rng.reorder(&mut cells);
        for (pos, &(i, p)) in cells.iter().enumerate() {
            let ns = s.phase(p, &cases[i % cases.len()], 0);
            println!(
                "split,p248,{},{i},{},{round},{pos},{ns}",
                s.class.token(),
                p.token()
            );
        }
    }
}

fn matched<const W: usize, const D: usize>(s: &Session<W, D>, cases: &[Inputs<W>], repeats: usize) {
    let injection = match (
        std::env::var("STAGE2C_INJECT_INDEX").ok(),
        std::env::var("STAGE2C_INJECT_NS").ok(),
    ) {
        (None, None) => None,
        (Some(index), Some(delay)) => Some((
            index.parse::<usize>().expect("injected index"),
            delay.parse::<u128>().expect("injected delay"),
        )),
        _ => panic!("matched injection requires both index and delay"),
    };
    let measure = |input, delay| {
        black_box(s.phase(Phase::Full, input, 0));
        s.phase(Phase::Full, input, delay)
    };
    for i in 1..=cases.len() {
        let other = &cases[i % cases.len()];
        let delay = injection
            .filter(|(index, _)| *index == i)
            .map_or(0, |(_, d)| d);
        for repeat in 0..repeats {
            let first = reference_runs_first(repeat);
            let (a, b) = if first {
                (measure(&cases[0], 0), measure(other, delay))
            } else {
                let b = measure(other, delay);
                (measure(&cases[0], 0), b)
            };
            println!(
                "matched,p248,{},{},{i},{repeat},{first},{a},{b}",
                s.class.token(),
                Schedule::StepTable.token()
            );
        }
    }
}

#[derive(Clone)]
struct Admission<const W: usize> {
    hnf: GenericHnf<W>,
    reduced: Inputs<W>,
}

impl<const W: usize> Admission<W> {
    fn prepare<S: ReductionSet<W, D>, const D: usize>(
        fields: [&str; 3],
        bounds: &Bounds<W, D>,
    ) -> Self {
        let [norm, x, y] = fields.map(scalar::<W>);
        let root = [x, y];
        let hnf = GenericHnf::from_norm_and_root(&norm, &root);
        let (_, pair) = Basis::secret_candidate::<S, D>(&norm, &root, bounds)
            .expect("fixture or pool key failed admission");
        Self {
            hnf,
            reduced: Inputs {
                norm,
                u: pair.u,
                v: pair.v,
            },
        }
    }
    fn measure<S: ReductionSet<W, D>, const D: usize>(&self, delay: u128) -> u128 {
        let input = black_box(self.reduced.clone());
        let columns = black_box(self.hnf.columns());
        elapsed(
            move || {
                drop(black_box(GuardedIdeal::<S, W, D>::admit(
                    input.norm, columns, input.u, input.v,
                )))
            },
            delay,
        )
    }
}

#[derive(Clone)]
struct Case<const W: usize> {
    reducer: Inputs<W>,
    admission: Admission<W>,
}
impl<const W: usize> Case<W> {
    fn key(admission: Admission<W>) -> Self {
        let (u, v) = admission.hnf.generators();
        Self {
            reducer: Inputs {
                norm: admission.reduced.norm.clone(),
                u,
                v,
            },
            admission,
        }
    }
}

#[derive(Clone, Copy)]
enum Arm {
    Fixture(usize),
    Null,
    Low,
    Middle,
    High,
    Fixed,
    Random,
}
impl Arm {
    fn token(self) -> String {
        match self {
            Self::Fixture(i) => format!("f{i}"),
            Self::Null => "null".into(),
            Self::Low => "injL".into(),
            Self::Middle => "injM".into(),
            Self::High => "injH".into(),
            Self::Fixed => "kfix".into(),
            Self::Random => "krand".into(),
        }
    }
}
#[derive(Clone, Copy)]
enum CampaignPhase {
    Reducer(Phase),
    Admission,
}
impl CampaignPhase {
    const ALL: [Self; 4] = [
        Self::Reducer(Phase::Constructor),
        Self::Reducer(Phase::Hermitian),
        Self::Reducer(Phase::Full),
        Self::Admission,
    ];
    fn token(self) -> &'static str {
        match self {
            Self::Admission => "admission",
            Self::Reducer(p) => p.token(),
        }
    }
    fn delay(self, arm: Arm) -> u128 {
        let levels = match self {
            Self::Reducer(Phase::Full) => [1600, 3200, 6400],
            _ => [100, 200, 400],
        };
        match arm {
            Arm::Low => levels[0],
            Arm::Middle => levels[1],
            Arm::High => levels[2],
            _ => 0,
        }
    }
}

fn campaign<S: ReductionSet<W, D>, const W: usize, const D: usize>(
    s: &Session<W, D>,
    cases: Vec<Inputs<W>>,
    ideals: &str,
    rounds: usize,
    seed: NonZeroU64,
) {
    let mut rng = Shuffle(seed.get());
    const LAYOUT_PAD_RANGE: usize = 8192;
    let pad = rng.index(LAYOUT_PAD_RANGE);
    let _layout = black_box(vec![0u8; pad]);
    let mut keys = ideals.lines().map(|line| {
        let mut fields = line.split_whitespace();
        Admission::prepare::<S, D>(
            std::array::from_fn(|_| fields.next().expect("ideal norm and root")),
            s.bounds,
        )
    });
    let fixed = Case::key(keys.next().expect("fixed corpus key"));
    let fixtures: Vec<_> = cases
        .into_iter()
        .map(|reducer| Case {
            reducer,
            admission: keys.next().expect("admission panel too short"),
        })
        .collect();
    assert!(keys.next().is_none(), "unassigned admission fixture");
    let path = std::env::var("STAGE2C_KEYPOOL").expect("STAGE2C_KEYPOOL");
    let pool: Vec<_> = std::fs::read_to_string(path)
        .expect("public key pool")
        .lines()
        .map(|line| {
            let fields: Vec<_> = line.split_whitespace().collect();
            Case::key(Admission::prepare::<S, D>(
                fields.try_into().expect("pool rows must contain norm x y"),
                s.bounds,
            ))
        })
        .collect();
    assert!(!pool.is_empty(), "empty key pool");
    let mut perm: Vec<_> = (0..fixtures.len()).collect();
    rng.reorder(&mut perm);
    let reference = perm[0];
    let mut arms: Vec<_> = perm.iter().copied().map(Arm::Fixture).collect();
    arms.extend([
        Arm::Null,
        Arm::Low,
        Arm::Middle,
        Arm::High,
        Arm::Fixed,
        Arm::Random,
    ]);
    println!(
        "v2meta,p248,seed={seed},pad={pad},perm={},reference=f{reference},pool={}",
        perm.iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join("-"),
        pool.len()
    );
    let mut slot = Box::new(fixtures[reference].clone());
    let mut cell = |arm: Arm, phase: CampaignPhase, rng: &mut Shuffle| {
        let datum = match arm {
            Arm::Fixture(i) => &fixtures[i],
            Arm::Fixed => &fixed,
            Arm::Random => &pool[rng.index(pool.len())],
            _ => &fixtures[reference],
        };
        slot.as_mut().clone_from(datum);
        let slot = black_box(slot.as_ref());
        let measure = |delay| match phase {
            CampaignPhase::Admission => slot.admission.measure::<S, D>(delay),
            CampaignPhase::Reducer(p) => s.phase(p, &slot.reducer, delay),
        };
        black_box(measure(0));
        measure(phase.delay(arm))
    };
    let mut cells: Vec<_> = arms
        .into_iter()
        .flat_map(|arm| CampaignPhase::ALL.map(|phase| (arm, phase)))
        .collect();
    for &(arm, phase) in &cells {
        black_box(cell(arm, phase, &mut rng));
    }
    for round in 0..rounds {
        rng.reorder(&mut cells);
        for (pos, &(arm, phase)) in cells.iter().enumerate() {
            let ns = cell(arm, phase, &mut rng);
            println!(
                "v2,p248,{},{},{},{round},{pos},{ns}",
                s.class.token(),
                arm.token(),
                phase.token()
            );
        }
    }
}

pub(super) fn run<S: ReductionSet<W, D>, const W: usize, const D: usize>(
    experiment: Experiment,
    fixtures: &[Fixture<W>],
    ideals: &str,
    bounds: &Bounds<W, D>,
) {
    for class in [Class::Generic, Class::Guarded] {
        let cases = of_class(fixtures, class)
            .into_iter()
            .map(Inputs::from)
            .collect::<Vec<_>>();
        let prime =
            SecretInt::from_public(&field_prime::<S, W, D>().expect("set prime")).resize::<D>();
        let session = Session {
            bounds,
            prime,
            class,
        };
        match experiment {
            Experiment::Split(rounds, seed) => {
                split(&session, &cases, rounds.get(), Shuffle(seed.get()))
            }
            Experiment::Matched(repeats) => matched(&session, &cases, repeats.get()),
            Experiment::V2(rounds, seed) => {
                campaign::<S, W, D>(&session, cases, ideals, rounds.get(), seed);
                return;
            }
        }
    }
}
