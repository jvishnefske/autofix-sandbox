pub fn twice(x: i32) -> i32 {
    x * 2
}

pub fn sextuple(x: i32) -> i32 {
    twice(x) * 3
}
pub fn dodeca(x: i32) -> i32 {
    sextuple(twice(x))
}
