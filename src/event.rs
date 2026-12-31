use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind};

use crate::app::{ActiveModule, AppState, FormAction};

pub fn handle_add_new(key: KeyEvent, app_state: &mut AppState) -> FormAction {
    if key.kind == KeyEventKind::Press {
        match key.code {
            KeyCode::Enter => {
                return FormAction::Submit;
            }
            KeyCode::Esc => {
                return FormAction::Escape;
            }
            _ => {}
        }
    }
    FormAction::None
}