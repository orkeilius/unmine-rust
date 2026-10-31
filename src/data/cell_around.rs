use eframe::wgpu::Color;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum CellAround {
    Zero,
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
}

impl CellAround {
    pub fn new(value: usize) -> CellAround {
        match value {
            1 => CellAround::One,
            2 => CellAround::Two,
            3 => CellAround::Three,
            4 => CellAround::Four,
            5 => CellAround::Five,
            6 => CellAround::Six,
            7 => CellAround::Seven,
            8 => CellAround::Eight,
            _ => CellAround::Zero,
        }
    }
    pub fn color(&self) -> Color {
        todo!()
        //TODO: match self {
        //     CellAround::Zero => Color::from_hex(0xffffff),
        //     CellAround::One => Color::from_hex(0x8AC0D1),
        //     CellAround::Two => Color::from_hex(0x293462),
        //     CellAround::Three => Color::from_hex(0xA8FF3E),
        //     CellAround::Four => Color::from_hex(0x2B580C),
        //     CellAround::Five => Color::from_hex(0x8B8A8B),
        //     CellAround::Six => Color::from_hex(0xF7BE16),
        //     CellAround::Seven => Color::from_hex(0xF96D15),
        //     CellAround::Eight => Color::from_hex(0xCB00D6),
        // }
    }
}

#[cfg(test)]
mod test {
    use parameterized::parameterized;
    use crate::data::cell_around::CellAround;

    #[parameterized(
        value = { 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 42 },
        expected = {
            CellAround::Zero,
            CellAround::One,
            CellAround::Two,
            CellAround::Three,
            CellAround::Four,
            CellAround::Five,
            CellAround::Six,
            CellAround::Seven,
            CellAround::Eight,
            CellAround::Zero,
            CellAround::Zero,
        }
    )]
    fn new(value: usize, expected: CellAround) {
        assert_eq!(CellAround::new(value), expected);
    }

    #[parameterized(
        cell_around = {
            CellAround::Zero,
            CellAround::One,
            CellAround::Two,
            CellAround::Three,
            CellAround::Four,
            CellAround::Five,
            CellAround::Six,
            CellAround::Seven,
            CellAround::Eight,
        },
        expected_hex = {
            0xffffff,
            0x8AC0D1,
            0x293462,
            0xA8FF3E,
            0x2B580C,
            0x8B8A8B,
            0xF7BE16,
            0xF96D15,
            0xCB00D6,
        }
    )]
    fn color(cell_around: CellAround, expected_hex: u32) {
        //TODO: assert_eq!(cell_around.color(), Color::from_hex(expected_hex));
    }
}
