use crate::data::game_state::GameState;

pub enum ScreenState {
    TitleScreen,
    MainMenu(Vec<SaveFile>),
    GameScreen(GameState),
    Settings,
    NewGame,
    EndScreen(EndScreenState),
}


#[derive(PartialEq, Eq, Debug)]
pub struct EndScreenState {
    win : bool,
    mine_flagged: usize,
    cell_discoverd: usize
}

pub struct SaveFile {
    name : String,
    game_state: GameState
}