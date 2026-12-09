use egui::Color32;
use crate::theme::color::{CELL_0, CELL_1, CELL_2, CELL_3, CELL_4, CELL_5, CELL_6, CELL_7, CELL_8};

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
    pub fn new(value: usize) -> Self {
        match value {
            1 => Self::One,
            2 => Self::Two,
            3 => Self::Three,
            4 => Self::Four,
            5 => Self::Five,
            6 => Self::Six,
            7 => Self::Seven,
            8 => Self::Eight,
            _ => Self::Zero,
        }
    }
    pub fn color(&self) -> Color32 {
        match self {
            Self::Zero => CELL_0,
            Self::One => CELL_1,
            Self::Two => CELL_2,
            Self::Three => CELL_3,
            Self::Four => CELL_4,
            Self::Five => CELL_5,
            Self::Six => CELL_6,
            Self::Seven => CELL_7,
            Self::Eight => CELL_8,
        }
    }
}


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
            Color32::from_hex(expected_hex).expect("color conversion error")
        );
    }
}
