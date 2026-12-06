pub fn twice(x: i32) -> i32 {
    x * 2
}
pub fn thrice(x: i32) -> i32 {
    x * 3
}

pub fn quad(x: i32) -> i32 {
    twice(twice(x))
}
pub fn octo(x: i32) -> i32 {
    quad(twice(x))
}
