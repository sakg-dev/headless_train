use crate::config::*;
use crate::utils;
use crossterm::{
    event::{KeyCode, read, poll, Event},
    terminal,
    QueueableCommand,
    cursor,
    style
};

use downloader::{Download, downloader::Builder, Error as Dl_Error};
use std::{
    path::{Path, PathBuf},
    time::Duration,
    env,
    io::{self, Write, Stdout},
    thread,
};
use mvt_reader::{Reader, feature::{Feature}};
use geo_types::{geometry::{Line, Coord}};

fn _braille_symbol_generator(visible_holes: Vec<u16>) {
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
    println!("{symbol}");
    thread::sleep(Duration::from_secs(5));
}

struct Changes {
    coord: Option<(f32, f32)>, // lat, lon
    zoom: Option<u32>
}

pub fn init() {
    // _braille_symbol_generator(vec!(7, 4));
    let window_size = terminal::window_size().unwrap();
    let mut map = Map::new(INITIAL_ZOOM, INITIAL_LAT, INITIAL_LON);
    let terminal::WindowSize {height, width, rows, columns} = window_size;
    let renderer = Renderer::new(height, width, rows, columns);

    let mut stdout = io::stdout();
    terminal::enable_raw_mode().unwrap();

    map.final_render(window_size, renderer, &stdout); // first render

    map.on_change(&stdout);

    stdout.queue(cursor::MoveTo(0,0)).unwrap();
    stdout.flush().unwrap();
    stdout.queue(terminal::Clear(terminal::ClearType::All)).unwrap();
    terminal::disable_raw_mode().unwrap();
}

pub struct Map {
    pub zoom: u32,
    pub lat: f32,
    pub lon: f32,
}

#[derive(Debug)]
struct Tile {
    pos: TileGridPos,
    features: Vec<Feature>
}

#[derive(Debug)]
struct LineInTerminal {
    start: (u32, u32), // x_col, y_row
    end: (u32, u32)
}

#[derive(Debug)]
pub struct Paddings {
    pub x: f32,
    pub y: f32
}

#[derive(Debug)]
pub struct TileGridRelativePos {
    pub x: i32,
    pub y: i32
}

#[derive(Debug, PartialEq)]
pub struct TileGridPos {
    pub x: u32,
    pub y: u32
}

#[derive(Debug)]
pub struct TileGridAccuratePos { // Tile Grid Pos accurately -- with fraction
    pub x: f32,
    pub y: f32
}

impl Map {
    // We are supporting only base zooms not fractional zooms
    pub fn new(zoom: u32, lat: f32, lon: f32) -> Self {
        Self {
            zoom: zoom,
            lat: lat,
            lon: lon 
        }
    }

    pub fn on_change(&mut self, stdout: &Stdout) {
        loop {
            if poll(Duration::from_millis(100)).unwrap() {
                let mut changes = Changes {
                    coord: None,
                    zoom: None
                };
                let move_by = (MAX_ZOOM - self.zoom) as f32 / 5.0;
                match read().unwrap() {
                    Event::Key(event) => match event.code {
                        KeyCode::Up | KeyCode::Char('k') => changes.coord = Some((self.lat + move_by, self.lon)),
                        KeyCode::Down | KeyCode::Char('j') => changes.coord = Some((self.lat - move_by, self.lon)),
                        KeyCode::Left | KeyCode::Char('h') => changes.coord = Some((self.lat, self.lon - move_by)),
                        KeyCode::Right | KeyCode::Char('l') => changes.coord = Some((self.lat, self.lon + move_by)),
                        KeyCode::Char('a') => changes.zoom = Some(self.zoom + 1),
                        KeyCode::Char('z') => changes.zoom = Some(self.zoom - 1),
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
                    let window_size = terminal::window_size().unwrap();
                    let terminal::WindowSize {height, width, rows, columns} = window_size;
                    let renderer = Renderer::new(height, width, rows, columns);

                    self.final_render(window_size, renderer, &stdout);

                    changes = Changes {
                        coord: None,
                        zoom: None
                    };
                }
            }
        }
    }

    pub fn final_render(&self, window_size: terminal::WindowSize, renderer: Renderer, stdout: &Stdout) {
        let center_tile_pos = self.get_center_tile_pos();
        let visible_tile_positions = self.get_visible_tile_positions(&center_tile_pos, &window_size);
        let dl_dir = self.download_visible_tile_files(&visible_tile_positions);
        let visible_tiles = self.read_visible_tile_files(dl_dir, visible_tile_positions);
        let braille_buffer = BrailleBuffer::new();
        renderer.render_visible_tiles(visible_tiles, &center_tile_pos, braille_buffer, stdout);
    }

    fn get_center_tile_pos(&self) -> TileGridAccuratePos {
        utils::ll_to_tile_pos(self.lon, self.lat, self.zoom)
    }

    // based on center tile position and window size, finding out visible tiles
    pub fn get_visible_tile_positions(&self, center_tile_pos: &TileGridAccuratePos, window_size: &terminal::WindowSize) -> Vec<TileGridPos> {
        let pixel_scale = PIXEL_SCALE as f32;
        let half_window_width  = (window_size.width / 2) as f32;
        let half_window_height = (window_size.height / 2) as f32;

        // PIXEL_SCALE * padding_in_fraction = padding in pixels
        let l_padding = pixel_scale * (center_tile_pos.x - center_tile_pos.x.trunc());
        let t_padding = pixel_scale * (center_tile_pos.y - center_tile_pos.y.trunc());

        // leftover space in pixel when removed the center tile
        let top_l_space_in_pixel    = half_window_height - t_padding;
        let bottom_l_space_in_pixel = half_window_height - (pixel_scale - t_padding);
        let left_l_space_in_pixel   = half_window_width - l_padding;
        let right_l_space_in_pixel  = half_window_width - (pixel_scale - l_padding);

        // find how many tiles can fit in the leftover space
        let tiles_in_top    =  (top_l_space_in_pixel / pixel_scale).ceil();
        let tiles_in_bottom =  (bottom_l_space_in_pixel / pixel_scale).ceil();
        let tiles_in_left   =  (left_l_space_in_pixel / pixel_scale).ceil();
        let tiles_in_right  =  (right_l_space_in_pixel / pixel_scale).ceil();

        // find the {direction}-most tile aka min-{x|y} and max-{x|y}
        let last = 2_u32.pow(self.zoom)-1;
        let min_y = (center_tile_pos.y - tiles_in_top) as u32;
        let max_y = ((center_tile_pos.y + tiles_in_bottom) as u32).min(last);
        let min_x = (center_tile_pos.x - tiles_in_left) as u32;
        let max_x = ((center_tile_pos.x + tiles_in_right) as u32).min(last);

        // tiles inside min-max are visible tiles
        let mut visible_tile_positions: Vec<TileGridPos> = vec!();
        for y in min_y..(max_y + 1) {
            for x in min_x..(max_x + 1) {
                let visible_tile_position = TileGridPos {
                    x: x,
                    y: y
                };
                visible_tile_positions.push(visible_tile_position);
            }
        }
        visible_tile_positions
    }

    // download the visible tiles and return download directory
    fn download_visible_tile_files(&self, visible_tile_positions: &Vec<TileGridPos>) -> PathBuf {
        let key = env::var("MAPTILER_API_KEY").unwrap();
        let z = self.zoom;

        let mut visible_tile_files = vec!();
        for visible_tile_position in visible_tile_positions {
            let TileGridPos{x, y} = visible_tile_position;
            let url = format!("{SOURCE}/tiles/countries/{z}/{x}/{y}.pbf?key={key}");
            let file = Download::new(&url).file_name(Path::new(&format!("{x}-{y}.pbf")));
            visible_tile_files.push(file);
        }

        let dl_dir = utils::create_and_get_dl_dir(self.zoom);
        let mut dl = Builder::default()
            .connect_timeout(Duration::from_secs(DOWNLOAD_TIMEOUT))
            .download_folder(&dl_dir)
            .parallel_requests(PARALLEL_DOWNLOAD_LIMIT)
            .build().unwrap();

        let file_responses = dl.download(&visible_tile_files).unwrap();
        for file_res in file_responses {
            match file_res {
                Ok(_) => (),
                Err(e) => match e {
                    Dl_Error::Download(_d_s) => (), // eprintln!("!Alert: The tile file already exists: {}", d_s.file_name.into_string().unwrap()),
                    _ => panic!("Unable to download the tile file")
                }
            }
        }

        dl_dir
    }

    // reads all tile files in zoom dir, filter current tiles and output position and features of each
    fn read_visible_tile_files(&self, dl_dir: PathBuf, visible_tile_positions: Vec<TileGridPos>) -> Vec<Tile> {
        let all_tile_files = utils::files_in_dir(dl_dir).unwrap();
        // there might be tiles from prev download, bt we need current only
        let visible_tile_files = utils::filter_visible_tile_files(all_tile_files, visible_tile_positions); 

        let mut visible_tiles:Vec<Tile> = vec!();
        for visible_tile_file in visible_tile_files {
            let mut buf:Vec<u8> = vec!();
            utils::read_file(&mut buf, &visible_tile_file);

            let reader = Reader::new(buf).unwrap();
            let layer_names = reader.get_layer_names().unwrap();

            let administrative_idx = layer_names.iter().position(|l| l.as_str() == "administrative");

            if let Some(idx) = administrative_idx {
                let pos = utils::get_pos_from_file_path(&visible_tile_file);
                let features = reader.get_features(idx).unwrap();
                let visible_tile = Tile {
                    pos: pos,
                    features: features
                };
                visible_tiles.push(visible_tile);
            } else {
                // NO NEED TO PANIC, THIS IS JS OCEAN
                // println!("just ocean right: {:?}", visible_tile_file);
                // panic!("Administrative layer doesn't exist in file: {}", visible_tile_file.into_string().unwrap());
            }
        }
        visible_tiles
    }
}

pub struct Renderer {
    height : u16,
    width  : u16,
    rows   : u16,
    cols   : u16
}

impl Renderer {
    fn new(height: u16, width: u16, rows: u16, cols: u16) -> Self {
        Renderer {
            height : height,
            width  : width,
            rows   : rows,
            cols   : cols 
        }
    }

    fn calculate_stuff_on_each_visible_tile(&self, visible_tile_pos: &TileGridPos, non_acc_center_tile_pos: &TileGridPos, center_paddings: &Paddings, half_width: f32, half_height: f32, pixel_to_col_ratio: f32, pixel_to_row_ratio: f32) -> (i32, i32) {
        // top and left are negative | right and bottom are positive
        let relative_pos = TileGridRelativePos {
            x: (visible_tile_pos.x as i32) - (non_acc_center_tile_pos.x as i32),
            y: (visible_tile_pos.y as i32) - (non_acc_center_tile_pos.y as i32)
        };

        // total space between the center and that tile(with direction)
        let space_x = (relative_pos.x * PIXEL_SCALE as i32) as f32 - center_paddings.x;
        let space_y = (relative_pos.y * PIXEL_SCALE as i32) as f32 - center_paddings.y;

        let diff_x = half_width + space_x;
        let diff_y = half_height + space_y;

        // get top left position of the tile in row and col
        let left_pos = (diff_x * pixel_to_col_ratio) as i32;
        let top_pos = (diff_y * pixel_to_row_ratio) as i32;

        return (left_pos, top_pos)
    }

    fn polygon_line_internal_tile_coord_to_terminal_coord(&self, start: Coord<f32>, end: Coord<f32>, extent_to_pixel_ratio: f32, pixel_to_col_ratio: f32, pixel_to_row_ratio: f32) -> LineInTerminal {
        // in one polygon the start of a line is end of prev and the start
        // of first line will be end of last line forming a closed loop
        // BUT it can be false later as we doing some filter..
        let start_x_pixel = start.x*extent_to_pixel_ratio;
        let start_y_pixel = start.y*extent_to_pixel_ratio;
        let end_x_pixel = end.x*extent_to_pixel_ratio;
        let end_y_pixel = end.y*extent_to_pixel_ratio;

        let start_x_col = (start_x_pixel*pixel_to_col_ratio) as u32;
        let start_y_row = (start_y_pixel*pixel_to_row_ratio) as u32;
        let end_x_col = (end_x_pixel*pixel_to_col_ratio) as u32;
        let end_y_row = (end_y_pixel*pixel_to_row_ratio) as u32;

        let line_struct = LineInTerminal {
            start: (start_x_col, start_y_row),
            end: (end_x_col, end_y_row),
        };
        line_struct
    }

    fn choose_braille_symbol(&self, line_vector:(i32, i32)) -> (char, char) {
        match line_vector {
            (1..=MAX_LINE_COORD, 0)                                      => ('⠒', '⠒'),
            (MAX_LINE_COORD_NEGATIVE..=-1, 0)                            => ('⠒', '⠒'),
            (0, MAX_LINE_COORD_NEGATIVE..=-1)                            => ('⠘', '⠸'),
            (0, 1..MAX_LINE_COORD)                                       => ('⢠', '⠸'),
            (1..=MAX_LINE_COORD, 1..=MAX_LINE_COORD)                     => ('⢄', '⢁'),
            (1..MAX_LINE_COORD, MAX_LINE_COORD_NEGATIVE..=-1)            => ('⠊', '⡈'),
            (MAX_LINE_COORD_NEGATIVE..=1, 1..MAX_LINE_COORD)             => ('⠊', '⡈'),
            (MAX_LINE_COORD_NEGATIVE..=-1, MAX_LINE_COORD_NEGATIVE..=-1) => ('⠑', '⢁'),
            _                                                            => ('✕', '✕')
        }
    }

    fn render_visible_tiles(&self, visible_tiles: Vec<Tile>, center_tile_pos: &TileGridAccuratePos, mut braille_buffer: BrailleBuffer, mut stdout: &Stdout) {
        stdout.queue(terminal::Clear(terminal::ClearType::All)).unwrap();

        let non_acc_center_tile_pos = TileGridPos {
            x: center_tile_pos.x as u32,
            y: center_tile_pos.y as u32
        };
        let half_width = (self.width / 2) as f32;
        let half_height = (self.height / 2) as f32;
        let tile_extent = TILE_EXTENT as f32;
        let pixel_scale = PIXEL_SCALE as f32;

        // ratios
        let extent_to_pixel_ratio = pixel_scale / tile_extent;
        let pixel_to_col_ratio = self.cols as f32/self.width as f32;
        let pixel_to_row_ratio = self.rows as f32/self.height as f32;

        // let visible_tiles = vec!(&visible_tiles[1]); // TEMP
        for visible_tile in visible_tiles {
            let Tile {pos, features} = visible_tile;
            let center_paddings = utils::get_paddings(center_tile_pos, PIXEL_SCALE);
            let (left_pos, top_pos) = self.calculate_stuff_on_each_visible_tile(&pos, &non_acc_center_tile_pos, &center_paddings, half_width, half_height, pixel_to_col_ratio, pixel_to_row_ratio);

            /* Things:
             * "extent" in TileJSON: smwhat like bound, in epsg:3857(meter), tells us total area it covers: 
             *                          [min_x, min_y, max_x, max_y]
             * "extent" in mvt: it means the internal coordinate system of the tile in which its
             * x and y divides itself in 4096 chunks, top left is 0,0 and bottom right is 4096, 4096
             */
            // let features = vec!(<Feature as Clone>::clone(&features[0]), <Feature as Clone>::clone(&features[1])); // TEMP
            for feature in features {
                match feature.geometry {
                    geo_types::Geometry::MultiPolygon(ref multi_polygon) => {
                        for polygon in multi_polygon.iter() {
                            let rings = polygon.clone().into_inner();
                            let exterior_ring = rings.0;
                            let interior_rings = rings.1;
                            if interior_rings.len() > 0 {
                                continue // LATER_TODO: handle it later
                            }

                            let mut lines = vec!();
                            for line in exterior_ring.lines() {
                                let Line {start, end} = line;
                                // Coords: 4160 - max, -64 - min
                                if ((start.x < 0.0) | (end.x > tile_extent)) | ((start.y < 0.0) | (end.y > tile_extent)) {
                                    continue // LATER_TODO: handle buffer thing later
                                }
                                let line_struct = self.polygon_line_internal_tile_coord_to_terminal_coord(start, end, extent_to_pixel_ratio, pixel_to_col_ratio, pixel_to_row_ratio);
                                lines.push(line_struct);
                            }

                            // filter
                            let lines = lines.iter().filter(|l|l.start!=l.end).collect::<Vec<_>>(); // start=end
                            let mut i = 0; // filter reverse lines([start,end], [end,start]<-- rmv 2nd)
                            let lines = lines.iter().filter(|l| { if i == 0 { i += 1; true } else { let prev_l = lines[i-1]; i += 1; !(prev_l.start == l.end && prev_l.end == l.start) }}).collect::<Vec<_>>(); // what if its 1+ unit reverse? LATER_TODO

                            if lines.len() == 0 { continue }

                            // LATER_TODO: we have 4 rows and 2 cols in one term block so we can have 2 in one block (vertically)
                            for line in lines {
                                let (start_x, start_y) = line.start;
                                let (end_x, end_y) = line.end;
                                let line_start = (start_x as i32 + left_pos, start_y as i32 + top_pos);
                                let line_end = (end_x as i32 + left_pos, end_y as i32 + top_pos);

                                // if line_start or line_end is negative so we eliminate it
                                // LATER_TODO: what if line start is negative but end is positive or vice versa?
                                if (line_start.0 > 0 && line_start.1 > 0) && (line_end.0 > 0 && line_end.1 > 0) {
                                    let line_vector = (end_x as i32 - start_x as i32, end_y as i32 - start_y as i32);
                                    let braille_symbol = self.choose_braille_symbol(line_vector); // (start_symbol, end_symbol)
                                    let line_start = (line_start.0 as u32, line_start.1 as u32);
                                    let line_end = (line_end.0 as u32, line_end.1 as u32);
                                    braille_buffer.append(braille_symbol, line_start, line_end);
                                }
                            }
                        }
                    },
                    _ => panic!("we can't handle it")
                }
            }
        }
        for term_val in braille_buffer.buffer {
            let TerminalVal {value, coord} = term_val;
            stdout
                .queue(cursor::MoveTo(coord.0 as u16, coord.1 as u16)).unwrap()
                .queue(style::Print(value)).unwrap();
        }
        stdout.flush().unwrap();
    }
}

#[derive(Debug, Clone)]
struct TerminalVal {
    value: char,
    coord: (u32, u32) // col, row
}

struct BrailleBuffer {
    buffer: Vec<TerminalVal>
}

impl BrailleBuffer {
    fn new() -> Self {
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

    fn append(&mut self, braille_symbol: (char, char), line_start: (u32, u32), line_end: (u32, u32)) {
        // here check if the position is already occupied if yes, trynna merge or else write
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
