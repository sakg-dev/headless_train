use crate::config::{MAX_LINE_COORD_NEGATIVE, MAX_LINE_COORD};

pub fn merge_symbol(prev: char, current: char) -> Option<char> {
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

pub fn choose_braille_symbol(line_vector:(i32, i32)) -> (char, char) {
    match line_vector {
        (1..=MAX_LINE_COORD, 0)                                      => ('⠒', '⠒'),
        (MAX_LINE_COORD_NEGATIVE..=-1, 0)                            => ('⠒', '⠒'),
        (0, MAX_LINE_COORD_NEGATIVE..=-1)                            => ('⠘', '⠸'),
        (0, 1..MAX_LINE_COORD)                                       => ('⢠', '⠸'),
        (1..=MAX_LINE_COORD, 1..=MAX_LINE_COORD)                     => ('⢄', '⢁'),
        (1..MAX_LINE_COORD, MAX_LINE_COORD_NEGATIVE..=-1)            => ('⠊', '⡈'),
        (MAX_LINE_COORD_NEGATIVE..=-1, 1..MAX_LINE_COORD)            => ('⠊', '⡈'),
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
