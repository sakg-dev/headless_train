use crate::{ data, buffer, map };
use std::collections::HashMap;

pub fn transform_data_to_buffer(zoom: u32, data: &data::Data, data_pin_buffer: &mut buffer::Buffer, center_tile_pos: (f32, f32), pixel_scale: f32, width: u16, height: u16, row: u16, col: u16) {
    let half_width = width as f32 / 2.0;
    let half_height = width as f32 / 2.0;
    let pixel_to_col_ratio = col as f32 / width as f32;
    let pixel_to_row_ratio = row as f32 / height as f32;

    let mut visible_data_pins:HashMap<(u32, u32), Vec<String>> = HashMap::new(); // term_pos, normalized_ids

    for train_data in &data.trains {
        let data::Train{ lat, lng, id, .. } = train_data;
        if lat.is_some() && lng.is_some() {
            // Js cnvrt lat/lng to the coord
            let pin_tile_pos = map::ll_to_tile_pos(zoom, lat.unwrap(), lng.unwrap());
            let (p_tile_pos_x, p_tile_pos_y) = pin_tile_pos;
            let (c_tile_pos_x, c_tile_pos_y) = center_tile_pos;

            let relative_pos_x = (p_tile_pos_x - c_tile_pos_x) * pixel_scale;
            let relative_pos_y = (p_tile_pos_y - c_tile_pos_y) * pixel_scale;
            //dbg!((-5.0_f32).abs());

            if relative_pos_x.abs() < half_width && relative_pos_y.abs() < half_height {
                // let term_pos = (1, 1);
                let term_pos_x = ((relative_pos_x + half_width  as f32) * pixel_to_col_ratio) as u32;
                let term_pos_y = ((relative_pos_y + half_height as f32) * pixel_to_row_ratio) as u32;
                let term_pos = (term_pos_x, term_pos_y);
                let normalized_ids = visible_data_pins.entry(term_pos).or_insert(vec!());
                normalized_ids.push(train_data.id.to_string());
            }
            // (11, 5)
        } else {
            // TODO: Use given location to calculate
        };
    }

    for (term_pos, normalized_ids) in visible_data_pins {
        // choosing last one but change LATER_TODO
        data_pin_buffer.append('●', term_pos);
    }
}
