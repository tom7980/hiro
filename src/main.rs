use opcode::Opcode;

mod vm;
mod value;
mod block;
mod opcode;
mod scanner;

fn main() {
    let mut block = block::Block::new();

    block.write_byte(Opcode::Immi as u8, 0);
    block.write_byte(0, 0);
    block.write_byte(1, 0);
    block.write_byte(0, 0);
    block.write_byte(0, 0);

    block.write_byte(Opcode::Immi as u8, 1);
    block.write_byte(1, 1);
    block.write_byte(1, 1);
    block.write_byte(0, 1);
    block.write_byte(0, 1);

    block.write_byte(Opcode::Add as u8, 2);
    block.write_byte(0, 2);
    block.write_byte(1, 2);
    block.write_byte(2, 2);

    let mut vm = vm::Vm::new(block);

    let output = vm.interpret();

    vm.print_registers();

    println!("Output value: {}", output.unwrap());
}

