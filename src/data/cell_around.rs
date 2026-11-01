use egui::Color32;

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
    pub fn color(&self) -> Color32 {
        match self {
            CellAround::Zero => ZERO,
            CellAround::One => ONE,
            CellAround::Two => TWO,
            CellAround::Three => THREE,
            CellAround::Four => FOUR,
            CellAround::Five => FIVE,
            CellAround::Six => SIX,
            CellAround::Seven => SEVEN,
            CellAround::Eight => EIGHT,
        }
    }
}
const ZERO: Color32 = Color32::from_rgb(0xff, 0xff, 0xff);
const ONE: Color32 = Color32::from_rgb(0x8A, 0xC0, 0xD1);
const TWO: Color32 = Color32::from_rgb(0x29, 0x34, 0x62);
const THREE: Color32 = Color32::from_rgb(0xa8, 0xff, 0x3e);
const FOUR: Color32 = Color32::from_rgb(0x2b, 0x58, 0x0c);
const FIVE: Color32 = Color32::from_rgb(0x8b, 0x8a, 0x8b);
const SIX: Color32 = Color32::from_rgb(0xf7, 0xbe, 0x16);
const SEVEN: Color32 = Color32::from_rgb(0xf9, 0x6d, 0x15);
const EIGHT: Color32 = Color32::from_rgb(0xcb, 0x00, 0xd6);

#[cfg(test)]
mod test {
    use crate::data::cell_around::CellAround;
    use eframe::epaint::Color32;
    use parameterized::parameterized;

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
            "#ffffff",
            "#8AC0D1",
            "#293462",
            "#A8FF3E",
            "#2B580C",
            "#8B8A8B",
            "#F7BE16",
            "#F96D15",
            "#CB00D6",
        }
    )]
    fn color(cell_around: CellAround, expected_hex: &str) {
        assert_eq!(
            cell_around.color(),
            Color32::from_hex(expected_hex).unwrap()
        );
    }
}
