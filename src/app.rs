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
            
        }
    }
}