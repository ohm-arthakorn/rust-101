fn main() {
    let sensor_id=  1;
    let mut temperature = 25;
    println!("Sensor {sensor_id}: {temperature} C");
    temperature = 30;
    println!("Sensor {sensor_id}: {temperature} C");

    const OFFSET: i32 = 2; 
    let t = 25; 
    let mut t = t + OFFSET;

    {
        t = t * 2;
        println!("inner: {t}");
    }

    println!("outer: {t}");
}
