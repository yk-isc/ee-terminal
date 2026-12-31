use ratatui::widgets::ListState;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ActiveModule {
    #[default]
    Projects,
    Components,
    Calculator,
}

impl ActiveModule {
    pub const ALL: [ActiveModule; 3] = [
        ActiveModule::Projects,
        ActiveModule::Components,
        ActiveModule::Calculator,
    ];

    pub fn title(self) -> &'static str {
        match self {
            ActiveModule::Projects => "1. Lab Projects",
            ActiveModule::Components => "2. BOM/Parts",
            ActiveModule::Calculator => "3. Circuit Calc",
        }
    }
}

#[derive(Debug, Default)]
pub struct AppState {
    pub active_module: ActiveModule,
    pub items: Vec<TodoItem>,
    pub list_state: ListState,
    pub is_add_new: bool,
    pub input_value: String,
}

#[derive(Debug, Default)]
pub struct TodoItem {
    pub is_done: bool,
    pub description: String,
}

pub enum FormAction {
    None,
    Submit,
    Escape,
}