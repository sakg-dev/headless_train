use std::{
    f32::consts::PI,
    path::PathBuf
};
use mvt_reader::{Reader, feature::{Feature, Value}};
use geo_types::{geometry::{Line, Coord}};
use crate::{backend, buffer, braille};

pub struct Map {
    pub zoom        : u32,
    pub lat         : f32,
    pub lon         : f32,
    pub pixel_scale : f32
}

pub struct Tile {
    pos: (u32, u32),
    features: Vec<Feature>
}

struct LineInTerminal {
    start: (u32, u32), // x_col, y_row
    end: (u32, u32)
}

impl Map {
    pub fn new(zoom: u32, lat: f32, lon: f32, pixel_scale: f32) -> Self {
        Self {
            zoom: zoom,
            lat: lat,
            lon: lon,
            pixel_scale: pixel_scale
        }
    }

    pub fn get_visible_tile_positions(&self, center_tile_pos: (f32, f32), width: f32, height: f32) -> Vec<(u32, u32)> {
        let half_window_width  = width / 2.0;
        let half_window_height = height / 2.0;
        let (center_tile_pos_x, center_tile_pos_y) = center_tile_pos;

        // pixel_scale * padding_in_fraction = padding in pixels
        let l_padding = self.pixel_scale * (center_tile_pos_x - center_tile_pos_x.trunc());
        let t_padding = self.pixel_scale * (center_tile_pos_y - center_tile_pos_y.trunc());

        // leftover space in pixel when removed the center tile
        let left_l_space_in_pixel   = half_window_width - l_padding;
        let right_l_space_in_pixel  = half_window_width - (self.pixel_scale - l_padding);
        let top_l_space_in_pixel    = half_window_height - t_padding;
        let bottom_l_space_in_pixel = half_window_height - (self.pixel_scale - t_padding);

        // find how many tiles can fit in the leftover space
        let tiles_in_left   =  (left_l_space_in_pixel / self.pixel_scale).ceil();
        let tiles_in_right  =  (right_l_space_in_pixel / self.pixel_scale).ceil();
        let tiles_in_top    =  (top_l_space_in_pixel / self.pixel_scale).ceil();
        let tiles_in_bottom =  (bottom_l_space_in_pixel / self.pixel_scale).ceil();

        // find the {direction}-most tile aka min-{x|y} and max-{x|y}
        let last = 2_u32.pow(self.zoom) - 1;
        let min_x = (center_tile_pos_x  - tiles_in_left) as u32;
        let max_x = ((center_tile_pos_x + tiles_in_right) as u32).min(last);
        let min_y = (center_tile_pos_y  - tiles_in_top) as u32;
        let max_y = ((center_tile_pos_y + tiles_in_bottom) as u32).min(last);

        // tiles inside min-max are visible tiles
        let mut visible_tile_positions = vec!();
        for y in min_y..(max_y + 1) {
            for x in min_x..(max_x + 1) {
                let visible_tile_position = (x, y);
                visible_tile_positions.push(visible_tile_position);
            }
        }
        visible_tile_positions
    }

    pub fn get_pos_from_file_path(&self, file_path: &PathBuf) -> (u32, u32) {
        let pos_vec = file_path.file_prefix()
            .unwrap().to_str()
            .unwrap().split("-")
            .map(|s| s.parse::<u32>()
            .unwrap()).collect::<Vec<u32>>();

        (pos_vec[0], pos_vec[1])
    }

    pub fn read_visible_tile_files(&self, dl_dir: PathBuf, visible_tile_positions: Vec<(u32, u32)>) -> Vec<Tile> {
        let all_tile_files = backend::files_in_dir(dl_dir).unwrap();
        let visible_tile_files = all_tile_files.into_iter().filter(|f| {
            let pos = self.get_pos_from_file_path(&f);
            visible_tile_positions.contains(&pos)
        }).collect::<Vec<PathBuf>>();

        let mut visible_tiles:Vec<Tile> = vec!();
        for visible_tile_file in visible_tile_files {
            let mut buf:Vec<u8> = vec!();
            backend::read_file(&mut buf, &visible_tile_file);

            let reader = Reader::new(buf).unwrap();
            let layer_names = reader.get_layer_names().unwrap();

            let administrative_idx = layer_names.iter().position(|l| l.as_str() == "administrative");

            if let Some(idx) = administrative_idx {
                let pos = self.get_pos_from_file_path(&visible_tile_file);
                let features = reader.get_features(idx).unwrap();
                let visible_tile = Tile {
                    pos: pos,
                    features: features
                };
                visible_tiles.push(visible_tile);
            } else {
                // its ocean
            }
        }
        visible_tiles
    }

    fn calculate_stuff_on_each_visible_tile(&self, visible_tile_pos:(u32, u32), non_acc_center_tile_pos:(u32, u32), center_paddings:(f32, f32), half_width: f32, half_height: f32, pixel_to_col_ratio: f32, pixel_to_row_ratio: f32) -> (i32, i32) {
        // top and left are negative | right and bottom are positive
        let relative_pos = (
            (visible_tile_pos.0 as i32) - (non_acc_center_tile_pos.0 as i32),
            (visible_tile_pos.1 as i32) - (non_acc_center_tile_pos.1 as i32)
        );

        // total space between the center and that tile(with direction)
        let space_x = (relative_pos.0 * self.pixel_scale as i32) as f32 - center_paddings.0;
        let space_y = (relative_pos.1 * self.pixel_scale as i32) as f32 - center_paddings.1;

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

    pub fn transform_visible_tiles_to_buffer(&self, visible_tiles: Vec<Tile>, center_tile_pos: (f32, f32), map_buffer: &mut buffer::Buffer, tile_extent: f32, width:u16, height:u16, rows:u16, cols:u16) {
        let non_acc_center_tile_pos = (
            center_tile_pos.0 as u32,
            center_tile_pos.1 as u32
        );
        let half_width = (width / 2) as f32;
        let half_height = (height / 2) as f32;
        let pixel_scale = self.pixel_scale as f32;

        // ratios
        let extent_to_pixel_ratio = pixel_scale / tile_extent;
        let pixel_to_col_ratio = cols as f32/width as f32;
        let pixel_to_row_ratio = rows as f32/height as f32;

        // let visible_tiles = vec!(&visible_tiles[1]); // TEMP
        for visible_tile in visible_tiles {
            let Tile {pos, features} = visible_tile;

            let center_paddings = (
                self.pixel_scale * (center_tile_pos.0 - center_tile_pos.0.trunc()),
                self.pixel_scale * (center_tile_pos.1 - center_tile_pos.1.trunc())
            );

            let (left_pos, top_pos) = self.calculate_stuff_on_each_visible_tile(pos, non_acc_center_tile_pos, center_paddings, half_width, half_height, pixel_to_col_ratio, pixel_to_row_ratio);

            /* Things:
             * "extent" in TileJSON: smwhat like bound, in epsg:3857(meter), tells us total area it covers: 
             *                          [min_x, min_y, max_x, max_y]
             * "extent" in mvt: it means the internal coordinate system of the tile in which its
             * x and y divides itself in 4096 chunks, top left is 0,0 and bottom right is 4096, 4096
             */
            // let features = vec!(<Feature as Clone>::clone(&features[0]), <Feature as Clone>::clone(&features[1])); // TEMP
            for feature in features {
                if let Value::UInt(lvl) = &feature.properties.unwrap()["level"] {
                    if *lvl == 0 || *lvl == 1 {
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
                                            let braille_symbol = braille::choose_braille_symbol(line_vector); // (start_symbol, end_symbol)
                                            let line_start = (line_start.0 as u32, line_start.1 as u32);
                                            let line_end = (line_end.0 as u32, line_end.1 as u32);

                                            let start_symbol = self.append_or_merge_symbol(map_buffer, braille_symbol.0, line_start);
                                            let end_symbol   = self.append_or_merge_symbol(map_buffer, braille_symbol.1, line_end);
                                            map_buffer.append(start_symbol, line_start, None);
                                            map_buffer.append(end_symbol, line_end, None);
                                        }
                                    }
                                }
                            },
                            _ => panic!("we can't handle it")
                        }
                    }
                }
            }
        }
    }

    pub fn append_or_merge_symbol(&self, map_buffer: &mut buffer::Buffer, symbol_to_add: char, coord: (u32, u32)) -> char {
        match map_buffer.buffer.iter().find(|term_val| term_val.coord==coord) {
            Some(term_val) => {
                let idx = map_buffer.buffer.iter().position(|v|v.coord==coord).unwrap();

                let symbol = if let Some(merged_symbol) = braille::merge_symbol(term_val.value, symbol_to_add) {
                    merged_symbol
                } else {
                    symbol_to_add
                };

                map_buffer.buffer.remove(idx);
                symbol
            }
            None => symbol_to_add
        }
    }
}

pub fn ll_to_tile_pos(zoom: u32, lat: f32, lon: f32) -> (f32, f32) {
    let lat_rad = lat.to_radians();
    let n = 2_u32.pow(zoom) as f32; // n*n is number of tiles
    let x_tile = n * ((lon + 180.0) / 360.0);
    let y_tile = n * (1.0 - ((lat_rad.tan() + (1.0/lat_rad.cos())).ln() / PI)) / 2.0;

    (x_tile, y_tile)
}
