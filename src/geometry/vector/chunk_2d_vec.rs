use crate::data::chunk::CHUNK_SIZE;
use crate::geometry::vector::global_2d_vec::Global2dVec;
use crate::geometry::vector::position::Position;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Chunk2dVec {
    pub x: u8,
    pub y: u8,
}

impl Position for Chunk2dVec {
    type Coord = u8;
    fn x(&self) -> u8 {
        self.x
    }
    fn y(&self) -> u8 {
        self.y
    }

    fn new(x: Self::Coord, y: Self::Coord) -> Self {
        Self { x, y }
    }
}

impl Chunk2dVec {
    pub fn to_global(&self, chunk_position: &Global2dVec) -> Global2dVec {
        let cell_position_of_chunk = chunk_position.scalar_multiply(CHUNK_SIZE as f32);
        Global2dVec {
            x: cell_position_of_chunk.x() + self.x() as isize,
            y: cell_position_of_chunk.y() + self.y() as isize,
        }
    }
    pub fn dot_product(&self) -> u16 {
        self.x as u16 * self.y as u16
    }
}

impl From<Global2dVec> for Chunk2dVec {
    fn from(global_position: Global2dVec) -> Self {
        Self::new(
            u8::try_from(global_position.x.rem_euclid(CHUNK_SIZE.cast_signed()))
                .expect("error converting to u8"),
            u8::try_from(global_position.y.rem_euclid(CHUNK_SIZE.cast_signed()))
                .expect("error converting to u8"),
        )
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use parameterized::parameterized;

    #[test]
    fn new_and_coordinates() {
        let vec = Chunk2dVec::new(12, 34);
        assert_eq!(vec.x, 12);
        assert_eq!(vec.y, 34);
        assert_eq!(vec.x(), 12);
        assert_eq!(vec.y(), 34);
    }

    #[parameterized(
        chunk_x = { 0, 5, 10, 10 },
        chunk_y = { 0, 10, 20, 20 },
        global_chunk_x = { 0, 1, -1, 2 },
        global_chunk_y = { 0, 2, -2, -3 },
        expected_global_x = { 0, 261, -246, 522 },
        expected_global_y = { 0, 522, -492, -748 }
    )]
    fn to_global(
        chunk_x: u8,
        chunk_y: u8,
        global_chunk_x: isize,
        global_chunk_y: isize,
        expected_global_x: isize,
        expected_global_y: isize,
    ) {
        let chunk_vec = Chunk2dVec::new(chunk_x, chunk_y);
        let chunk_pos = Global2dVec::new(global_chunk_x, global_chunk_y);
        let global_vec = chunk_vec.to_global(&chunk_pos);
        assert_eq!(
            global_vec,
            Global2dVec::new(expected_global_x, expected_global_y)
        );
    }

    #[parameterized(
        gx = { 0, 15, 256, 257, 512, -10, -256, -257 },
        gy = { 0, 30, 256, 258, 513, -20, -256, -258 },
        expected_cx = { 0, 15, 0, 1, 0, 246, 0, 255 },
        expected_cy = { 0, 30, 0, 2, 1, 236, 0, 254 }
    )]
    fn from_global_2d_vec(gx: isize, gy: isize, expected_cx: u8, expected_cy: u8) {
        let global = Global2dVec::new(gx, gy);
        let chunk = Chunk2dVec::from(global);
        assert_eq!(chunk, Chunk2dVec::new(expected_cx, expected_cy));
    }
}
