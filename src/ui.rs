use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::ToSpan,
    widgets::{Block, BorderType, List, ListItem, Padding, Paragraph, Widget},
    Frame,
};

use crate::app::{ActiveModule, AppState};

pub fn render(frame: &mut Frame, app_state: &mut AppState) {
    let [outer_area] = Layout::vertical([Constraint::Fill(1)])
    .margin(1)
    .areas(frame.area());

    let [sidebar_area, workspace_area] =
    Layout::horizontal([Constraint::Length(24), Constraint::Fill(1)]).areas(outer_area);

    render_sidebar(sidebar_area, frame, app_state);

    match app_state.active_module {
        ActiveModule::Projects => {
            if app_state.is_add_new {
                render_input_form(app_state, workspace_area, frame);
            } else {
                render_list(workspace_area, frame, app_state);
            }
        }
        ActiveModule::Components => {
            Paragraph::new("BOM & Component Inventory [Ctrl + 1 to return to Lab Projects]")
                .block(
                    Block::bordered()
                    .border_type(BorderType::Rounded)
                    .title(" BOM / Parts ".to_span().into_centered_line())
                    .fg(Color::Cyan),
                )
                .render(workspace_area, frame.buffer_mut());
        }
        ActiveModule::Calculator => {
            render_calculator(workspace_area, frame, app_state);
        }
    }
}

fn render_calculator(area: Rect, frame: &mut Frame<'_>, app_state: &AppState) {
    let outer_block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(" EME Calculator ".to_span().into_centered_line())
        .title_bottom(
            " Switch Formula [f] Next Field [Tab] Clear Field [c] Close [Esc] "
            .to_span().into_centered_line()
        )
        .fg(Color::Rgb(255, 165, 0));

    let inner = outer_block.inner(area);
    outer_block.render(area, frame.buffer_mut());

    let [formula_area, inputs_area, result_area] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(5),
        Constraint::Fill(1),
    ])
    .margin(1).areas(inner);

    Paragraph::new(format!("Active Formula: {}", app_state.calc.formula.title()))
        .block(Block::bordered().border_type(BorderType::Rounded))
        .fg(Color::Yellow)
        .render(formula_area, frame.buffer_mut());

    let labels = app_state.calc.formula.field_labels();
    let input_chunks = Layout::horizontal(
        labels
            .iter()
            .map(|_| Constraint::Fill(1))
            .collect::<Vec<_>>(),
    ).split(inputs_area);

    for (i, label) in labels.iter().enumerate() {
        let is_selected = i == app_state.calc.active_field;
        let border_color = if is_selected { Color::Green } else { Color:: White };
        Paragraph::new(app_state.calc.inputs[i].as_str())
            .block(
                Block::bordered()
                    .border_type(BorderType::Rounded)
                    .title(format!(" {} ", label))
                    .fg(border_color),
            )
            .render(input_chunks[i], frame.buffer_mut());
    }

    Paragraph::new(app_state.calc.evaluate())
        .block(
            Block::bordered()
                .border_type(BorderType::Rounded)
                .title(" Results ")
                .padding(Padding::uniform(1)),
        )
        .fg(Color::Cyan)
        .render(result_area, frame.buffer_mut());
}

fn render_sidebar(area: Rect, frame:  &mut Frame<'_>, app_state: &AppState) {
    let items = ActiveModule::ALL.iter().map(|m| {
        if *m == app_state.active_module {
            ListItem::from(format!("> {}", m.title())).fg(Color::Green)
        } else {
        ListItem::from(format!("  {}", m.title()))
        }
    });

    List::new(items)
    .block(
        Block::bordered()
            .border_type(BorderType::Rounded)
            .title(" EME Environment ".to_span().into_centered_line())
            .title_bottom(" [Ctrl + 1-3] Switch ".to_span().into_centered_line())
            .fg(Color::Rgb(255, 165, 0)),
    )
    .render(area, frame.buffer_mut());
}

fn render_input_form(app_state: &mut AppState, border_area: Rect, frame: &mut Frame<'_>) {
    Paragraph::new(app_state.input_value.as_str())
        .block(
            Block::bordered()
                .title(" Input Task ".to_span().into_centered_line())
                .title_bottom(
                    " Back [Esc] Confirm [Enter] ".to_span().into_centered_line(),
                )
                .fg(Color::Green)
                .padding(Padding::uniform(1))
                .border_type(BorderType::Rounded),
        )
        .render(border_area, frame.buffer_mut());
}

fn render_list(border_area: Rect, frame: &mut Frame<'_>, app_state: &mut AppState) {
    let [inner_area] = Layout::vertical([Constraint::Fill(1)])
        .margin(1)
        .areas(border_area);

    Block::bordered()
        .border_type(BorderType::Rounded)
        .title(" Lab Projects ".to_span().into_centered_line())
        .title_bottom(
            " New [a] Down [j] Up [k] Delete [d] Done [Enter] Close [Esc] ".to_span().into_centered_line(),
        )
        .fg(Color::Rgb(255, 165, 0))
        .render(border_area, frame.buffer_mut());

    let list = List::new(app_state.items.iter().map(|x| {
        let value = if x.is_done {
            x.description.to_span().crossed_out()
        } else {
            x.description.to_span()
        };
        ListItem::from(value)
    }))
    .highlight_symbol(">")
    .highlight_style(Style::default().fg(Color::Green));
    frame.render_stateful_widget(list, inner_area, &mut app_state.list_state);
}