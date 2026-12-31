use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind};

use crate::app::{ActiveModule, AppState, FormAction};

pub fn handle_add_new(key: KeyEvent, app_state: &mut AppState) -> FormAction {
    if key.kind == KeyEventKind::Press {
        match key.code {
            KeyCode::Char(c) => {
                app_state.input_value.push(c);
            }
            KeyCode::Backspace => {
                app_state.input_value.pop();
            }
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

pub fn handle_key(key: KeyEvent, app_state: &mut AppState) -> bool {
    if key.kind == KeyEventKind::Press {
        match key.code {
            KeyCode::Esc => {
                return true; // breaks loop with esc
            }
        }
    }
}