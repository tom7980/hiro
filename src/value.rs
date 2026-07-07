use std::fmt::Display;

#[derive(Clone, Copy, Debug)]
pub enum Value {
    HInt(u64),
    HFloat(f32),
    HBool(bool)
}

impl Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let fmt = match self {
            Value::HInt(x) => format!("Value::HInt({})", x),
            Value::HFloat(x) => format!("Value::HFloat({})", x),
            Value::HBool(x) => format!("Value::HBool({})", x),
        };

        write!(f, "{}", fmt)
    }
}
