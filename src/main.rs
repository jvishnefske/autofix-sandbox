fn main() {
    println!("hello");
    let v = compute(3, 4);
    println!("{}", v);
}

fn compute(a: i32, b: i32) -> i32 {
    let sum = a + b;
    sum * 2
}
