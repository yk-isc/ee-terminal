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
            KeyCode::Char('1') => app_state.active_module = ActiveModule::Projects,
            KeyCode::Char('2') => app_state.active_module = ActiveModule::Components,
            KeyCode::Char('3') => app_state.active_module = ActiveModule::Calculator,

            KeyCode::Enter if app_state.active_module == ActiveModule::Projects => {
                if let Some(index) = app_state.list_state.selected() {
                    if let Some(item) = app_state.items.get_mut(index) {
                        item.is_done = !item.is_done;
                    }
                }
            }
            KeyCode::Char(c) if app_state.active_module == ActiveModule::Projects => match c {
                'a' => {
                    app_state.is_add_new = true;
                }
                'd' => {
                    if let Some(index) = app_state.list_state.selected() {
                        app_state.items.remove(index);
                    }
                }
                'k' => {
                    app_state.list_state.select_previous();
                }
                'j' => {
                    app_state.list_state.select_next();
                }
                _ => {}
            },
            _ => {}
        }
    }
    false
}