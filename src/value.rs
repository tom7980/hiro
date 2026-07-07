#[derive(Clone, Copy)]
pub enum Value {
    HInt(u64),
    HFloat(f32),
    HBool(bool)
}
