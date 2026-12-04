use crate::config::{MAX_LINE_COORD_NEGATIVE, MAX_LINE_COORD};
pub struct TerminalVal {
    pub value: char,
    pub coord: (u32, u32) // col, row
}

pub struct BrailleBuffer {
    pub buffer: Vec<TerminalVal>
}

impl BrailleBuffer {
    pub fn new() -> Self {
        Self {
            buffer: vec!()
        }
    }

    fn merge_symbol(&self, prev: char, current: char) -> Option<char> {
        // LATER_TODO: so much manual stuff
        match prev {
            '⠒' => match current {
                '⠘' => Some('⠚'),
                _ => None
            },
            '⠘' => match current {
                '⠒' => Some('⠚'),
                _ => None
            },
            _ => None
        }
    }

    fn append_or_merge_symbol(&mut self, symbol_to_add: char, coord: (u32, u32)) -> char {
        match self.buffer.iter().find(|term_val| term_val.coord==coord) {
            Some(term_val) => {
                let idx = self.buffer.iter().position(|v|v.coord==coord).unwrap();

                let symbol = if let Some(merged_symbol) = self.merge_symbol(term_val.value, symbol_to_add) {
                    merged_symbol
                } else {
                    symbol_to_add
                };

                self.buffer.remove(idx);
                symbol
            }
            None => symbol_to_add
        }
    }

    pub fn append(&mut self, braille_symbol: (char, char), line_start: (u32, u32), line_end: (u32, u32)) {
        let start_symbol = self.append_or_merge_symbol(braille_symbol.0, line_start);
        let end_symbol = self.append_or_merge_symbol(braille_symbol.1, line_end);

        let start_terminal_val = TerminalVal {
            value: start_symbol,
            coord: line_start
        };
        let end_terminal_val = TerminalVal {
            value: end_symbol,
            coord: line_end 
        };

        self.buffer.push(start_terminal_val);
        self.buffer.push(end_terminal_val);
    }
}

pub fn choose_braille_symbol(line_vector:(i32, i32)) -> (char, char) {
    match line_vector {
        (1..=MAX_LINE_COORD, 0)                                      => ('⠒', '⠒'),
        (MAX_LINE_COORD_NEGATIVE..=-1, 0)                            => ('⠒', '⠒'),
        (0, MAX_LINE_COORD_NEGATIVE..=-1)                            => ('⠘', '⠸'),
        (0, 1..MAX_LINE_COORD)                                       => ('⢠', '⠸'),
        (1..=MAX_LINE_COORD, 1..=MAX_LINE_COORD)                     => ('⢄', '⢁'),
        (1..MAX_LINE_COORD, MAX_LINE_COORD_NEGATIVE..=-1)            => ('⠊', '⡈'),
        (MAX_LINE_COORD_NEGATIVE..=-1, 1..MAX_LINE_COORD)             => ('⠊', '⡈'),
        (MAX_LINE_COORD_NEGATIVE..=-1, MAX_LINE_COORD_NEGATIVE..=-1) => ('⠑', '⢁'),
        _                                                            => ('✕', '✕')
    }
}

pub fn _braille_symbol_generator(visible_holes: Vec<u16>) {
    // 1    4
    // 2    5
    // 3    6
    // 7    8
    let mut utf_bytes:u16 = 0x2800 as u16;
    for visible_hole in visible_holes {
        utf_bytes += match visible_hole {
            1 => 0x1,
            2 => 0x2,
            3 => 0x4,
            4 => 0x8,
            5 => 0x10,
            6 => 0x20,
            7 => 0x40,
            8 => 0x80,
            _ => 0x0
        }
    }
    let symbol = String::from_utf16(&[utf_bytes]).unwrap();
    panic!("{symbol}"); // panic so that we can see this
}
