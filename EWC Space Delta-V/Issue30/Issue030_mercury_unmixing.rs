// Issue030_mercury_unmixing.rs
// Toy five-end-member unmixing for a Mercury-Y-like mixture: how the condition of the
// problem changes when X-ray, visible/near-infrared and mid-infrared data are joined.
// Synthetic spectra and compositions (illustrative values, not laboratory data).
// Build and run:  rustc -O Issue030_mercury_unmixing.rs && ./Issue030_mercury_unmixing
// Standard library only.

const NE: usize = 5;
const NAMES: [&str; NE] = ["plagioclase", "pyroxene", "olivine", "glass", "graphite"];
const TRUTH: [f64; NE] = [0.55, 0.18, 0.12, 0.10, 0.05];
const SIG_VNIR: f64 = 0.010; // reflectance noise (absolute)
const SIG_MIR: f64 = 0.005; // emissivity noise (absolute)
const SIG_RATIO: f64 = 0.05; // relative noise on each element/Si ratio
const SIG_SUM: f64 = 0.010; // weight of the "fractions sum to one" row

struct Rng(u64);
impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
    fn gauss(&mut self) -> f64 {
        let (u1, u2) = (self.uniform().max(1e-12), self.uniform());
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }
}

fn band(x: f64, c: f64, w: f64) -> f64 { (-0.5 * ((x - c) / w).powi(2)).exp() }

// Visible/near-infrared reflectance, 0.40-2.00 micrometre, 41 samples.
fn vnir(j: usize, l: f64) -> f64 {
    let t = l - 0.4;
    match j {
        0 => 0.62 + 0.03 * t - 0.03 * band(l, 1.25, 0.12),
        1 => 0.38 + 0.06 * t - 0.06 * band(l, 0.92, 0.10) - 0.05 * band(l, 1.9, 0.2),
        2 => 0.45 + 0.04 * t - 0.06 * band(l, 1.05, 0.15),
        3 => 0.30 + 0.05 * t - 0.03 * band(l, 1.0, 0.20),
        _ => 0.04 + 0.005 * t, // graphite: dark and featureless
    }
}

// Mid-infrared emissivity, 7-14 micrometre, 36 samples: Christiansen bump plus Reststrahlen dips.
fn mir(j: usize, l: f64) -> f64 {
    match j {
        0 => 0.95 + 0.03 * band(l, 7.9, 0.25) - 0.10 * band(l, 9.1, 0.35) - 0.08 * band(l, 10.0, 0.35) - 0.04 * band(l, 11.3, 0.30),
        1 => 0.95 + 0.03 * band(l, 8.35, 0.25) - 0.12 * band(l, 9.4, 0.30) - 0.10 * band(l, 10.4, 0.30),
        2 => 0.95 + 0.03 * band(l, 8.9, 0.25) - 0.12 * band(l, 10.2, 0.30) - 0.10 * band(l, 11.0, 0.25) - 0.05 * band(l, 11.6, 0.25),
        3 => 0.95 + 0.03 * band(l, 7.7, 0.25) - 0.10 * band(l, 9.6, 0.90),
        _ => 0.97, // graphite: flat
    }
}

// Nominal element mass fractions (Na, Mg, Al, Ca, Fe) and Si for each end-member.
const ELEM: [[f64; NE]; 5] = [
    [3.0, 0.0, 0.0, 2.5, 0.0],   // Na
    [0.0, 24.0, 29.0, 6.0, 0.0], // Mg
    [16.0, 0.5, 0.0, 8.0, 0.0],  // Al
    [9.0, 0.8, 0.1, 5.0, 0.0],   // Ca
    [0.3, 1.0, 1.5, 0.8, 0.0],   // Fe
];
const SI: [f64; NE] = [24.0, 28.0, 19.5, 22.0, 0.0];

type Row = [f64; NE];
fn dot(a: &Row, x: &Row) -> f64 { (0..NE).map(|j| a[j] * x[j]).sum() }

// One configuration = which instrument data are joined.
#[derive(Clone, Copy)]
struct Cfg { name: &'static str, vnir: bool, mir: bool, xrf: bool }

fn build(cfg: Cfg, x: &Row, rng: Option<&mut Rng>) -> (Vec<Row>, Vec<f64>) {
    let mut a: Vec<Row> = Vec::new();
    let mut b: Vec<f64> = Vec::new();
    let mut r = rng;
    let mut g = |s: f64| -> f64 { match r.as_mut() { Some(q) => s * q.gauss(), None => 0.0 } };
    if cfg.vnir {
        for k in 0..41 {
            let l = 0.4 + 0.04 * k as f64;
            let row: Row = std::array::from_fn(|j| vnir(j, l) / SIG_VNIR);
            a.push(row);
            b.push((dot(&std::array::from_fn(|j| vnir(j, l)), x) + g(SIG_VNIR)) / SIG_VNIR);
        }
    }
    if cfg.mir {
        for k in 0..36 {
            let l = 7.0 + 0.2 * k as f64;
            let row: Row = std::array::from_fn(|j| mir(j, l) / SIG_MIR);
            a.push(row);
            b.push((dot(&std::array::from_fn(|j| mir(j, l)), x) + g(SIG_MIR)) / SIG_MIR);
        }
    }
    if cfg.xrf {
        let si = dot(&SI, x);
        for e in 0..5 {
            let ratio = dot(&ELEM[e], x) / si * (1.0 + g(SIG_RATIO));
            let sigma = SIG_RATIO * ratio.max(1e-9) * si; // residual scale of (E - ratio*Si).x
            let row: Row = std::array::from_fn(|j| (ELEM[e][j] - ratio * SI[j]) / sigma);
            a.push(row);
            b.push(0.0);
        }
    }
    a.push([1.0 / SIG_SUM; NE]); // fractions sum to one
    b.push(1.0 / SIG_SUM);
    (a, b)
}

// Solve the normal equations restricted to the passive set (tiny ridge keeps it stable).
fn lsq(a: &[Row], b: &[f64], p: &[bool; NE]) -> Row {
    let idx: Vec<usize> = (0..NE).filter(|&j| p[j]).collect();
    let n = idx.len();
    let mut m = vec![vec![0.0; n + 1]; n];
    for (u, &ju) in idx.iter().enumerate() {
        for (v, &jv) in idx.iter().enumerate() {
            m[u][v] = a.iter().map(|r| r[ju] * r[jv]).sum::<f64>() + if u == v { 1e-9 } else { 0.0 };
        }
        m[u][n] = a.iter().zip(b).map(|(r, y)| r[ju] * y).sum();
    }
    for c in 0..n {
        let piv = (c..n).max_by(|&i, &j| m[i][c].abs().partial_cmp(&m[j][c].abs()).unwrap()).unwrap();
        m.swap(c, piv);
        for r in 0..n {
            if r != c {
                let f = m[r][c] / m[c][c];
                for k in c..=n { m[r][k] -= f * m[c][k]; }
            }
        }
    }
    let mut z = [0.0; NE];
    for (u, &ju) in idx.iter().enumerate() { z[ju] = m[u][n] / m[u][u]; }
    z
}

// Lawson-Hanson non-negative least squares.
fn nnls(a: &[Row], b: &[f64]) -> Row {
    let (mut x, mut p) = ([0.0; NE], [false; NE]);
    for _ in 0..100 {
        let res: Vec<f64> = a.iter().zip(b).map(|(r, y)| y - dot(r, &x)).collect();
        let w: Row = std::array::from_fn(|j| a.iter().zip(&res).map(|(r, e)| r[j] * e).sum());
        let pick = (0..NE).filter(|&j| !p[j]).max_by(|&i, &j| w[i].partial_cmp(&w[j]).unwrap());
        match pick { Some(j) if w[j] > 1e-9 => p[j] = true, _ => break }
        for _ in 0..100 {
            let z = lsq(a, b, &p);
            if (0..NE).all(|j| !p[j] || z[j] > 1e-12) { x = z; break; }
            let alpha = (0..NE).filter(|&j| p[j] && z[j] <= 1e-12)
                .map(|j| x[j] / (x[j] - z[j])).fold(1.0, f64::min);
            for j in 0..NE { x[j] += alpha * (z[j] - x[j]); if p[j] && x[j].abs() < 1e-12 { p[j] = false; x[j] = 0.0; } }
        }
    }
    x
}

// Condition number of the weighted design matrix, from Jacobi eigenvalues of A^T A.
fn condition(a: &[Row]) -> f64 {
    let mut g = [[0.0; NE]; NE];
    for i in 0..NE { for j in 0..NE { g[i][j] = a.iter().map(|r| r[i] * r[j]).sum(); } }
    for _ in 0..60 {
        for p in 0..NE { for q in p + 1..NE {
            if g[p][q].abs() < 1e-300 { continue; }
            let th = 0.5 * (g[q][q] - g[p][p]) / g[p][q];
            let t = th.signum() / (th.abs() + (th * th + 1.0).sqrt());
            let (c, s) = (1.0 / (t * t + 1.0).sqrt(), t / (t * t + 1.0).sqrt());
            for k in 0..NE { let (x, y) = (g[k][p], g[k][q]); g[k][p] = c * x - s * y; g[k][q] = s * x + c * y; }
            for k in 0..NE { let (x, y) = (g[p][k], g[q][k]); g[p][k] = c * x - s * y; g[q][k] = s * x + c * y; }
        } }
    }
    let ev: Vec<f64> = (0..NE).map(|i| g[i][i].max(0.0)).collect();
    let (hi, lo) = (ev.iter().cloned().fold(0.0, f64::max), ev.iter().cloned().fold(f64::MAX, f64::min));
    if lo <= 1e-12 * hi { f64::INFINITY } else { (hi / lo).sqrt() }
}

fn main() {
    let cfgs = [
        Cfg { name: "VNIR only (SIMBIO-SYS-like)", vnir: true, mir: false, xrf: false },
        Cfg { name: "MIR only (MERTIS-like)", vnir: false, mir: true, xrf: false },
        Cfg { name: "XRF ratios only (MIXS-like)", vnir: false, mir: false, xrf: true },
        Cfg { name: "VNIR + MIR", vnir: true, mir: true, xrf: false },
        Cfg { name: "VNIR + MIR + XRF", vnir: true, mir: true, xrf: true },
    ];
    // Self-test: noiseless data must return the true fractions for every full-rank configuration.
    for c in &cfgs[3..] {
        let (a, b) = build(*c, &TRUTH, None);
        let x = nnls(&a, &b);
        let err = (0..NE).map(|j| (x[j] - TRUTH[j]).abs()).fold(0.0, f64::max);
        assert!(err < 1e-5, "self-test failed for {}: {}", c.name, err);
    }
    println!("self-test passed (noiseless recovery < 1e-5)\n");
    let trials = 2000;
    println!("{:<30} {:>12}   RMS error in percentage points: {}", "configuration", "cond(A)", NAMES.join(" / "));
    for c in &cfgs {
        let mut rng = Rng(0x5EED_030);
        let (a0, _) = build(*c, &TRUTH, None);
        let kappa = condition(&a0);
        let mut se = [0.0; NE];
        for _ in 0..trials {
            let (a, b) = build(*c, &TRUTH, Some(&mut rng));
            let x = nnls(&a, &b);
            for j in 0..NE { se[j] += (x[j] - TRUTH[j]).powi(2); }
        }
        let rms: Vec<String> = se.iter().map(|s| format!("{:5.2}", 100.0 * (s / trials as f64).sqrt())).collect();
        let ks = if kappa.is_finite() { format!("{:.3e}", kappa) } else { "rank-deficient".to_string() };
        println!("{:<30} {:>14}   {}", c.name, ks, rms.join(" / "));
    }
}

