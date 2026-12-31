mod app;
mod event;
mod ui;

use color_eyre::eyre::{Ok, Result};
use app::{AppState, FormAction, TodoItem};
use event::{handle_add_new, handle_key};
use ratatui::{
    DefaultTerminal, crossterm::event::{self, Event},
};

fn main() -> Result<()> {
    let mut state = AppState::default();
    color_eyre::install()?;

    let terminal = ratatui::init();
    let result = run(terminal, &mut state);

    ratatui::restore();
    result
}

fn run(mut terminal: DefaultTerminal, app_state:&mut AppState) -> Result<()> {
    loop {
        //Rendering
        terminal.draw(|f| ui::render(f, app_state))?;
        //Input handling
        if let Event::Key(key) = event::read()? {
            if app_state.is_add_new {
                match handle_add_new(key, app_state) {
                    FormAction::None => {},
                    FormAction::Submit => {
                        app_state.is_add_new = false;
                        if !app_state.input_value.trim().is_empty() {
                            app_state.items.push(TodoItem{
                                is_done: false,
                                description: app_state.input_value.clone()
                            });
                        }
                        app_state.input_value.clear();
                    }
                    FormAction::Escape => {
                        app_state.is_add_new = false;
                        app_state.input_value.clear();
                    }
                }
            } else if handle_key(key, app_state) {
                break;
            }
        }
    }
    Ok(())
}