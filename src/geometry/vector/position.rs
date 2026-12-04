use num_traits::{Num, NumCast};
use std::fmt::Debug;

pub trait Position {
    type Coord: Num + NumCast + Copy + PartialOrd + Debug + Sized;
    fn x(&self) -> Self::Coord;
    fn y(&self) -> Self::Coord;
    fn new(x: Self::Coord, y: Self::Coord) -> Self
    where
        Self: Sized;

    fn scalar_multiply(&self, scalar: f32) -> Self
    where
        Self: Sized,
    {
        let x_f32: f32 = NumCast::from(self.x()).expect("value to big for f32");
        let y_f32: f32 = NumCast::from(self.y()).expect("value to big for f32");

        Self::new(
            NumCast::from(x_f32 * scalar).expect("value to big for position"),
            NumCast::from(y_f32 * scalar).expect("value to big for position"),
        )
    }
}
