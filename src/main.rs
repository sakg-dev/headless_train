mod frontend;
mod backend;
mod buffer;
mod map;
mod data;
mod braille;
mod pins;
mod panel;
mod config; use config::*;

fn render(map: &map::Map, frontend: &mut frontend::Frontend, mut map_buffer: &mut buffer::Buffer, mut data_pin_buffer: &mut buffer::Buffer, pins: &mut pins::Pins) -> Result<(), Box<dyn std::error::Error>> {
    let center_tile_pos = map::ll_to_tile_pos(map.zoom, map.lat, map.lon);
    let visible_tile_positions = map.get_visible_tile_positions(center_tile_pos, frontend.width as f32, frontend.height as f32);
    let dl_dir = backend::download_visible_tile_files(&visible_tile_positions, map.zoom, SOURCE, DOWNLOAD_TIMEOUT, PARALLEL_DOWNLOAD_LIMIT);

    let visible_tiles = map.read_visible_tile_files(dl_dir, visible_tile_positions);
    map.transform_visible_tiles_to_buffer(visible_tiles, center_tile_pos, &mut map_buffer, TILE_EXTENT as f32, frontend.width, frontend.height, frontend.rows, frontend.columns);

    pins.transform_data_to_buffer(map.zoom, &mut data_pin_buffer, center_tile_pos, PIXEL_SCALE as f32, frontend.width, frontend.height, frontend.rows, frontend.columns);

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

    let mut pins = pins::Pins::new(data);

    let mut panel:Option<panel::Panel> = None; // TODO: give a side progress bar and let go down when y overflows | keep width dynamic according to the max size of stuff put inside(can keep a min tho)

    let mut map_buffer      = buffer::Buffer::new();
    let mut data_pin_buffer = buffer::Buffer::new();

    let mut panel_buffer    = buffer::Buffer::new();

    render(&map, &mut frontend, &mut map_buffer, &mut data_pin_buffer, &mut pins)?; // first render

    loop {
        let action = frontend.on_event(MAX_ZOOM, &map, &pins);
        match action {
            frontend::Action::Change(change) => {
                match change {
                    frontend::Change::Map(m_change) => {
                        match m_change {
                            frontend::MapChange::Coord(coord) => { map.lat = coord.0; map.lon = coord.1 },
                            frontend::MapChange::Zoom(zoom)   => { if zoom <= MAX_ZOOM { map.zoom = zoom }} // else max zoom crossed
                        }
                        frontend.recalculate_window_size();
                        render(&map, &mut frontend, &mut map_buffer, &mut data_pin_buffer, &mut pins)?;
                    },
                    frontend::Change::Pin(p_change) => {
                        match p_change {
                            frontend::PinChange::HoveredPin(hp_id) => {
                                pins.hovered_pin_id = Some(hp_id);
                                render(&map, &mut frontend, &mut map_buffer, &mut data_pin_buffer, &mut pins)?;
                            },
                            frontend::PinChange::SelectedPin       => {
                                if let Some((_, normalized_pin_ids)) = pins.visible_data_pins.iter().find(|(_, ids)|ids.contains(&pins.hovered_pin_id.as_ref().unwrap())) {
                                    frontend.mode = 1;
                                    let pin_datas = pins.get_pin_data(normalized_pin_ids.to_vec());
                                    panel = Some(panel::Panel::PinList(panel::PinList::new(pin_datas, ((70, 0), (100, 100)), frontend.columns, frontend.rows)));
                                    if let panel::Panel::PinList(pin_list) = panel.as_mut().unwrap() {
                                        pin_list.transform_list_to_buffer(&mut panel_buffer);
                                        frontend.render_buffer(panel_buffer.buffer.clone());
                                        frontend.flush();
                                        panel_buffer.clear();
                                    }
                                }
                            }
                        }
                    },
                    frontend::Change::Panel(pnl_change) => {
                        match pnl_change {
                            frontend::PanelChange::Move(direction) => {
                                if panel.is_some() && let panel::Panel::PinList(pin_list) = panel.as_mut().unwrap() {
                                    pin_list.prev_hovered_pin_idx = pin_list.hovered_pin_idx;
                                    pin_list.hovered_pin_idx = match direction {
                                        frontend::PanelMove::Up   => {
                                            if pin_list.hovered_pin_idx == 0 {
                                                (pin_list.normalized_pin_datas.len() - 1) as u32
                                            } else {
                                                pin_list.hovered_pin_idx - 1
                                            }
                                        },
                                        frontend::PanelMove::Down => {
                                            if pin_list.hovered_pin_idx == (pin_list.normalized_pin_datas.len() - 1) as u32 {
                                                0
                                            } else {
                                                pin_list.hovered_pin_idx + 1
                                            }
                                        }
                                    };
                                    pin_list.transform_list_to_buffer(&mut panel_buffer);
                                }
                            },
                            frontend::PanelChange::SelectPin => {
                                let pin_data = if panel.is_some() && let panel::Panel::PinList(pin_list) = panel.as_ref().unwrap() {
                                    Some(pin_list.normalized_pin_datas[pin_list.hovered_pin_idx as usize].clone())
                                } else { None };
                                if let Some(pin_data) = pin_data {
                                    panel = Some(panel::Panel::PinView(panel::PinView::new(pin_data, ((70, 0), (100, 100)), frontend.columns, frontend.rows)));
                                    if let panel::Panel::PinView(pin_view) = panel.as_ref().unwrap() {
                                        pin_view.transform_data_to_buffer(&mut panel_buffer);
                                    }
                                }
                            },
                            frontend::PanelChange::Close => {
                                // LATER_TODO: if its PinView, we can kinda store the normalized pin id list then switch to PinList
                                frontend.mode = 0;
                                panel = None;
                                render(&map, &mut frontend, &mut map_buffer, &mut data_pin_buffer, &mut pins)?;
                            }
                        }
                        frontend.render_buffer(panel_buffer.buffer.clone());
                        frontend.flush();
                        panel_buffer.clear();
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
