mod frontend;
mod backend;
mod buffer;
mod map;
mod config; use config::*;

fn render(&map: map::Map, &frontend: frontend::Frontend) -> Result<(), Box<dyn std::error::Error>> {
    let center_tile_pos = map.ll_to_tile_pos();
    let visible_tile_positions = map.get_visible_tile_positions(center_tile_pos, frontend.width, frontend.height);
    let dl_dir = backend::download_visible_tile_files(&visible_tile_positions, map.zoom, SOURCE);
    let braille_buffer = buffer::BrailleBuffer::new();

    map.transform_visible_tiles_to_buffer(&mut braille_buffer);
    frontend.render_buffer(braille_buffer.buffer);

    frontend.flush();

    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let frontend = frontend::Frontend::new();
    frontend.init();
    let map = map::Map::new(INITIAL_ZOOM, INITIAL_LAT, INITIAL_LON, PIXEL_SCALE as f32);

    render(&map)?; // first render

    loop {
        let changes_type = frontend.on_event(MAX_ZOOM, &map);
        match changes_type {
            frontend::ChangesType::Change(changes) => {
                if let Some(coord) = changes.coord {
                    map.lat = coord.0;
                    map.lon = coord.1;
                }
                if let Some(zoom) = changes.zoom {
                    map.zoom = zoom
                }

                // NOTE: here we haven't explicitely did resize event as that would take much
                // resource everytime, instead when other events happen, it recalculates
                frontend.recalculate_window_size();
                render(&map, &frontend)?;
            }
        }
    }

    Ok(())
}
