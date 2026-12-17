fn main() {
    println!("{}", add_one(254));
    // println!("{}", add_one(255));

    println!("2.1 : {}", 300_i32 as u8);
    println!("2.2 : {}", -1_i32 as u8);
    println!("2.3 : {}", 3.99_f64 as i32);
    println!("2.4 : {}", -3.99_f64 as i32);
    println!("2.5 : {}", 300.0_f64 as u8);

    let p = approx_eq(0.1+0.2, 0.3, 1e-12);
    let a = 0.1;
    let b = 0.2;
    println!("0.1 + 0.2 is {:.20}", a+b);
    println!("0.1 + 0.2 == 0.3 is {}", 0.1+0.2==0.3);
    println!("approx_eq(a: 0.1+0.2, b: 0.3, tol: 1e-12) is {}", p);
}

fn add_one(x: u8) -> u8{
    x + 1
}

// สร้างฟังก์ชันสำหรับการรับค่าตัวแปรสองตัวเข้ามาตรวจสอบว่า tol มีค่าไม่เกิน 1e-12 
fn approx_eq(a: f64, b: f64, tol: f64) -> bool {
    let diff = b - a;

    if diff.abs() <= tol {
        true
    }
    else {
        false
    }
}