use std::{
    io::{self, Stdout}
};
use crossterm::{
    event::{KeyCode, read, poll, Event},
    terminal,
    QueueableCommand,
    cursor,
    style
};

pub struct Frontend {
    pub width: u16,
    pub height: u16,
    pub columns: u16,
    pub rows: u16,
    pub stdout: Stdout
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
            stdout: stdout
        }
    }

    pub fn init() {
        terminal::enable_raw_mode().unwrap();
    }

    pub fn on_event(max_zoom, zoom, map) {
        loop {
            if poll(Duration::from_millis(100)).unwrap() {
                let mut changes = Changes {
                    coord: None,
                    zoom: None
                };

                let move_by = (max_zoom - zoom) as f32 / 5.0;

                match read().unwrap() {
                    Event::Key(event) => match event.code {
                        KeyCode::Up | KeyCode::Char('k') => changes.coord = Some((map.lat + move_by, map.lon)),
                        KeyCode::Down | KeyCode::Char('j') => changes.coord = Some((map.lat - move_by, map.lon)),
                        KeyCode::Left | KeyCode::Char('h') => changes.coord = Some((map.lat, map.lon - move_by)),
                        KeyCode::Right | KeyCode::Char('l') => changes.coord = Some((map.lat, map.lon + move_by)),
                        KeyCode::Char('a') => changes.zoom = Some(map.zoom + 1),
                        KeyCode::Char('z') => changes.zoom = Some(map.zoom - 1),
                        KeyCode::Char('q') => break,
                        _ => ()
                    }
                    _ => ()
                };

                if changes.coord.is_some() | changes.zoom.is_some() {
                    if let Some(coord) = changes.coord {
                        self.lat = coord.0;
                        self.lon = coord.1;
                    }
                    if let Some(zoom) = changes.zoom {
                        self.zoom = zoom
                    }

                    // NOTE: here we haven't explicitely did resize as that would take much
                    // resource everytime, instead when other events happen, it checks then
                    let WindowSize {width, height, rows, columns} = terminal::window_size().unwrap();

                    self.render(window_size, renderer, &stdout);

                    changes = Changes {
                        coord: None,
                        zoom: None
                    };
                }
            }
        }
    }

    pub fn close() {
        stdout.queue(cursor::MoveTo(0,0)).unwrap();
        stdout.flush().unwrap();
        stdout.queue(terminal::Clear(terminal::ClearType::All)).unwrap();
        terminal::disable_raw_mode().unwrap();
    }
}
