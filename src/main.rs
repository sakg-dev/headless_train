mod frontend;
mod backend;
mod map;
mod config; use config::*;

fn render() -> Result<(), Box<dyn std::error::Error>> {
    let frontend = frontend::Frontend::new();
    frontend().init();
    frontend().on_event();

    let map = map::Map::new(INITIAL_ZOOM, INITIAL_LAT, INITIAL_LON, PIXEL_SCALE as f32);
    let center_tile_pos = map.ll_to_tile_pos();
    let visible_tile_positions = map.get_visible_tile_positions(&self, center_tile_pos, frontend.width, frontend.height);
    let dl_dir = backend::download_visible_tile_files(&visible_tile_positions, zoom: map.zoom, source: SOURCE);
    let braille_buffer = buffer::BrailleBuffer::new();

    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    render()?;
    Ok(())
}
