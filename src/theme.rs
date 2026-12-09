
pub mod color {
    use egui::Color32;

    pub const CELL_HIDDEN: Color32 = Color32::from_rgb(100, 100, 100);
    pub const CELL_FLAGGED: Color32 = Color32::from_rgb(255, 100, 100);
    pub const CELL_MINE: Color32 = Color32::from_rgb(255, 0, 0);

    #[cfg(feature = "profile")]
    pub const CHUNK_NOT_RENDERED: Color32 = Color32::DARK_GRAY;
    #[cfg(not(feature = "profile"))]
    pub const CHUNK_NOT_RENDERED: Color32 = CELL_HIDDEN;
    pub const MENU_BACKGROUND: Color32 = Color32::from_rgb(244, 244, 244);

    pub const TITLE_BACKGROUND: Color32 = Color32::from_rgb(100, 100, 100);
    pub const MOUSE_OVER_COLOR: Color32 = Color32::from_rgba_premultiplied(100, 100, 100, 128);

    pub const CELL_0: Color32 = Color32::from_rgb(0xff, 0xff, 0xff);
    pub const CELL_1: Color32 = Color32::from_rgb(0x8A, 0xC0, 0xD1);
    pub const CELL_2: Color32 = Color32::from_rgb(0x29, 0x34, 0x62);
    pub const CELL_3: Color32 = Color32::from_rgb(0xa8, 0xff, 0x3e);
    pub const CELL_4: Color32 = Color32::from_rgb(0x2b, 0x58, 0x0c);
    pub const CELL_5: Color32 = Color32::from_rgb(0x8b, 0x8a, 0x8b);
    pub const CELL_6: Color32 = Color32::from_rgb(0xf7, 0xbe, 0x16);
    pub const CELL_7: Color32 = Color32::from_rgb(0xf9, 0x6d, 0x15);
    pub const CELL_8: Color32 = Color32::from_rgb(0xcb, 0x00, 0xd6);

}
