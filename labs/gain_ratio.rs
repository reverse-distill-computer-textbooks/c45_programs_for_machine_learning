fn entropy(counts: &[u32]) -> f64 {
    let n = counts.iter().sum::<u32>() as f64;
    counts.iter().filter(|&&x| x > 0).map(|&x| {
        let p = x as f64 / n;
        -p * p.log2()
    }).sum()
}

fn score(a: [u32; 2], b: [u32; 2], u: u32) -> f64 {
    let [na, nb] = [a.iter().sum::<u32>(), b.iter().sum::<u32>()];
    if na == 0 || nb == 0 { return 0.0; }
    let k = (na + nb) as f64;
    let gain = entropy(&[a[0] + b[0], a[1] + b[1]])
        - (na as f64 * entropy(&a) + nb as f64 * entropy(&b)) / k;
    gain * k / (k + u as f64) / entropy(&[na, nb, u])
}

fn oracle(a: [u32; 2], b: [u32; 2], u: u32) -> f64 {
    let rows = [a.iter().sum::<u32>(), b.iter().sum::<u32>()];
    let k = (rows[0] + rows[1]) as f64;
    let n = k + u as f64;
    let mut mi = 0.0;
    for (i, row) in [a,b].iter().enumerate() {
        for (j, &x) in row.iter().enumerate() {
            if x > 0 {
                let denom = rows[i] as f64 * (a[j] + b[j]) as f64;
                mi += x as f64 * (x as f64 * k / denom).log2();
            }
        }
    }
    mi / [rows[0], rows[1], u].iter().filter(|&&x| x > 0)
        .map(|&x| x as f64 * (n / x as f64).log2()).sum::<f64>()
}

fn main() {
    if std::env::args().any(|s| s == "--test") {
        let mut cases = 0;
        for id in 0..3125 {
            let a = [id % 5, (id / 5) % 5];
            let b = [(id / 25) % 5, (id / 125) % 5];
            let u = id / 625;
            let want = if a == [0,0] || b == [0,0] { 0.0 } else { oracle(a,b,u) };
            assert!((score(a,b,u)-want).abs() < 1e-12);
            cases += 1;
        }
        println!("passed {cases} contingency comparisons");
    } else {
        for u in [0,4,12] {
            println!("unknown={u} ratio={:.6}",score([5,1],[1,3],u));
        }
    }
}
