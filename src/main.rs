mod frontend;
mod backend;
mod buffer;
mod map;
mod data;
mod braille;
mod pins;
mod config; use config::*;

fn render(map: &map::Map, frontend: &mut frontend::Frontend, mut map_buffer: &mut buffer::Buffer, data: &data::Data, mut data_pin_buffer: &mut buffer::Buffer, pins: &mut pins::Pins) -> Result<(), Box<dyn std::error::Error>> {
    let center_tile_pos = map::ll_to_tile_pos(map.zoom, map.lat, map.lon);
    let visible_tile_positions = map.get_visible_tile_positions(center_tile_pos, frontend.width as f32, frontend.height as f32);
    let dl_dir = backend::download_visible_tile_files(&visible_tile_positions, map.zoom, SOURCE, DOWNLOAD_TIMEOUT, PARALLEL_DOWNLOAD_LIMIT);

    let visible_tiles = map.read_visible_tile_files(dl_dir, visible_tile_positions);
    map.transform_visible_tiles_to_buffer(visible_tiles, center_tile_pos, &mut map_buffer, TILE_EXTENT as f32, frontend.width, frontend.height, frontend.rows, frontend.columns);

    pins.transform_data_to_buffer(map.zoom, data, &mut data_pin_buffer, center_tile_pos, PIXEL_SCALE as f32, frontend.width, frontend.height, frontend.rows, frontend.columns);

    frontend.clear();

    frontend.render_buffer(map_buffer.buffer.clone());
    frontend.render_buffer(data_pin_buffer.buffer.clone());

    frontend.flush();

    let _ = &map_buffer.clear();
    let _ = &data_pin_buffer.clear();

    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut frontend = frontend::Frontend::new();
    frontend.init();
    let mut map = map::Map::new(INITIAL_ZOOM, INITIAL_LAT, INITIAL_LON, PIXEL_SCALE as f32);

    let data = backend::get_req(format!("{TRAIN_SOURCE}/api/live/realtime?source=all"));
    let data = data::parse_data(data);

    let mut pins = pins::Pins::new();

    let mut map_buffer  = buffer::Buffer::new();
    let mut data_pin_buffer = buffer::Buffer::new();

    render(&map, &mut frontend, &mut map_buffer, &data, &mut data_pin_buffer, &mut pins)?; // first render

    loop {
        let action = frontend.on_event(MAX_ZOOM, &map, &pins);
        match action {
            frontend::Action::Change(change) => {
                if let frontend::Change::Mouse(m_change) = change {
                    match m_change {
                        frontend::MouseChange::Coord(coord) => { map.lat = coord.0; map.lon = coord.1 },
                        frontend::MouseChange::Zoom(zoom)   => { if zoom <= MAX_ZOOM { map.zoom = zoom }} // else max zoom reached
                    }
                    frontend.recalculate_window_size();
                    render(&map, &mut frontend, &mut map_buffer, &data, &mut data_pin_buffer, &mut pins)?;
                } else if let frontend::Change::Pin(p_change) = change {
                    if let frontend::PinChange::HoveredPin(hp_id) = p_change {
                        pins.hovered_pin_id = Some(hp_id);
                        render(&map, &mut frontend, &mut map_buffer, &data, &mut data_pin_buffer, &mut pins);
                    }
                }
            },
            frontend::Action::Quit => break,
            frontend::Action::None => ()
        }
    }
    frontend.close();
    Ok(())
}
