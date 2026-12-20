const TOL: f64 = 1e-12;

fn main() {
    let half_sqrt2 = 2_f64.sqrt() / 2.0;

    check("orthogonal", [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 0.0);
    check("parallel", [1.0, 2.0, 3.0], [2.0, 4.0, 6.0], 1.0);
    check("opposite", [1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], -1.0);
    check("45 degrees", [1.0, 1.0, 0.0], [1.0, 0.0, 0.0], half_sqrt2);
    check("zero vector", [0.0, 0.0, 0.0], [1.0, 2.0, 0.0], 0.0);

    let cos_45 = cosine3([1.0, 1.0, 0.0], [1.0, 0.0, 0.0]);
    println!("45 degrees with == : {}", cos_45 == half_sqrt2);
    println!("expected value     : {half_sqrt2:.17}");
}

/// Print the cosine of `a` and `b`, and whether it matches `expected`.
fn check(name: &str, a: [f64; 3], b: [f64; 3], expected: f64) {
    let result = cosine3(a, b);
    let ok = approx_eq(result, expected, TOL);
    println!("{name:<11} : {result:.17} ok = {ok}");
}

/// Dot product: multiply matching positions, then add.
fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Length of a vector: the square root of its dot product with itself.
fn norm3(a: [f64; 3]) -> f64 {
    dot3(a, a).sqrt()
}

/// Cosine similarity. Returns 0 if either vector is all zeros, like the Python version.
fn cosine3(a: [f64; 3], b: [f64; 3]) -> f64 {
    let norm_a = norm3(a);
    let norm_b = norm3(b);

    // Check before dividing: 0.0 / 0.0 is NaN, not an error.
    if norm_a == 0.0 || norm_b == 0.0 {
        return 0.0;
    }

    dot3(a, b) / (norm_a * norm_b)
}

fn approx_eq(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}
