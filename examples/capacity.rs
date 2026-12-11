// Finite-channel Blahut–Arimoto, in bits per channel use.
#[derive(Debug)]
struct Estimate {
    lower: f64,
    upper: f64,
    prior: Vec<f64>,
    iterations: usize,
}

fn capacity(rows: &[&[f64]], tolerance: f64, cap: usize) -> Result<Estimate, &'static str> {
    if !tolerance.is_finite() || tolerance <= 0.0 || cap == 0 {
        return Err("positive finite tolerance and iteration cap required");
    }
    let m = rows.first().map_or(0, |r| r.len());
    if m == 0 || rows.iter().any(|r| r.len() != m) {
        return Err("a nonempty rectangular transition matrix is required");
    }
    let mut channel = Vec::new();
    for row in rows {
        let z: f64 = row.iter().sum();
        if row.iter().any(|&w| !w.is_finite() || w < 0.0) || (z - 1.0).abs() > 1e-12 {
            return Err("each row must be a probability mass function");
        }
        channel.push(row.iter().map(|w| w / z).collect::<Vec<_>>());
    }
    let n = rows.len();
    let mut p = vec![1.0 / n as f64; n];
    for i in 1..=cap {
        let q: Vec<f64> = (0..m)
            .map(|j| p.iter().zip(&channel).map(|(px, row)| px * row[j]).sum())
            .collect();
        let d: Vec<f64> = channel.iter().map(|row| {
            row.iter().zip(&q).filter(|&(&w, _)| w > 0.0)
                .map(|(w, qy)| w * (w.log2() - qy.log2())).sum()
        }).collect();
        let lower = p.iter().zip(&d).map(|(px, di)| px * di).sum::<f64>().max(0.0);
        let upper = d.iter().copied().fold(lower, f64::max);
        if upper - lower <= tolerance || i == cap {
            return Ok(Estimate {lower, upper, prior: p, iterations: i});
        }
        let log_weights: Vec<_> = p.iter().zip(&d).map(|(px, di)| px.log2() + di).collect();
        let top = log_weights.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let weights: Vec<_> = log_weights.iter().map(|v| (v - top).max(-1000.0).exp2()).collect();
        let z: f64 = weights.iter().sum();
        p = weights.iter().map(|w| w / z).collect();
    }
    unreachable!("positive iteration cap checked")
}

fn main() {
    let a = capacity(&[&[1.0, 0.0], &[0.25, 0.75]], 1e-9, 100_000).unwrap();
    debug_assert!(a.iterations <= 100_000);
    println!("capacity={:.6} bits/use P(X=1)={:.6}", a.lower, a.prior[1]);
    println!("gap<1e-8: {}", a.upper - a.lower < 1e-8);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(p: f64) -> f64 {
        [p, 1.0-p].into_iter().filter(|&x| x > 0.0).map(|x| -x*x.log2()).sum()
    }

    fn contains(e: &Estimate, true_value: f64) {
        assert!(e.lower - 1e-12 <= true_value && true_value <= e.upper + 1e-12, "{e:?}");
        assert!(e.upper - e.lower <= 1.001e-9, "{e:?}");
    }

    #[test]
    fn known_symmetric_erasure_and_zero_capacity() {
        for i in 0..=20 {
            let p = i as f64 / 20.0;
            contains(&capacity(&[&[1.0-p,p],&[p,1.0-p]], 1e-9, 100_000).unwrap(), 1.0-h(p));
            contains(&capacity(&[&[1.0-p,0.0,p],&[0.0,1.0-p,p]], 1e-9, 100_000).unwrap(), 1.0-p);
        }
        contains(&capacity(&[&[0.25,0.75,0.0],&[0.25,0.75,0.0]], 1e-9, 100_000).unwrap(), 0.0);
    }

    #[test]
    fn asymmetric_binary_entropy_oracle() {
        for i in 0..=5 {
            for j in 0..=5 {
                let a = i as f64/5.0;
                let b = j as f64/5.0;
                let exact = if i == j {0.0} else {
                    let q = 1.0/(1.0 + ((h(b)-h(a))/(b-a)).exp2());
                    let p = (q-a)/(b-a);
                    assert!((0.0..=1.0).contains(&p));
                    h(q)-(1.0-p)*h(a)-p*h(b)
                };
                contains(&capacity(&[&[1.0-a,a],&[1.0-b,b]],1e-9,100_000).unwrap(),exact);
            }
        }
    }

    #[test]
    fn reports_nonconvergence_and_bad_inputs() {
        let e = capacity(&[&[1.0,0.0],&[0.25,0.75]],1e-12,1).unwrap();
        assert!(e.upper-e.lower > 1e-12 && e.iterations == 1);
        assert!(capacity(&[&[0.4, 0.7]],1e-9,1).is_err());
        assert!(capacity(&[&[f64::NAN, 0.0]],1e-9,1).is_err());
        assert!(capacity(&[&[0.9, 0.1],&[1.0]],1e-9,1).is_err());
        assert!(capacity(&[],1e-9,1).is_err());
    }
}
