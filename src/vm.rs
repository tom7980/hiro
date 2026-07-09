use std::fmt::Display;

use crate::opcode::{self, Opcode};
use crate::value::Value;
use crate::block::Block;

#[derive(Debug)]
pub enum VmError {
    InvalidOpcode(u8),
    InvalidPC(usize, &'static str),
    InvalidStackAddr(usize, Opcode),
    InvalidType(Opcode, Value, Value),
}

impl Display for VmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let msg = match self {
            Self::InvalidOpcode(code) => format!("Invalid opcode in Vm: {}", code),
            Self::InvalidPC(pc, reason) => format!("Invalid PC [{}] - {}", pc, reason),
            Self::InvalidStackAddr(index, op) => format!("Invalid stack index [{}] - Opcode: {}", index, op),
            Self::InvalidType(op, val_a, val_b) => format!("Invalid types in opcode {} - lhs {} - rhs {}", op, val_a, val_b),
        };

        write!(f, "Runtime Error: {}", msg)
    }
}

pub struct Vm {
    block: Block,
    pc: usize,
    stack: [Value; 256]
}

impl Vm {
    pub fn new(block: Block) -> Vm {
        Vm {
            block,
            pc: 0,
            stack: [Value::HInt(0); 256]
        }
    }

    pub fn print_registers(&self) {
        for (i, value) in self.stack.iter().enumerate() {
            println!("Slot {} - {}", i, value);
        }
    }

    fn get_op(&mut self) -> Result<Opcode, VmError> {
        let opcode = self.block
            .get_byte(self.pc)
            .ok_or(VmError::InvalidPC(self.pc, "pc out of range"))
            .map(|byte| byte.try_into()).flatten();
            
        self.pc += 1;

        opcode
    }

    fn get_reg_index(&mut self) -> Result<usize, VmError> {
        let index = self.block
            .get_byte(self.pc)
            .ok_or(VmError::InvalidPC(self.pc, "block pc out of range getting reg index"))
            .map(|byte| *byte as usize);

        self.pc += 1;

        index
    }

    fn get_int_imm(&mut self) -> Result<u64, VmError> {
        let value = self.block
            .get_bytes(self.pc, 3)
            .ok_or(VmError::InvalidPC(self.pc, "couldn't retrieve 3 bytes from code block for integer immediate"))
            .map(|bytes| {
                let mut buf: [u8; 8] = [0; 8];
                buf[..3].clone_from_slice(bytes);
                Ok(u64::from_le_bytes(buf))
            }).flatten();

        self.pc += 3;
        
        value
    }

    pub fn interpret(&mut self) -> Result<Value, VmError> {
        while let Ok(code) = self.get_op() {
            match code {
                Opcode::Return => {
                    let reg_a = self.get_reg_index()?;

                    let val_a = self.stack.get(reg_a).ok_or(VmError::InvalidStackAddr(reg_a, Opcode::Return))?;

                    self.stack[reg_a] = *val_a;
                },
                Opcode::Add => {
                    let reg_a = self.get_reg_index()?;
                    let reg_b = self.get_reg_index()?;
                    let reg_c = self.get_reg_index()?;

                    let val_a = self.stack.get(reg_a).ok_or(VmError::InvalidStackAddr(reg_a, Opcode::Add))?;
                    let val_b = self.stack.get(reg_b).ok_or(VmError::InvalidStackAddr(reg_b, Opcode::Add))?;

                    let val_c = match (val_a, val_b) {
                        (Value::HInt(x), Value::HInt(y)) => Value::HInt(x + y),
                        (Value::HFloat(x), Value::HFloat(y)) => Value::HFloat(x + y),
                        _ => return Err(VmError::InvalidType(Opcode::Add, *val_a, *val_b)),
                    };

                    self.stack[reg_c] = val_c                    
                }
                Opcode::Div => {
                    let reg_a = self.get_reg_index()?;
                    let reg_b = self.get_reg_index()?;
                    let reg_c = self.get_reg_index()?;

                    let val_a = self.stack.get(reg_a).ok_or(VmError::InvalidStackAddr(reg_a, Opcode::Div))?;
                    let val_b = self.stack.get(reg_b).ok_or(VmError::InvalidStackAddr(reg_b, Opcode::Div))?;

                    let val_c = match (val_a, val_b) {
                        (Value::HInt(x), Value::HInt(y)) => Value::HInt(x / y),
                        (Value::HFloat(x), Value::HFloat(y)) => Value::HFloat(x / y),
                        _ => return Err(VmError::InvalidType(Opcode::Add, *val_a, *val_b)),
                    };

                    self.stack[reg_c] = val_c                    
                },
                Opcode::Mov => {
                    let reg_a = self.get_reg_index()?;
                    let reg_b = self.get_reg_index()?;

                    self.stack.swap(reg_a, reg_b);
                },
                Opcode::Mul => {
                    let reg_a = self.get_reg_index()?;
                    let reg_b = self.get_reg_index()?;
                    let reg_c = self.get_reg_index()?;

                    let val_a = self.stack.get(reg_a).ok_or(VmError::InvalidStackAddr(reg_a, Opcode::Mul))?;
                    let val_b = self.stack.get(reg_b).ok_or(VmError::InvalidStackAddr(reg_b, Opcode::Mul))?;

                    let val_c = match (val_a, val_b) {
                        (Value::HInt(x), Value::HInt(y)) => Value::HInt(x * y),
                        (Value::HFloat(x), Value::HFloat(y)) => Value::HFloat(x * y),
                        _ => return Err(VmError::InvalidType(Opcode::Add, *val_a, *val_b)),
                    };

                    self.stack[reg_c] = val_c                    
                },
                Opcode::Sub => {
                    let reg_a = self.get_reg_index()?;
                    let reg_b = self.get_reg_index()?;
                    let reg_c = self.get_reg_index()?;

                    let val_a = self.stack.get(reg_a).ok_or(VmError::InvalidStackAddr(reg_a, Opcode::Sub))?;
                    let val_b = self.stack.get(reg_b).ok_or(VmError::InvalidStackAddr(reg_b, Opcode::Sub))?;

                    let val_c = match (val_a, val_b) {
                        (Value::HInt(x), Value::HInt(y)) => Value::HInt(x - y),
                        (Value::HFloat(x), Value::HFloat(y)) => Value::HFloat(x - y),
                        _ => return Err(VmError::InvalidType(Opcode::Add, *val_a, *val_b)),
                    };

                    self.stack[reg_c] = val_c                    
                },
                Opcode::Immi => {
                    let reg_a = self.get_reg_index()?;

                    let imm = self.get_int_imm()?;

                    self.stack[reg_a] = Value::HInt(imm)
                },
                Opcode::Load => todo!(),
                Opcode::Store => todo!(),
            }
        }
        
        Ok(self.stack[0])
    }
}
