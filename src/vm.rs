use std::fmt::Display;

use crate::opcode::Opcode;
use crate::value::Value;
use crate::block::Block;

#[derive(Debug)]
pub enum VmError {
    InvalidOpcode(u8),
    InvalidPC(usize, &'static str)
}

impl Display for VmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let msg = match self {
            Self::InvalidOpcode(code) => format!("Invalid opcode in Vm: {}", code),
            Self::InvalidPC(pc, reason) => format!("Invalid PC [{}] - {}", pc, reason)
        };

        write!(f, "Runtime Error: {}", msg)
    }
}

pub struct Vm {
    block: Block,
    index: usize,
    reg: [Value; 32],
    stack: Vec<Value>
}

impl Vm {
    pub fn new(block: Block) -> Vm {
        Vm {
            block,
            index: 0,
            reg: [Value::HInt(0); 32],
            stack: Vec::new()
        }
    }

    fn get_op(&mut self) -> Result<Opcode, VmError> {
        let opcode = self.block
            .get_byte(self.index)
            .ok_or(VmError::InvalidPC(self.index, "index out of range"))
            .unwrap().try_into();
            
        self.index += 1;

        opcode
    }

    pub fn interpret(&mut self) -> Result<Value, VmError> {
        while let Ok(code) = self.get_op() {
            match code {
                Opcode::Nop => continue
                Opcode::Add => 
                Opcode::Imm => todo!(),
                Opcode::Load => todo!(),
                Opcode::Store => todo!(),
                Opcode::Div => todo!(),
                Opcode::Mov => todo!(),
                Opcode::Mul => todo!(),
                Opcode::Sub => todo!(),
            }
        }
    }
}
