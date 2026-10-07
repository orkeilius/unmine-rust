use std::fmt::Debug;
use num_traits::{Num, NumCast};

pub trait Position {
    type Coord: Num + NumCast + Copy + PartialOrd + Debug;
    fn x(&self) -> Self::Coord;
    fn y(&self) -> Self::Coord;
    fn new(x: Self::Coord, y: Self::Coord) -> Self;

    fn is_in_bounds<P: Position<Coord=Self::Coord>>(&self, other: &P) -> bool {
        self.x() >= other.x() && self.y() >= other.y()
    }

    fn scalar_multiply(&self, scalar: f32) -> Self where Self: Sized {
        let x_f32: f32 = NumCast::from(self.x()).unwrap();
        let y_f32: f32 = NumCast::from(self.y()).unwrap();

        Self::new(
            NumCast::from(x_f32 * scalar).unwrap(),
            NumCast::from(y_f32 * scalar).unwrap()
        )
    }
}