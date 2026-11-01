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
             CellAround::Zero => Color32::from_hex("#ffffff").unwrap(),
             CellAround::One => Color32::from_hex("#8AC0D1").unwrap(),
             CellAround::Two => Color32::from_hex("#293462").unwrap(),
             CellAround::Three => Color32::from_hex("#A8FF3E").unwrap(),
             CellAround::Four => Color32::from_hex("#2B580C").unwrap(),
             CellAround::Five => Color32::from_hex("#8B8A8B").unwrap(),
             CellAround::Six => Color32::from_hex("#F7BE16").unwrap(),
             CellAround::Seven => Color32::from_hex("#F96D15").unwrap(),
             CellAround::Eight => Color32::from_hex("#CB00D6").unwrap(),
         }
    }
}

#[cfg(test)]
mod test {
    use eframe::epaint::Color32;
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
        assert_eq!(cell_around.color(), Color32::from_hex(expected_hex).unwrap());
    }
}
