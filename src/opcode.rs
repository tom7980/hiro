use crate::vm::VmError;

pub enum Opcode {
    Nop,
    Imm,
    Load,
    Store,
    Add,
    Div,
    Mov,
    Mul,
    Sub,
}

impl TryFrom<u8> for Opcode {
    type Error = VmError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Opcode::Nop),
            1 => Ok(Opcode::Imm),
            2 => Ok(Opcode::Load),
            3 => Ok(Opcode::Store),
            4 => Ok(Opcode::Add),
            5 => Ok(Opcode::Div),
            6 => Ok(Opcode::Mov),
            7 => Ok(Opcode::Mul),
            8 => Ok(Opcode::Sub),
            _ => Err(VmError::InvalidOpcode(value))
        }
    }
}

impl TryFrom<&u8> for Opcode {
    type Error =  VmError;

    fn try_from(value: &u8) -> Result<Self, Self::Error> {
        Opcode::try_from(*value)
    }
}
