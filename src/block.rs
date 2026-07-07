pub struct Block {
    code: Vec<u8>,
    line: Vec<u32>,
}

impl Block {
    pub fn new() -> Block {
        Block {
            code: vec![],
            line: vec![]
        }
    }

    pub fn write_byte(&mut self, byte: u8, line: u32) {
        self.code.push(byte);
        self.line.push(line)
    }

    pub fn get_byte(&self, index: usize) -> Option<&u8> {
        self.code.get(index)
    }

    pub fn get_bytes(&self, index: usize, length: usize) -> Option<&[u8]>{
        self.code.get(index..index+length)
    }
}
