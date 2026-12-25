#[derive(Clone)]
pub struct TerminalVal {
    pub value: char,
    pub coord: (u32, u32), // col, row
    pub bg: Option<(u8, u8, u8)>
}

pub struct Buffer {
    pub buffer: Vec<TerminalVal>
}

impl Buffer {
    pub fn new() -> Self {
        Self {
            buffer: vec!()
        }
    }

    pub fn append(&mut self, value: char, coord: (u32, u32), bg: Option<(u8, u8, u8)>) {
        let term_val = TerminalVal {
            value: value,
            coord: coord,
            bg: bg
        };
        self.buffer.push(term_val);
    }

    pub fn clear(&mut self) {
        self.buffer = vec!();
    }
}
