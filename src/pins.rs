use crate::{ data, buffer, map };
use std::collections::HashMap;

pub struct Pins {
    pub data: data::Data,
    pub hovered_pin_id: Option<String>,
    pub visible_data_pins: HashMap<(u32, u32), Vec<String>>, // term_pos, normalized_ids
    pub visible_normalized_lead_pins_id: Vec<String>
}

impl Pins {
    pub fn new(data: data::Data) -> Self {
        Pins {
            data: data,
            hovered_pin_id: None,
            visible_data_pins: HashMap::new(),
            visible_normalized_lead_pins_id: vec!()
        }
    }

    pub fn transform_data_to_buffer(&mut self, zoom: u32, data_pin_buffer: &mut buffer::Buffer, center_tile_pos: (f32, f32), pixel_scale: f32, width: u16, height: u16, row: u16, col: u16) {
        let half_width = width as f32 / 2.0;
        let half_height = height as f32 / 2.0;
        let pixel_to_col_ratio = col as f32 / width as f32;
        let pixel_to_row_ratio = row as f32 / height as f32;
    
        let mut visible_data_pins:HashMap<(u32, u32), Vec<String>> = HashMap::new();
    
        for train_data in &self.data.trains {
            let data::Train{ lat, lng, id, .. } = train_data;
            if lat.is_some() && lng.is_some() {
                // Js cnvrt lat/lng to the coord
                let pin_tile_pos = map::ll_to_tile_pos(zoom, lat.unwrap(), lng.unwrap());
                let (p_tile_pos_x, p_tile_pos_y) = pin_tile_pos;
                let (c_tile_pos_x, c_tile_pos_y) = center_tile_pos;
    
                let relative_pos_x = (p_tile_pos_x - c_tile_pos_x) * pixel_scale;
                let relative_pos_y = (p_tile_pos_y - c_tile_pos_y) * pixel_scale;
    
                if relative_pos_x.abs() < half_width && relative_pos_y.abs() < half_height {
                    let term_pos_x = ((relative_pos_x + half_width  as f32) * pixel_to_col_ratio) as u32;
                    let term_pos_y = ((relative_pos_y + half_height as f32) * pixel_to_row_ratio) as u32;
                    let term_pos = (term_pos_x, term_pos_y);

                    let normalized_ids = visible_data_pins.entry(term_pos).or_insert(vec!());
                    normalized_ids.push(id.to_string());
                }
            } else {
                // TODO: Use given location to calculate
            };
        }

        // dbg!(visible_data_pins);
        // panic!();

        let mut visible_normalized_lead_pins_id = vec!();
        for (term_pos, normalized_ids) in &visible_data_pins {
            // choosing last one but change LATER_TODO
            let lead_pin = normalized_ids[normalized_ids.len() - 1].clone();
            if Some(&lead_pin) == self.hovered_pin_id.as_ref() { data_pin_buffer.append('●', *term_pos, Some((255, 255, 0))); } else { data_pin_buffer.append('●', *term_pos, None); }
            visible_normalized_lead_pins_id.push(lead_pin);
        }

        self.visible_data_pins = visible_data_pins;
        // if self.visible_normalized_lead_pins_id.len() != 0 as usize {
        //     dbg!(&self.visible_normalized_lead_pins_id, visible_normalized_lead_pins_id);
        //     panic!();
        // }

        // it is shuffled everytime so if contents inside aren't changed so don't change it
        if !self.visible_normalized_lead_pins_id.iter().find(|nlp_id| visible_normalized_lead_pins_id.contains(nlp_id)).is_some() {
            self.visible_normalized_lead_pins_id = visible_normalized_lead_pins_id 
        }
    }

    pub fn increament_hovered_pin_id(&self) -> String {
        let hovered_pin_id_idx = if let Some(p_hovered_pin_id) = &self.hovered_pin_id {
            let prev_hovered_pid_idx = self.visible_normalized_lead_pins_id.iter().position(|n_l_id|n_l_id == p_hovered_pin_id).unwrap();
            if prev_hovered_pid_idx == self.visible_normalized_lead_pins_id.len() - 1 {
                0
            } else {
                prev_hovered_pid_idx + 1
            }
        } else {
            0
        };
        // if hovered_pin_id_idx != 0 { panic!("{}", hovered_pin_id_idx) }
        self.visible_normalized_lead_pins_id[hovered_pin_id_idx].clone()
    }

    pub fn get_pin_data(&self, ids: Vec<String>) -> Vec<data::Train> {
        let mut pin_datas = vec!();
        for id in ids {
            let data = self.data.trains.iter().find(|td|td.id==id).unwrap();
            pin_datas.push(data.clone());
        }
        pin_datas
    }
}
