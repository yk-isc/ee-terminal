use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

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
        if key.modifiers.contains(KeyModifiers::CONTROL) {
            match key.code {
                KeyCode::Char('1') => {
                    app_state.active_module = ActiveModule::Projects;
                    return false;
                }
                KeyCode::Char('2') => {
                    app_state.active_module = ActiveModule::Components;
                    return false;
                }
                KeyCode::Char('3') => {
                    app_state.active_module = ActiveModule::Calculator;
                    return false;
                }
                _ => {}
            }
        }

        match key.code {
            KeyCode::Esc => {
                return true; // breaks loop with esc
            }

            // lab projects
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
            // EME calculator
            
            KeyCode::Tab if app_state.active_module == ActiveModule::Calculator => {
                app_state.calc.next_field();
            }
            KeyCode::Backspace if app_state.active_module == ActiveModule::Calculator => {
                let idx = app_state.calc.active_field;
                app_state.calc.inputs[idx].pop();
            }
            KeyCode::Char(c) if app_state.active_module == ActiveModule::Calculator => match c {
                'f' => app_state.calc.next_formula(),
                'c' => {
                    let idx = app_state.calc.active_field;
                    app_state.calc.inputs[idx].clear();
                }
                '0'..='9' | '.' => {
                    let idx = app_state.calc.active_field;
                    if c != '.' || !app_state.calc.inputs[idx].contains('.') {
                        app_state.calc.inputs[idx].push(c);
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }
    false
}