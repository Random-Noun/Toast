use crate::module::Coord;

mod module;

fn main() {
    let point = Coord::new(5, 5);
    println!("x is {}, y is {}", point.x(), point.y());
    println!("{point:?}");
}

