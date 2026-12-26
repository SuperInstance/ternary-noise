use ternary_noise::*;
use Ternary::{Neg, Pos, Zero};

fn balanced(n: usize) -> Vec<Ternary> {
    [Neg, Zero, Pos].into_iter().cycle().take(n).collect()
}

const TYPES: [NoiseModelType; 4] = [
    NoiseModelType::Gaussian,
    NoiseModelType::Uniform,
    NoiseModelType::Impulse,
    NoiseModelType::Structured,
];

/// Brute force: walk down from 60 dB until the laws first fail.
#[test]
fn breakpoint_is_where_the_laws_first_fail() {
    for t in TYPES {
        for tol in [0.0, 0.05, 0.1, 0.3] {
            let clean = balanced(90);
            let holds = |s| ConservationBreakpoint::check_at_snr(&clean, t, s, tol, 42);
            let mut slow = 60.0;
            while slow > -40.0 && holds(slow - 0.01) {
                slow -= 0.01;
            }
            let got = ConservationBreakpoint::find(&clean, t, tol);
            assert!(
                (got - slow).abs() < 0.2,
                "{t:?} {tol}: find {got}, scan {slow}"
            );
        }
    }
}

#[test]
fn nan_never_passes() {
    let zeros = vec![Zero; 9];
    let clean = balanced(9);
    let g = NoiseModelType::Gaussian;
    assert!(ConservationBreakpoint::find(&clean, g, f64::NAN).is_nan());
    assert!(!ConservationBreakpoint::check_at_snr(
        &zeros,
        g,
        60.0,
        f64::NAN,
        1
    ));
    assert!(!ConservationBreakpoint::check_at_snr(
        &clean,
        g,
        f64::NAN,
        9.0,
        1
    ));
    let r = ConservationBreakpoint::report(&clean, g, f64::NAN, 9.0, 1);
    assert!(!r.sum_conserved && !r.energy_conserved && !r.sign_balance_conserved);
    assert!(NoiseToleranceTest::test(&clean, g, f64::NAN, 1)
        .fitness
        .is_nan());
    assert!(NoiseToleranceTest::find_tolerance(&clean, g, f64::NAN, 1).is_nan());
}

#[test]
fn sweep_does_not_panic_when_the_seed_wraps_to_zero() {
    let r = NoiseToleranceTest::sweep(&balanced(6), NoiseModelType::Uniform, 9.0, 0.0, 2, u64::MAX);
    assert_eq!(r.len(), 3);
}

#[test]
fn zero_correlation_length_terminates() {
    let mut m = NoiseModel::structured(1, 4);
    m.struct_corr_len = 0;
    assert_eq!(m.perturb_slice(&balanced(6), 1.0).len(), 6);
}

#[test]
fn unequal_lengths_give_nan() {
    let (a, b) = ([Pos, Pos], [Pos]);
    assert!(SignalToNoise::noise_power(&a, &b).is_nan());
    assert!(SignalToNoise::measure(&a, &b).is_nan());
    assert!(SignalToNoise::error_rate(&a, &b).is_nan());
    assert!(SignalToNoise::mse(&a, &b).is_nan());
    assert!(SignalToNoise::psnr(&a, &b).is_nan());
}

#[test]
fn odd_inputs_do_not_panic() {
    NoiseModel::uniform(0).noise_sample(1.0);
    assert_eq!(Ternary::from_value(9), Pos);
    assert_eq!(DenoisingStrategy::median_filter(&[Pos], 2), [Pos]);
    assert_eq!(
        DenoisingStrategy::majority_multi_pass(&[Pos, Neg], usize::MAX, usize::MAX).len(),
        2
    );
    let r = NoiseToleranceTest::sweep(&[], NoiseModelType::Uniform, 9.0, 0.0, usize::MAX, 1);
    assert_eq!(r.len(), 100_001);
}

fn all_signals(n: u32) -> impl Iterator<Item = Vec<Ternary>> {
    (0..3usize.pow(n)).map(move |mut c| {
        (0..n)
            .map(|_| {
                let t = [Neg, Zero, Pos][c % 3];
                c /= 3;
                t
            })
            .collect()
    })
}

fn value(t: Ternary) -> i8 {
    match t {
        Neg => -1,
        Zero => 0,
        Pos => 1,
    }
}

/// Ties keep the centre value when it is one of the winners, else 0.
/// An even median window keeps the centre if it lies between the middles.
#[test]
fn filters_match_a_slow_reference_and_have_no_sign_bias() {
    for n in 1..=7 {
        for x in all_signals(n) {
            for w in [1, 3, 5, 9, usize::MAX] {
                let maj = DenoisingStrategy::majority_filter(&x, w);
                let med = DenoisingStrategy::median_filter(&x, w);
                for i in 0..x.len() {
                    let window: Vec<i8> = (0..x.len())
                        .filter(|j| j.abs_diff(i) <= w / 2)
                        .map(|j| value(x[j]))
                        .collect();
                    let count = |v| window.iter().filter(|&&a| a == v).count();
                    let best = [-1, 0, 1].into_iter().map(count).max().unwrap();
                    let winners: Vec<i8> = [-1, 0, 1]
                        .into_iter()
                        .filter(|&v| count(v) == best)
                        .collect();
                    let c = value(x[i]);
                    let want = match winners[..] {
                        [only] => only,
                        _ if winners.contains(&c) => c,
                        _ => 0,
                    };
                    assert_eq!(value(maj[i]), want, "majority {x:?} {w} at {i}");
                    let mut s = window.clone();
                    s.sort();
                    let want = c.clamp(s[(s.len() - 1) / 2], s[s.len() / 2]);
                    assert_eq!(value(med[i]), want, "median {x:?} {w} at {i}");
                }
            }
        }
    }
}
