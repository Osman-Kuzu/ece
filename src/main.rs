use std::env;

fn ece(samples: &[(f64, bool)], bins: usize) -> f64 {
    let mut total = 0.0;
    for b in 0..bins {
        let lo = b as f64 / bins as f64;
        let hi = (b + 1) as f64 / bins as f64;
        let group: Vec<_> = samples.iter().filter(|(p, _)| *p >= lo && (*p < hi || (b + 1 == bins && *p <= hi))).collect();
        if group.is_empty() { continue; }
        let confidence = group.iter().map(|(p, _)| *p).sum::<f64>() / group.len() as f64;
        let accuracy = group.iter().filter(|(_, ok)| *ok).count() as f64 / group.len() as f64;
        total += (confidence - accuracy).abs() * group.len() as f64 / samples.len() as f64;
    }
    total
}

fn main() {
    let samples = [(0.9, true), (0.8, true), (0.6, false), (0.4, false)];
    println!("ece: {:.3}", ece(&samples, 2));
    let _ = env::args();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn perfect_groups_have_zero_error() { assert_eq!(ece(&[(0.0, false), (1.0, true)], 2), 0.0); }
    #[test] fn empty_input_is_zero() { assert_eq!(ece(&[], 10), 0.0); }
}
