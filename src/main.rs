mod frontend;
mod backend;
mod buffer;
mod map;
mod data;
mod config; use config::*;

fn render(map: &map::Map, frontend: &mut frontend::Frontend) -> Result<(), Box<dyn std::error::Error>> {
    let center_tile_pos = map.ll_to_tile_pos();
    let visible_tile_positions = map.get_visible_tile_positions(center_tile_pos, frontend.width as f32, frontend.height as f32);
    let dl_dir = backend::download_visible_tile_files(&visible_tile_positions, map.zoom, SOURCE, DOWNLOAD_TIMEOUT, PARALLEL_DOWNLOAD_LIMIT);
    let mut braille_buffer = buffer::BrailleBuffer::new();

    let visible_tiles = map.read_visible_tile_files(dl_dir, visible_tile_positions);
    map.transform_visible_tiles_to_buffer(visible_tiles, center_tile_pos, &mut braille_buffer, TILE_EXTENT as f32, frontend.width, frontend.height, frontend.rows, frontend.columns);

    frontend.clear();
    frontend.render_buffer(braille_buffer.buffer);
    frontend.flush();

    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut frontend = frontend::Frontend::new();
    frontend.init();
    let mut map = map::Map::new(INITIAL_ZOOM, INITIAL_LAT, INITIAL_LON, PIXEL_SCALE as f32);

    let data= backend::get_req(format!("{TRAIN_SOURCE}/api/live/realtime?source=all"));
    let data = data::parse_data(data);

    render(&map, &mut frontend)?; // first render

    loop {
        let changes_type = frontend.on_event(MAX_ZOOM, &map);
        match changes_type {
            frontend::ChangesType::Change(changes) => {
                if let Some(coord) = changes.coord {
                    map.lat = coord.0;
                    map.lon = coord.1;
                }
                if let Some(zoom) = changes.zoom {
                    if zoom <= MAX_ZOOM {
                        map.zoom = zoom
                    }
                    // else max zoom reached
                }

                // NOTE: here we haven't explicitely did resize event as that would take much
                // resource everytime, instead when other events happen, it recalculates
                frontend.recalculate_window_size();
                render(&map, &mut frontend)?;
            },
            frontend::ChangesType::Quit => break,
            frontend::ChangesType::None => ()
        }
    }
    frontend.close();
    Ok(())
}
