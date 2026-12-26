use std::hint::black_box;
use std::time::Instant;

use palette::color_difference::Ciede2000;
use palette::convert::FromColorUnclamped;
use palette::{Lab, Lch};

extern "C" {
    fn palette_rattle_hypot_base(
        a_ptr: *const f64,
        a_len: usize,
        b_ptr: *const f64,
        b_len: usize,
        out_ptr: *mut f64,
        out_len: usize,
    );
    fn palette_rattle_hypot_opt(
        a_ptr: *const f64,
        a_len: usize,
        b_ptr: *const f64,
        b_len: usize,
        out_ptr: *mut f64,
        out_len: usize,
    );
    fn palette_rattle_exp_base(
        inp_ptr: *const f64,
        inp_len: usize,
        out_ptr: *mut f64,
        out_len: usize,
    );
    fn palette_rattle_exp_opt(
        inp_ptr: *const f64,
        inp_len: usize,
        out_ptr: *mut f64,
        out_len: usize,
    );
    fn palette_rattle_delta_theta_base(
        h_ptr: *const f64,
        h_len: usize,
        out_ptr: *mut f64,
        out_len: usize,
    );
    fn palette_rattle_delta_theta_opt(
        h_ptr: *const f64,
        h_len: usize,
        tmp_ptr: *mut f64,
        tmp_len: usize,
        out_ptr: *mut f64,
        out_len: usize,
    );
}

fn ulp_diff(a: f64, b: f64) -> u64 {
    if a.is_nan() && b.is_nan() {
        return 0;
    }
    if a == b {
        return 0;
    }
    if a.is_nan() || b.is_nan() || a.is_sign_negative() != b.is_sign_negative() {
        return u64::MAX;
    }
    a.to_bits().abs_diff(b.to_bits())
}

fn assert_exact_slice(name: &str, got: &[f64], want: &[f64]) {
    assert_eq!(got.len(), want.len());
    for (i, (&g, &w)) in got.iter().zip(want.iter()).enumerate() {
        if w.is_nan() {
            assert!(g.is_nan(), "{name}[{i}]: expected NaN, got {g}");
        } else {
            assert_eq!(
                g.to_bits(),
                w.to_bits(),
                "{name}[{i}]: bit mismatch got={g} ({:#018x}) want={w} ({:#018x})",
                g.to_bits(),
                w.to_bits()
            );
        }
    }
}

fn build_test_dataset() -> (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>) {
    let mut a = vec![
        0.0,
        -0.0,
        2.6772,
        3.1571,
        -1.3802,
        -34.0099,
        47.8580,
        1e200,
        1e-200,
        3.0,
        5.0,
        8.0,
        0.0,
        -2.49,
        25.0,
        -44.1164,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        1e-320,
        f64::MAX * 0.5,
    ];
    let mut b = vec![
        0.0,
        -0.0,
        -79.7751,
        -77.2803,
        -84.2814,
        36.2677,
        18.3852,
        1e200,
        1e-200,
        4.0,
        12.0,
        15.0,
        -82.7485,
        0.001,
        -18.0,
        3.7933,
        1.0,
        f64::NAN,
        2.0,
        1e-320,
        f64::MAX * 0.5,
    ];
    let mut exp_in = vec![
        0.0,
        -0.0,
        -1.0,
        -10.0,
        -121.0,
        -700.0,
        -745.0,
        -746.0,
        -800.0,
        1.0,
        10.0,
        700.0,
        709.782712893384,
        800.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        -0.0001,
        -0.5,
        -2.5,
        -25.0,
    ];
    let mut h_in = vec![
        0.0,
        30.0,
        90.0,
        180.0,
        250.0,
        260.0,
        274.999,
        275.0,
        275.001,
        290.0,
        300.0,
        330.0,
        359.5,
        360.0,
        10.0,
        120.0,
        200.0,
        1000.0,
        f64::NAN,
        f64::INFINITY,
        -45.0,
    ];

    // Deterministic synthetic Lab/hue sweep to fill 4096 lanes
    let mut s: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut next_u64 = || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        s
    };
    while a.len() < 4096 {
        let u1 = (next_u64() as f64) / (u64::MAX as f64);
        let u2 = (next_u64() as f64) / (u64::MAX as f64);
        let av = (u1 - 0.5) * 256.0;
        let bv = (u2 - 0.5) * 256.0;
        let hv = u1 * 360.0;
        let dt_arg = -(((hv - 275.0) * 0.04) * ((hv - 275.0) * 0.04));
        a.push(av);
        b.push(bv);
        exp_in.push(dt_arg);
        h_in.push(hv);
    }
    (a, b, exp_in, h_in)
}

fn run_parity() {
    let (a, b, exp_in, h_in) = build_test_dataset();
    let n = a.len();

    for &len in &[0usize, 1, 3, 4, 7, 8, 15, 16, 17, 21, 31, 32, 33, n] {
        let mut hb = vec![0.0; len];
        let mut ho = vec![0.0; len];
        let mut eb = vec![0.0; len];
        let mut eo = vec![0.0; len];
        let mut db = vec![0.0; len];
        let mut tmp = vec![0.0; len];
        let mut dopt = vec![0.0; len];

        unsafe {
            palette_rattle_hypot_base(a.as_ptr(), len, b.as_ptr(), len, hb.as_mut_ptr(), len);
            palette_rattle_hypot_opt(a.as_ptr(), len, b.as_ptr(), len, ho.as_mut_ptr(), len);
            palette_rattle_exp_base(exp_in.as_ptr(), len, eb.as_mut_ptr(), len);
            palette_rattle_exp_opt(exp_in.as_ptr(), len, eo.as_mut_ptr(), len);
            palette_rattle_delta_theta_base(h_in.as_ptr(), len, db.as_mut_ptr(), len);
            palette_rattle_delta_theta_opt(
                h_in.as_ptr(),
                len,
                tmp.as_mut_ptr(),
                len,
                dopt.as_mut_ptr(),
                len,
            );
        }

        assert_exact_slice("hypot base vs opt", &ho, &hb);
        assert_exact_slice("exp base vs opt", &eo, &eb);
        assert_exact_slice("delta_theta base vs opt", &dopt, &db);
    }

    // Accuracy vs Rust std f64::hypot / f64::exp on all 4096 entries
    let mut ho = vec![0.0; n];
    let mut eo = vec![0.0; n];
    let mut tmp = vec![0.0; n];
    let mut dopt = vec![0.0; n];
    unsafe {
        palette_rattle_hypot_opt(a.as_ptr(), n, b.as_ptr(), n, ho.as_mut_ptr(), n);
        palette_rattle_exp_opt(exp_in.as_ptr(), n, eo.as_mut_ptr(), n);
        palette_rattle_delta_theta_opt(
            h_in.as_ptr(),
            n,
            tmp.as_mut_ptr(),
            n,
            dopt.as_mut_ptr(),
            n,
        );
    }

    let mut max_hypot_ulp = 0u64;
    let mut max_exp_ulp = 0u64;
    let mut max_dt_abs = 0.0f64;
    for i in 0..n {
        let ref_h = a[i].hypot(b[i]);
        let uh = ulp_diff(ho[i], ref_h);
        if uh > max_hypot_ulp {
            max_hypot_ulp = uh;
        }
        let ref_e = exp_in[i].exp();
        let ue = ulp_diff(eo[i], ref_e);
        if ue > max_exp_ulp {
            max_exp_ulp = ue;
        }
        let ref_dt = 30.0 * (-(((h_in[i] - 275.0) / 25.0).powi(2))).exp();
        if ref_dt.is_finite() && dopt[i].is_finite() {
            max_dt_abs = max_dt_abs.max((dopt[i] - ref_dt).abs());
        }
    }

    assert!(max_hypot_ulp <= 2, "hypot max ULP {max_hypot_ulp} > 2");
    assert!(max_exp_ulp <= 1, "exp max ULP {max_exp_ulp} > 1");
    assert!(max_dt_abs < 1e-13, "delta_theta max abs err {max_dt_abs}");

    println!("PARITY PASS:");
    println!("  hypot_base == hypot_opt: 0 ULP across all 14 lengths (up to {n})");
    println!("  exp_base == exp_opt: 0 ULP across all 14 lengths (up to {n})");
    println!("  delta_theta_base == delta_theta_opt: 0 ULP across all 14 lengths (up to {n})");
    println!("  max ULP vs std::f64::hypot = {max_hypot_ulp}");
    println!("  max ULP vs std::f64::exp = {max_exp_ulp}");
    println!("  max abs err delta_theta vs std = {max_dt_abs:.3e}");
}

fn median_ns(rounds: usize, mut f: impl FnMut()) -> f64 {
    for _ in 0..5 {
        f();
    }
    let mut samples = Vec::with_capacity(rounds);
    for _ in 0..rounds {
        let t0 = Instant::now();
        f();
        samples.push(t0.elapsed().as_nanos() as f64);
    }
    samples.sort_by(|x, y| x.total_cmp(y));
    samples[samples.len() / 2]
}

fn run_bench() {
    let rounds = 30usize;
    let n = 4096usize;
    let mut a = Vec::with_capacity(n);
    let mut b = Vec::with_capacity(n);
    let mut exp_in = Vec::with_capacity(n);
    let mut h_in = Vec::with_capacity(n);

    let mut s: u64 = 0x1234_5678_9abc_def0;
    let mut next_f = || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s as f64) / (u64::MAX as f64)
    };
    for _ in 0..n {
        a.push((next_f() - 0.5) * 200.0);
        b.push((next_f() - 0.5) * 200.0);
        let h = next_f() * 360.0;
        h_in.push(h);
        let u = (h - 275.0) * 0.04;
        exp_in.push(-(u * u));
    }

    let mut out = vec![0.0f64; n];
    let mut tmp = vec![0.0f64; n];
    let iters = 200usize;

    let hypot_std = median_ns(rounds, || {
        for _ in 0..iters {
            for i in 0..n {
                out[i] = black_box(a[i]).hypot(black_box(b[i]));
            }
            black_box(&mut out);
        }
    }) / (iters as f64 * n as f64);

    let hypot_base = median_ns(rounds, || {
        for _ in 0..iters {
            unsafe {
                palette_rattle_hypot_base(a.as_ptr(), n, b.as_ptr(), n, out.as_mut_ptr(), n);
            }
            black_box(&mut out);
        }
    }) / (iters as f64 * n as f64);

    let hypot_opt = median_ns(rounds, || {
        for _ in 0..iters {
            unsafe {
                palette_rattle_hypot_opt(a.as_ptr(), n, b.as_ptr(), n, out.as_mut_ptr(), n);
            }
            black_box(&mut out);
        }
    }) / (iters as f64 * n as f64);

    let exp_std = median_ns(rounds, || {
        for _ in 0..iters {
            for i in 0..n {
                out[i] = black_box(exp_in[i]).exp();
            }
            black_box(&mut out);
        }
    }) / (iters as f64 * n as f64);

    let exp_base = median_ns(rounds, || {
        for _ in 0..iters {
            unsafe {
                palette_rattle_exp_base(exp_in.as_ptr(), n, out.as_mut_ptr(), n);
            }
            black_box(&mut out);
        }
    }) / (iters as f64 * n as f64);

    let exp_opt = median_ns(rounds, || {
        for _ in 0..iters {
            unsafe {
                palette_rattle_exp_opt(exp_in.as_ptr(), n, out.as_mut_ptr(), n);
            }
            black_box(&mut out);
        }
    }) / (iters as f64 * n as f64);

    let dt_std = median_ns(rounds, || {
        for _ in 0..iters {
            for i in 0..n {
                let h = black_box(h_in[i]);
                let u = (h - 275.0) / 25.0;
                out[i] = 30.0 * (-(u * u)).exp();
            }
            black_box(&mut out);
        }
    }) / (iters as f64 * n as f64);

    let dt_base = median_ns(rounds, || {
        for _ in 0..iters {
            unsafe {
                palette_rattle_delta_theta_base(h_in.as_ptr(), n, out.as_mut_ptr(), n);
            }
            black_box(&mut out);
        }
    }) / (iters as f64 * n as f64);

    let dt_opt = median_ns(rounds, || {
        for _ in 0..iters {
            unsafe {
                palette_rattle_delta_theta_opt(
                    h_in.as_ptr(),
                    n,
                    tmp.as_mut_ptr(),
                    n,
                    out.as_mut_ptr(),
                    n,
                );
            }
            black_box(&mut out);
        }
    }) / (iters as f64 * n as f64);

    // Full palette CIEDE2000 pair benchmark (256x256 = 65536 pairs, matching cie.rs shape)
    let m = 256usize;
    let labs_f64: Vec<Lab<palette::white_point::D65, f64>> = (0..m)
        .map(|i| Lab::new((i as f64) * 0.39, a[i], b[i]))
        .collect();
    let labs_f32: Vec<Lab<palette::white_point::D65, f32>> = labs_f64
        .iter()
        .map(|c| Lab::new(c.l as f32, c.a as f32, c.b as f32))
        .collect();
    let lchs_f64: Vec<Lch<palette::white_point::D65, f64>> = labs_f64
        .iter()
        .map(|&c| Lch::from_color_unclamped(c))
        .collect();
    let lchs_f32: Vec<Lch<palette::white_point::D65, f32>> = labs_f32
        .iter()
        .map(|&c| Lch::from_color_unclamped(c))
        .collect();

    let pairs = (m * m) as f64;
    let lab_f64_ns = median_ns(rounds, || {
        let mut acc = 0.0f64;
        for &lhs in &labs_f64 {
            for &rhs in labs_f64.iter().rev() {
                acc += black_box(lhs).difference(black_box(rhs));
            }
        }
        black_box(acc);
    }) / pairs;

    let lab_f32_ns = median_ns(rounds, || {
        let mut acc = 0.0f32;
        for &lhs in &labs_f32 {
            for &rhs in labs_f32.iter().rev() {
                acc += black_box(lhs).difference(black_box(rhs));
            }
        }
        black_box(acc);
    }) / pairs;

    let lch_f64_ns = median_ns(rounds, || {
        let mut acc = 0.0f64;
        for &lhs in &lchs_f64 {
            for &rhs in lchs_f64.iter().rev() {
                acc += black_box(lhs).difference(black_box(rhs));
            }
        }
        black_box(acc);
    }) / pairs;

    let lch_f32_ns = median_ns(rounds, || {
        let mut acc = 0.0f32;
        for &lhs in &lchs_f32 {
            for &rhs in lchs_f32.iter().rev() {
                acc += black_box(lhs).difference(black_box(rhs));
            }
        }
        black_box(acc);
    }) / pairs;

    println!("SUB-KERNEL BENCHMARK (ns/elem, N={n}, median of {rounds} rounds):");
    println!(
        "  hypot_f64:       std={hypot_std:.2} ns | rattle-base={hypot_base:.2} ns ({:.2}x) | rattle-opt={hypot_opt:.2} ns ({:.2}x)",
        hypot_std / hypot_base,
        hypot_std / hypot_opt
    );
    println!(
        "  exp_f64:         std={exp_std:.2} ns | rattle-base={exp_base:.2} ns ({:.2}x) | rattle-opt={exp_opt:.2} ns ({:.2}x)",
        exp_std / exp_base,
        exp_std / exp_opt
    );
    println!(
        "  delta_theta_f64: std={dt_std:.2} ns | rattle-base={dt_base:.2} ns ({:.2}x) | rattle-opt={dt_opt:.2} ns ({:.2}x)",
        dt_std / dt_base,
        dt_std / dt_opt
    );
    println!("FULL PALETTE CIEDE2000 (ns/pair, {m}x{m} pairs, median of {rounds} rounds):");
    println!("  Lab<f64>::difference: {lab_f64_ns:.2} ns/pair");
    println!("  Lab<f32>::difference: {lab_f32_ns:.2} ns/pair");
    println!("  Lch<f64>::difference: {lch_f64_ns:.2} ns/pair");
    println!("  Lch<f32>::difference: {lch_f32_ns:.2} ns/pair");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--bench") {
        run_bench();
    } else if args.iter().any(|a| a == "--parity") {
        run_parity();
    } else {
        run_parity();
        run_bench();
    }
}
