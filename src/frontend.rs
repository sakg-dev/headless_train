use std::{
    io::{self, Stdout, Write},
    time::Duration
};
use crossterm::{
    event::{KeyCode, read, poll, Event},
    terminal::{self, WindowSize},
    QueueableCommand,
    cursor,
    style::{self, Stylize}
};
use crate::{map, buffer, pins};

pub struct Frontend {
    pub width: u16,
    pub height: u16,
    pub columns: u16,
    pub rows: u16,
    pub stdout: Stdout,
    pub mode: u32
}

pub enum Action {
    Change(Change),
    Quit,
    None
}
pub enum Change {
    Map(MapChange),
    Pin(PinChange),
    Panel(PanelChange)
}

pub enum MapChange {
    Coord((f32, f32)),
    Zoom(u32)
}

pub enum PinChange {
    HoveredPin(String),
    SelectedPin
}

pub enum PanelChange {
    Move(PanelMove),
    SelectPin,
    Close
}

pub enum PanelMove {
    Up,
    Down
}

impl Frontend {
    pub fn new() -> Self {
        let WindowSize {width, height, rows, columns} = terminal::window_size().unwrap();
        let stdout = io::stdout();
        Frontend {
            width: width,
            height: height,
            columns: columns,
            rows: rows,
            stdout: stdout,
            mode: 0
        }
    }

    pub fn init(&mut self) {
        terminal::enable_raw_mode().unwrap();
        self.stdout.queue(cursor::Hide).unwrap();
        self.flush();
    }

    pub fn on_event(&self, max_zoom: u32, map: &map::Map, pins: &pins::Pins) -> Action {
        let move_by = ((max_zoom + 1) - map.zoom) as f32 / 5.0;
        match poll(Duration::from_millis(100)) {
            Ok(_) => match self.mode {
                0 => match read().unwrap() {
                    Event::Key(event) => match event.code {
                        KeyCode::Up    | KeyCode::Char('k') => Action::Change(Change::Map(MapChange::Coord((map.lat + move_by, map.lon)))),
                        KeyCode::Down  | KeyCode::Char('j') => Action::Change(Change::Map(MapChange::Coord((map.lat - move_by, map.lon)))),
                        KeyCode::Left  | KeyCode::Char('h') => Action::Change(Change::Map(MapChange::Coord((map.lat, map.lon - move_by)))),
                        KeyCode::Right | KeyCode::Char('l') => Action::Change(Change::Map(MapChange::Coord((map.lat, map.lon + move_by)))),
                        KeyCode::Char('a')                  => Action::Change(Change::Map(MapChange::Zoom(map.zoom + 1))),
                        KeyCode::Char('z')                  => Action::Change(Change::Map(MapChange::Zoom(map.zoom - 1))),

                        KeyCode::Tab   => Action::Change(Change::Pin(PinChange::HoveredPin(pins.increament_hovered_pin_id()))),
                        KeyCode::Enter => if pins.hovered_pin_id.is_some() { 
                            // val not needed as pin knows it through hovered_pin_id
                            Action::Change(Change::Pin(PinChange::SelectedPin)) 
                        } else { Action::None },

                        KeyCode::Char('q') => Action::Quit,
                        _ => Action::None
                    },
                    _ => Action::None
                },
                1 => match read().unwrap() {
                    Event::Key(event) => match event.code {
                        KeyCode::Up    | KeyCode::Char('k') => Action::Change(Change::Panel(PanelChange::Move(PanelMove::Up))),
                        KeyCode::Down  | KeyCode::Char('j') => Action::Change(Change::Panel(PanelChange::Move(PanelMove::Down))),

                        KeyCode::Enter => Action::Change(Change::Panel(PanelChange::SelectPin)),
                        KeyCode::Esc   => Action::Change(Change::Panel(PanelChange::Close)),

                        KeyCode::Char('q') => Action::Quit,

                        _ => Action::None
                    },
                    _ => Action::None
                },
                _ => Action::None
            }
            _ => Action::None
        }
    }

    pub fn recalculate_window_size(&mut self) {
        let WindowSize {width, height, rows, columns} = terminal::window_size().unwrap();
        self.width = width;
        self.height = height;
        self.rows = rows;
        self.columns = columns;
    }

    pub fn render_buffer(&mut self, buffer: Vec<buffer::TerminalVal>) {
        for term_val in buffer {
            let (x, y) = term_val.coord;
            self.stdout.queue(cursor::MoveTo(x as u16, y as u16)).unwrap();

            if let Some(rgb) = term_val.bg {
                let (r, g, b) = rgb;
                self.stdout.queue(style::PrintStyledContent(term_val.value.on(style::Color::Rgb{r:r, g:g, b:b}))).unwrap();
            } else {
                self.stdout.queue(style::Print(term_val.value)).unwrap();
            }
        }
    }

    pub fn clear(&mut self) {
        self.stdout.queue(terminal::Clear(terminal::ClearType::All)).unwrap();
    }

    pub fn flush(&mut self) {
        self.stdout.flush().unwrap();
    }

    pub fn close(&mut self) {
        self.stdout.queue(cursor::MoveTo(0,0)).unwrap();
        self.stdout.queue(cursor::Show).unwrap();
        self.stdout.flush().unwrap();
        self.stdout.queue(terminal::Clear(terminal::ClearType::All)).unwrap();
        terminal::disable_raw_mode().unwrap();
    }
}
