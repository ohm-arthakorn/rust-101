fn main() {
    let y = {
        let x = 3;
        x + 1  
    };

    println!("y = {y}");

    let z = {
        let x = 3;
        x + 1
    };

    println!("z = {z}");

    let c = hypot(3.0, 4.0);
    let c2 = hypot(1.0, 1.0);
    println!("c = {:.1}", c);
    println!("c2 = {:.4}", c2);
}

// fn five() -> i32 {
//     5
// }

// fn five_semi() -> i32 {
//     5;
//     3
// }

// fn five_return() -> i32 {
//     return 5;
// }

fn square(x: f64) -> f64 {
    x * x
}

fn hypot(a: f64, b: f64) -> f64 {
    (square(a)+square(b)).sqrt()
}