use crate::vm::VmError;
use std::fmt::Display;

#[derive(Debug)]
pub enum Opcode {
    Return,
    Immi,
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
            0 => Ok(Opcode::Return),
            1 => Ok(Opcode::Immi),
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

impl Display for Opcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let msg = match self {
            Opcode::Return => "Opcode::Return",
            Opcode::Immi => "Opcode::Immi",
            Opcode::Load => "Opcode::Load",
            Opcode::Store => "Opcode::Store",
            Opcode::Add => "Opcode::Add",
            Opcode::Div => "Opcode::Div",
            Opcode::Mov => "Opcode::Mov",
            Opcode::Mul => "Opcode::Mul",
            Opcode::Sub => "Opcode::Sub",
        };

        write!(f, "{}", msg)
    }
}
