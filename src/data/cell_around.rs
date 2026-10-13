use macroquad::color::Color;

#[derive(Debug,PartialEq)]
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
        match self {
            CellAround::Zero => Color::from_hex(0xffffff),
            CellAround::One => Color::from_hex(0x8AC0D1),
            CellAround::Two => Color::from_hex(0x293462),
            CellAround::Three => Color::from_hex(0xA8FF3E),
            CellAround::Four => Color::from_hex(0x2B580C),
            CellAround::Five => Color::from_hex(0x8B8A8B),
            CellAround::Six => Color::from_hex(0xF7BE16),
            CellAround::Seven => Color::from_hex(0xF96D15),
            CellAround::Eight => Color::from_hex(0xCB00D6),
        }
    }
}
