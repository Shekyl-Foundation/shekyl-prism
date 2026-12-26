// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! The part 3 tests of `SPEC.md` section G: the verdicts of section F's
//! positive control, re-checked from the committed files without Sage.
//!
//! `../vectors/control.tsv` has one moved signature a line, as the mover
//! (`../sage/control.py`) left it. These tests put each to the library's
//! verifier again: verdict 0 (the judge can say yes), verdict 2
//! (`moved_signature_satisfies_relation`), verdict 3
//! (`moved_signature_refused_by_hash`) and verdict 4
//! (`control_negatives`). They compute the negatives themselves, on this
//! crate's own arithmetic, and compare the refusal names with the
//! mover's.
//!
//! Verdict 1, `one_candidate_per_step`, is the run itself: every step's
//! four candidates were put to the verifier when the signature was
//! moved, and are not kept. The test of that name here checks the
//! committed record of the run, `../vectors/control_steps.tsv`, and says
//! so.

use prism_field::{Field, ParameterSet};
use prism_verify::research::verify_scalar;
use prism_verify::signature::{canonical_sign, AffinePoint, Response};
use prism_verify::{verify, VerifyError};
use rerandomizable_keys_walk::control::{committed, exponent, tweak, Committed};
use rerandomizable_keys_walk::order::{less, two_torsion_roots};
use rerandomizable_keys_walk::vectors::{hex, rows, unhex};
use rerandomizable_keys_walk::xonly::{double_times, Curve, Point, Scale};
use rerandomizable_keys_walk::{at_set, check_public, rerandomize_public};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

const CONTROL_SETS: [&str; 3] = ["p248", "p376", "p500"];

fn vectors(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../vectors")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("cannot read {}", path.display()))
}

/// One line of `control.tsv`.
struct Moved {
    set: String,
    source: Committed,
    kind: String,
    tweak: Vec<u8>,
    d: String,
    derived: Vec<u8>,
    scalar: Vec<u8>,
    moved: Vec<u8>,
    cells: BTreeMap<&'static str, String>,
}

const COLUMNS: [&str; 27] = [
    "set",
    "vector",
    "kind",
    "tweak",
    "d",
    "derived",
    "scalar",
    "message",
    "moved",
    "verify_committed",
    "scalar_committed",
    "end_is_derived",
    "scalar_moved",
    "verify_moved",
    "degree_is_prime",
    "verify_unmoved_derived",
    "scalar_unmoved_derived",
    "flips",
    "order_two_normalized",
    "order_two_as_added",
    "steps",
    "trace_sha256",
    "back_end_is_master",
    "back_signature_is_committed",
    "back_same_as_forward",
    "back_steps",
    "back_trace_sha256",
];

fn moved_signatures() -> Vec<Moved> {
    let sources = committed();
    let text = vectors("control.tsv");
    let lines: Vec<Moved> = rows(&text)
        .iter()
        .map(|cells| {
            assert_eq!(cells.len(), COLUMNS.len(), "the columns of control.tsv");
            let cell: BTreeMap<&'static str, String> = COLUMNS
                .iter()
                .zip(cells)
                .map(|(name, value)| (*name, (*value).to_string()))
                .collect();
            let source = sources
                .iter()
                .find(|vector| vector.name == cell["vector"])
                .expect("the source vector is committed")
                .clone();
            assert_eq!(source.set, cell["set"]);
            assert_eq!(hex(&source.message), cell["message"]);
            assert_eq!(hex(&source.s), cell["scalar"]);
            Moved {
                set: cell["set"].clone(),
                kind: cell["kind"].clone(),
                tweak: unhex(&cell["tweak"]).expect("hex"),
                d: cell["d"].clone(),
                derived: unhex(&cell["derived"]).expect("hex"),
                scalar: source.s.clone(),
                moved: unhex(&cell["moved"]).expect("hex"),
                source,
                cells: cell,
            }
        })
        .collect();
    assert!(!lines.is_empty(), "control.tsv has no line");
    lines
}

fn name(result: Result<(), VerifyError>) -> String {
    match result {
        Ok(()) => "accepted".to_string(),
        Err(error) => format!("{error:?}"),
    }
}

fn scalar_at<L: ParameterSet>(key: &[u8], signature: &[u8], scalar: &[u8]) -> String {
    name(verify_scalar::<L>(
        key,
        signature,
        scalar,
        L::CHALLENGE_BITS,
    ))
}

fn verify_at<L: ParameterSet>(key: &[u8], message: &[u8], signature: &[u8]) -> String {
    name(verify::<L>(key, message, signature))
}

fn derive_at<L: ParameterSet>(key: &[u8], tweak: &[u8]) -> Vec<u8> {
    rerandomize_public::<L>(key, tweak).expect("the walk returns a key")
}

fn is_least<L: ParameterSet>(key: &[u8]) -> bool {
    check_public::<L>(key).is_ok()
}

// --- the inputs ---------------------------------------------------------------

/// The committed signatures under a key in its least model are the
/// sixteen the brief of part 3 lists, and the plan's lines are what this
/// crate computes for them.
#[test]
fn control_inputs() {
    let expected: BTreeSet<&str> = [
        "s5_i_r52",
        "s5_i_r59",
        "s5_i_r60",
        "s5_i_r65",
        "s5_iii_1170",
        "s5_iii_180",
        "s5_iii_p12",
        "s5_iii_p19",
        "s5_v_50",
        "s5_v_p1",
        "s5_v_p11",
        "s5_v_p12",
        "s5_v_p15",
        "s5_v_p16",
        "s5_v_r179",
        "s5_v_r70",
    ]
    .into_iter()
    .collect();
    let sources = committed();
    assert_eq!(sources.len(), 107, "the committed accepted signatures");
    let found: BTreeSet<&str> = sources
        .iter()
        .filter(|vector| at_set!(vector.set, is_least(&vector.key)))
        .map(|vector| vector.name.as_str())
        .collect();
    assert_eq!(found, expected);

    let plan = vectors("control_plan.tsv");
    let lines = rows(&plan);
    assert_eq!(lines.len(), 24, "two keys, four tweaks, three sets");
    for cells in &lines {
        let source = sources
            .iter()
            .find(|vector| vector.name == cells[1])
            .expect("a committed vector");
        let tweak_bytes = unhex(cells[3]).expect("hex");
        let index: u64 = cells[6].parse::<u64>().expect("tried") - 1;
        assert_eq!(tweak_bytes, tweak(index), "tweak number {index}");
        let derived = at_set!(cells[0], derive_at(&source.key, &tweak_bytes));
        assert_eq!(hex(&derived), cells[5], "{} derived", cells[1]);
        let unmoved = at_set!(
            cells[0],
            verify_at(&derived, &source.message, &source.signature)
        );
        assert_eq!(unmoved, cells[7]);
        assert_eq!(cells[2] == "ordinary", unmoved == "Composite");
    }
}

/// Section G's coverage: the three sets, at least two keys and two
/// tweaks a set, all three values of `d`, and both kinds of degree.
#[test]
fn control_covers_section_g() {
    let lines = moved_signatures();
    for set in CONTROL_SETS {
        let here: Vec<&Moved> = lines.iter().filter(|line| line.set == set).collect();
        let keys: BTreeSet<&Vec<u8>> = here.iter().map(|line| &line.source.key).collect();
        let tweaks: BTreeSet<&Vec<u8>> = here.iter().map(|line| &line.tweak).collect();
        let ds: BTreeSet<&str> = here.iter().map(|line| line.d.as_str()).collect();
        let kinds: BTreeSet<&str> = here.iter().map(|line| line.kind.as_str()).collect();
        assert!(keys.len() >= 2, "{set}: two keys");
        assert!(tweaks.len() >= 2, "{set}: two tweaks");
        assert_eq!(ds, ["0", "1", "2"].into_iter().collect(), "{set}: every d");
        assert_eq!(
            kinds,
            ["ordinary", "prime"].into_iter().collect(),
            "{set}: a composite degree and a prime one"
        );
        for key in keys {
            let on_key = here.iter().filter(|line| &line.source.key == key);
            let tweaks: BTreeSet<&Vec<u8>> = on_key.map(|line| &line.tweak).collect();
            assert!(tweaks.len() >= 2, "{set}: two tweaks on each key");
        }
    }
}

// --- verdict 0 ------------------------------------------------------------------

/// The judge can say yes: each committed signature passes `verify` on
/// its message and `verify_scalar` on its `s`.
#[test]
fn the_judge_can_say_yes() {
    for line in moved_signatures() {
        let source = &line.source;
        let by_hash = at_set!(
            line.set.as_str(),
            verify_at(&source.key, &source.message, &source.signature)
        );
        let by_scalar = at_set!(
            line.set.as_str(),
            scalar_at(&source.key, &source.signature, &source.s)
        );
        assert_eq!(by_hash, "accepted", "{}", source.name);
        assert_eq!(by_scalar, "accepted", "{}", source.name);
        assert_eq!(line.cells["verify_committed"], "accepted");
        assert_eq!(line.cells["scalar_committed"], "accepted");
    }
}

// --- verdict 1, as recorded -------------------------------------------------------

/// The committed record of the runs: at every one of the `2e` steps of
/// every run, forward and then backward along the dual walk, four
/// candidates were put to `verify_scalar` and exactly one passed. This
/// reads the record; the verifications themselves are the run
/// (`../REPORT.md`).
#[test]
fn one_candidate_per_step() {
    let text = vectors("control_steps.tsv");
    let mut steps: BTreeMap<(String, String, String), u32> = BTreeMap::new();
    let mut names: BTreeMap<(String, String), u32> = BTreeMap::new();
    for cells in rows(&text) {
        assert_eq!(cells.len(), 10, "the columns of control_steps.tsv");
        let way = cells[3];
        assert!(way == "forward" || way == "backward");
        let count = steps
            .entry((cells[1].to_string(), cells[2].to_string(), way.to_string()))
            .or_default();
        *count += 1;
        assert_eq!(cells[4], count.to_string(), "the steps are in order");
        assert_eq!(
            (cells[5], cells[6]),
            ("4", "1"),
            "{} {way} step {}",
            cells[1],
            cells[4]
        );
        for wrong in &cells[7..] {
            assert!(*wrong != "accepted" && *wrong != "-");
            *names
                .entry((way.to_string(), (*wrong).to_string()))
                .or_default() += 1;
        }
    }
    let lines = moved_signatures();
    assert_eq!(
        steps.len(),
        2 * lines.len(),
        "a record each way for every moved signature"
    );
    for line in &lines {
        let expected = 2 * exponent(&line.set).expect("a set");
        for way in ["forward", "backward"] {
            let run = (
                line.source.name.clone(),
                hex(&line.tweak[..4]),
                way.to_string(),
            );
            assert_eq!(steps.get(&run), Some(&expected), "{run:?}: 2e steps");
        }
        assert_eq!(line.cells["steps"], expected.to_string());
        assert_eq!(line.cells["back_steps"], expected.to_string());
    }
    println!("the wrong candidates' refusals, over every step: {names:?}");
}

// --- verdict 5, as recorded --------------------------------------------------------

/// The round trip, as the mover recorded it: carried back along the
/// dual walk, every moved signature ends on the master key and on the
/// committed signature's bytes, and at every backward step the curve
/// and the accepted signature are the forward walk's at that curve.
/// The bytes compared were the mover's; this reads its record.
#[test]
fn round_trip_returns_the_committed_signature() {
    for line in moved_signatures() {
        let label = &line.source.name;
        let steps = (2 * exponent(&line.set).expect("a set")).to_string();
        assert_eq!(line.cells["back_end_is_master"], "True", "{label}");
        assert_eq!(line.cells["back_signature_is_committed"], "True", "{label}");
        assert_eq!(line.cells["back_same_as_forward"], steps, "{label}");
        assert_ne!(
            line.cells["back_trace_sha256"], line.cells["trace_sha256"],
            "{label}"
        );
    }
}

// --- verdict 2 ------------------------------------------------------------------

/// The end curve is the derived key of section B, and the moved
/// signature passes `verify_scalar` under it with the old `s`.
#[test]
fn moved_signature_satisfies_relation() {
    for line in moved_signatures() {
        let set = line.set.as_str();
        let derived = at_set!(set, derive_at(&line.source.key, &line.tweak));
        assert_eq!(derived, line.derived, "{}: the end bytes", line.source.name);
        assert_ne!(line.derived, line.source.key);
        assert_ne!(line.moved, line.source.signature);
        let verdict = at_set!(set, scalar_at(&line.derived, &line.moved, &line.scalar));
        assert_eq!(verdict, "accepted", "{}", line.source.name);
        assert_eq!(line.cells["end_is_derived"], "True");
        assert_eq!(line.cells["scalar_moved"], "accepted");
    }
}

// --- verdict 3 ------------------------------------------------------------------

/// `verify` on the derived key, the original message and the moved
/// signature refuses: `Composite` when the degree under the derived key
/// is composite, and a refusal of the relation when it is prime.
#[test]
fn moved_signature_refused_by_hash() {
    let mut names: BTreeMap<(String, String), u32> = BTreeMap::new();
    for line in moved_signatures() {
        let set = line.set.as_str();
        let verdict = at_set!(
            set,
            verify_at(&line.derived, &line.source.message, &line.moved)
        );
        assert_ne!(verdict, "accepted", "{}", line.source.name);
        assert_eq!(verdict, line.cells["verify_moved"]);
        match line.kind.as_str() {
            "ordinary" => {
                assert_eq!(verdict, "Composite");
                assert_eq!(line.cells["degree_is_prime"], "False");
            }
            "prime" => {
                assert_ne!(verdict, "Composite");
                assert_eq!(line.cells["degree_is_prime"], "True");
            }
            other => panic!("unknown kind {other}"),
        }
        *names.entry((line.kind.clone(), verdict)).or_default() += 1;
    }
    println!("verify on the moved signature: {names:?}");
}

// --- verdict 4 ------------------------------------------------------------------

/// `signature` with bit 0 of byte 0 of field element `element` changed.
fn flip<L: ParameterSet>(signature: &[u8], element: usize) -> Vec<u8> {
    let mut changed = signature.to_vec();
    changed[element * L::FP2_LEN] ^= 1;
    changed
}

/// `point + (root, 0)` on `y² = x(x − α)(x − 1/α)`, for `root` one of
/// the three roots and `others` the other two.
fn add_order_two<F: Field>(point: (F, F), root: F, others: [F; 2]) -> (F, F) {
    let (x, y) = point;
    let product = root.sub(others[0]).mul(root.sub(others[1]));
    let inverse = x.sub(root).inv().expect("the point has not order 2");
    (
        root.add(product.mul(inverse)),
        y.mul(product).mul(inverse.square()).negate(),
    )
}

/// The committed signature with points of order 2 added to its two
/// points: the fifteen pairs in the order of `control.tsv`. Index 0 adds
/// nothing, 1 is `(0,0)`, 2 and 3 the other two by the fp2 order.
fn order_two_signatures<L: ParameterSet>(signature: &[u8], normalize: bool) -> Vec<Vec<u8>> {
    let response = Response::<L>::decode(signature).expect("a committed signature");
    let [first, second] = two_torsion_roots(response.curve).expect("rational points of order 2");
    let (low, high) = if less::<L>(second, first) {
        (second, first)
    } else {
        (first, second)
    };
    let zero = L::Ext::zero();
    let roots = [
        (zero, [low, high]),
        (low, [zero, high]),
        (high, [zero, low]),
    ];
    let shifted = |point: AffinePoint<L>, index: usize| {
        if index == 0 {
            return point;
        }
        let (root, others) = roots[index - 1];
        let (x, y) = add_order_two((point.x, point.y), root, others);
        AffinePoint { x, y }
    };
    let mut signatures = Vec::new();
    for index_p in 0..4 {
        for index_q in 0..4 {
            if (index_p, index_q) == (0, 0) {
                continue;
            }
            let (mut p, mut q) = (shifted(response.p, index_p), shifted(response.q, index_q));
            if normalize && !canonical_sign::<L>(p.y) {
                p.y = p.y.negate();
                q.y = q.y.negate();
            }
            signatures.push(Response { p, q, ..response }.encode());
        }
    }
    signatures
}

fn negatives_at<L: ParameterSet>(line: &Moved, names: &mut BTreeMap<String, u32>) {
    let source = &line.source;
    let label = &source.name;
    // One bit of a moved point changed fails `verify_scalar`.
    let flips: Vec<String> = (1..=4)
        .map(|element| {
            scalar_at::<L>(
                &line.derived,
                &flip::<L>(&line.moved, element),
                &line.scalar,
            )
        })
        .collect();
    assert!(flips.iter().all(|verdict| verdict != "accepted"), "{label}");
    assert_eq!(flips.join(" "), line.cells["flips"], "{label}: flips");
    // The unmoved signature fails `verify_scalar` under the derived key.
    let unmoved = scalar_at::<L>(&line.derived, &source.signature, &line.scalar);
    assert_ne!(unmoved, "accepted", "{label}");
    assert_eq!(unmoved, line.cells["scalar_unmoved_derived"], "{label}");
    // The unmoved signature with points of order 2 added, under the
    // master key and the original message: all fifteen are refused.
    for (normalize, column) in [
        (true, "order_two_normalized"),
        (false, "order_two_as_added"),
    ] {
        let verdicts: Vec<String> = order_two_signatures::<L>(&source.signature, normalize)
            .iter()
            .map(|signature| verify_at::<L>(&source.key, &source.message, signature))
            .collect();
        assert_eq!(verdicts.len(), 15);
        assert!(
            verdicts.iter().all(|verdict| verdict != "accepted"),
            "{label}"
        );
        assert_eq!(verdicts.join(" "), line.cells[column], "{label}: {column}");
        if normalize {
            // The one `Image` is the pair (top of P_sig, top of Q_sig).
            let (top_p, top_q) = own_tops::<L>(&source.signature);
            let own = (top_p * 4 + top_q) - 1;
            for (index, verdict) in verdicts.iter().enumerate() {
                assert_eq!(verdict == "Image", index == own, "{label}: pair {index}");
            }
            for verdict in verdicts {
                *names.entry(verdict).or_default() += 1;
            }
        }
    }
    // The same fifteen on the moved signature, under the derived key at
    // the old scalar: the entry the moved signature passes, so each of
    // these reaches the relation. None is accepted; 8, 6 and 1; the
    // `Image` is at the moved signature's own tops.
    let verdicts: Vec<String> = order_two_signatures::<L>(&line.moved, true)
        .iter()
        .map(|signature| scalar_at::<L>(&line.derived, signature, &line.scalar))
        .collect();
    let (top_p, top_q) = own_tops::<L>(&line.moved);
    let own = (top_p * 4 + top_q) - 1;
    for (index, verdict) in verdicts.iter().enumerate() {
        assert_ne!(verdict, "accepted", "{label}: moved, pair {index}");
        assert_eq!(
            verdict == "Image",
            index == own,
            "{label}: moved, pair {index}"
        );
    }
    let count = |name: &str| verdicts.iter().filter(|verdict| *verdict == name).count();
    assert_eq!(
        (count("Pairing"), count("Codomain"), count("Image")),
        (8, 6, 1),
        "{label}: moved"
    );
    // The unmoved signature under the derived key, by `verify`.
    let by_hash = verify_at::<L>(&line.derived, &source.message, &source.signature);
    assert_eq!(by_hash, line.cells["verify_unmoved_derived"], "{label}");
    assert_eq!(by_hash == "Composite", line.kind == "ordinary", "{label}");
}

/// Which point of order 2 is the top of each of the signature's two
/// points: 1 for `(0,0)`, 2 and 3 for the other two by the fp2 order,
/// the indices of [`order_two_signatures`].
fn own_tops<L: ParameterSet>(signature: &[u8]) -> (usize, usize) {
    let response = Response::<L>::decode(signature).expect("a committed signature");
    let [first, second] = two_torsion_roots(response.curve).expect("rational points of order 2");
    let (low, high) = if less::<L>(second, first) {
        (second, first)
    } else {
        (first, second)
    };
    let curve = Curve::from_coefficient(response.curve);
    let top = |x: L::Ext| {
        let abscissa = double_times(curve, Point::affine(x), L::E - 1, &mut Scale::none())
            .x_affine()
            .expect("a point of order 2^e has a finite top");
        [L::Ext::zero(), low, high]
            .iter()
            .position(|root| root.sub(abscissa).is_zero())
            .expect("the top is a point of order 2")
            + 1
    };
    (top(response.p.x), top(response.q.x))
}

/// The control's own controls, recomputed here and compared with the
/// mover's names.
#[test]
fn control_negatives() {
    let mut names: BTreeMap<String, u32> = BTreeMap::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for line in moved_signatures() {
        // The fifteen pairs depend on the source alone; count each once.
        let mut scratch = BTreeMap::new();
        let counted = if seen.insert(line.source.name.clone()) {
            &mut names
        } else {
            &mut scratch
        };
        at_set!(line.set.as_str(), negatives_at(&line, counted));
    }
    println!("points of order 2 added, sign rule applied, a source once: {names:?}");
}
