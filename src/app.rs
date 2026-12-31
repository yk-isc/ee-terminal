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

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum CalcFormula {
    #[default]
    OhmsLaw,
    VoltageDivider,
    RcFilter,
}

impl CalcFormula {
    pub const ALL: [CalcFormula; 3] = [
        CalcFormula::OhmsLaw,
        CalcFormula::VoltageDivider,
        CalcFormula::RcFilter,
    ];

    pub fn title(self) -> &'static str {
        match self {
            CalcFormula::OhmsLaw => "Ohm's Law (V, I-> R, P)",
            CalcFormula::VoltageDivider => "Voltage Divider (Vin, R1, R2 -> Vout)",
            CalcFormula::RcFilter => "RC Filter (R, C -> Cutoff fc)",
        }
    }

    pub fn field_labels(self) -> &'static [&'static str] {
        match self {
            CalcFormula::OhmsLaw => &["Voltage V (V)", "Current I (A)"],
            CalcFormula::VoltageDivider => &["Vin (V)", "R1 (Ohms)", "R2 (Ohms)"],
            CalcFormula::RcFilter => &["Resistance R (Ohms)", "Capacitance C (uF)"],
        }
    }
}

#[derive(Debug)]
pub struct CalcState {
    pub formula: CalcFormula,
    pub active_field: usize,
    pub inputs: [String; 3],
}

impl Default for CalcState {
    fn default() -> Self {
        Self {
            formula: CalcFormula::OhmsLaw,
            active_field: 0,
            inputs: [String::from("5.0"), String::from("0.02"), String::from("1000.0")],
        }
    }
}

impl CalcState {
    pub fn next_formula(&mut self) {
        let idx = CalcFormula::ALL
            .iter()
            .position(|&f| f == self.formula)
            .unwrap_or(0);
        self.formula = CalcFormula::ALL[(idx + 1) % CalcFormula::ALL.len()];
        self.active_field = 0;
    }

    pub fn next_field(&mut self) {
        let count = self.formula.field_labels().len();
        self.active_field = (self.active_field + 1) % count;
    }

    pub fn evaluate(&self) -> String {
        let a: f64 = self.inputs[0].parse().unwrap_or(0.0);
        let b: f64 = self.inputs[1].parse().unwrap_or(0.0);
        let c: f64 = self.inputs[2].parse().unwrap_or(0.0);

        match self.formula {
            CalcFormula::OhmsLaw => {
                if b == 0.0 {
                    "Resistance R: Infinity (I = 0 A)\nPower P:      0.000 W".to_string()
                } else {
                    let r = a / b;
                    let p = a * b;
                    format!("Resistance R: {:.4} Ohms\nPower P:      {:.4} W ({:.2} mW)", r, p, p * 1000.0)
                }
            }

            CalcFormula::VoltageDivider => {
                if b + c == 0.0 {
                    "Vout: Undefined (R1 + R2 = 0)".to_string()
                } else {
                    let vout = a * (c / (b + c));
                    let current_ma = (a / (b + c)) * 1000.0;
                    format!("Output Vout  {:.4} V\nDivider I:      {:.4} mA", vout, current_ma)
                }
            }

            CalcFormula::RcFilter => {
                let c_farads = b * 1e-6;
                if a <= 0.0 || c_farads <= 0.0 {
                    "Cutoff fc:    Enter positive R and C".to_string()
                } else {
                    let fc = 1.0 / (2.0 * std::f64::consts::PI * a * c_farads);
                    let tau_ms = a * c_farads * 1000.0;
                    format!("Cutoff fc:    {:.4} Hz\nTime Const τ: {:.4} ms", fc, tau_ms)
                }
            }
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
    pub calc: CalcState,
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