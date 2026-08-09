#![allow(dead_code, unused_variables)]

// INFO: -----------------------------------------
// INFO: GENERICS
// INFO: -----------------------------------------

struct Point<T, U> {
    x: T,
    y: U,
}

impl<T, U> Point<T, U> {
    fn new(x: T, y: U) -> Self {
        Point { x, y }
    }
}

impl Point<i32, i32> {
    fn printing(&self) {
        println!("Point coordinates: ({}, {})", self.x, self.y);
    }
}

impl Point<f64, f64> {
    fn printing(&self) {
        println!("Point coordinates: ({}, {})", self.x, self.y);
    }
}

fn add_points<T, U>(p1: &Point<T, U>, p2: &Point<T, U>) -> Point<T, U> {
    unimplemented!();
}

fn main() {
    let origin = Point::new(0, 0);
    let p1 = Point::new(1.0, 2.0);

    let p2 = Point::new(5, 5.0);

    origin.printing();

    add_points(&origin, &origin);
    add_points(&p1, &p1);
}
