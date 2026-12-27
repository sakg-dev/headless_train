use crate::{ buffer, data };

pub enum Panel {
    PinList(PinList),
    PinView(PinView)
}

pub struct PinList {
    pub normalized_pin_datas: Vec<data::Train>,
    pub bb: ((u32, u32), (u32, u32)), // (top_left, bottom_right)
    pub hovered_pin_idx: u32,
    pub prev_hovered_pin_idx: u32,
    pub list_start_pin_idx: u32
}

impl PinList {
    pub fn new(normalized_pin_datas: Vec<data::Train>, bb: ((u32, u32), (u32, u32)), columns: u16, rows: u16) -> Self {
        // bb is in %, cnvrt to rows and cols
        let bb = (
            (
                ((bb.0.0 as f32/100.0)*columns as f32) as u32,
                ((bb.0.1 as f32/100.0)*rows as f32) as u32
            ),
            (
                ((bb.1.0 as f32/100.0)*columns as f32) as u32,
                ((bb.1.1 as f32/100.0)*rows as f32) as u32
            ),
        );

        PinList {
            normalized_pin_datas: normalized_pin_datas,
            bb: bb,
            hovered_pin_idx: 0,
            prev_hovered_pin_idx: 1,
            list_start_pin_idx: 0
        }
    }

    pub fn transform_list_to_buffer(&mut self, mut panel_buffer: &mut buffer::Buffer) {
        let bb = self.bb;

        draw_border(bb, &mut panel_buffer);

        let space_taken_by_each_pin = 3;
        let total_space = bb.1.1 - bb.0.1 - 2;

        let last_pin_idx = self.normalized_pin_datas.len() as u32 - 1;
        let number_of_visible_pins = total_space/space_taken_by_each_pin;

        let non_overflowing_normalized_pin_datas = if self.normalized_pin_datas.len() as u32 * space_taken_by_each_pin <= total_space { // if not overflowing
            self.normalized_pin_datas.clone()
        } else {
            if self.hovered_pin_idx < number_of_visible_pins { // hovered_pin is under first visible list
                // if self.hovered_pin_idx == 0 && last_pin_idx
                if self.list_start_pin_idx != 0 && self.prev_hovered_pin_idx > self.hovered_pin_idx && self.list_start_pin_idx > self.hovered_pin_idx {
                    if self.hovered_pin_idx == 0 && self.prev_hovered_pin_idx == last_pin_idx {
                        self.list_start_pin_idx = 0;
                    } else {
                        self.list_start_pin_idx -= 1;
                    }
                }
            } else {
                let scroll_down = self.prev_hovered_pin_idx < self.hovered_pin_idx; // scroll down or else up
                if scroll_down && self.list_start_pin_idx + number_of_visible_pins <= self.hovered_pin_idx { // scroll down
                    if self.hovered_pin_idx == last_pin_idx && self.prev_hovered_pin_idx == 0 {
                        self.list_start_pin_idx = last_pin_idx - number_of_visible_pins + 1;
                    } else {
                        self.list_start_pin_idx += 1;
                    }
                } else if !scroll_down && self.list_start_pin_idx > self.hovered_pin_idx { // scroll up
                    self.list_start_pin_idx -= 1;
                }
            }

            self.normalized_pin_datas.iter().enumerate().filter(|(idx, _)| {
                let idx = *idx as u32;
                if idx <= (self.list_start_pin_idx + number_of_visible_pins) && idx >= self.list_start_pin_idx {
                    true
                } else { false }
            }).map(|(_, pin_data)| pin_data.clone()).collect::<Vec<_>>()
        };

        let mut line = 1;
        let mut col  = 1;
        for (idx, pin_data) in non_overflowing_normalized_pin_datas.iter().enumerate() {
            let data::Train { name, to, from, .. } = pin_data;
            let bg = if self.hovered_pin_idx == idx as u32 + self.list_start_pin_idx { Some((255, 255, 0)) } else { None };
            append_string(name.to_string(), &mut panel_buffer, &mut line, &mut col, bb, bg);
            append_string(format!("{from} {}> {to}", "-".repeat((bb.1.0 - bb.0.0 - 2 - from.len() as u32 - to.len() as u32 - 3) as usize)), &mut panel_buffer, &mut line, &mut col, bb, bg);
            append_string(format!("{}", "-".repeat((bb.1.0 - bb.0.0 - 2) as usize)), &mut panel_buffer, &mut line, &mut col, bb, None);
        }
    }
}

pub struct PinView {
    pub pin_data: data::Train,
    pub bb: ((u32, u32), (u32, u32))
}

impl PinView {
    pub fn new(pin_data: data::Train, bb: ((u32, u32), (u32, u32)), columns: u16, rows: u16) -> Self {
        let bb = (
            (
                ((bb.0.0 as f32/100.0)*columns as f32) as u32,
                ((bb.0.1 as f32/100.0)*rows as f32) as u32
            ),
            (
                ((bb.1.0 as f32/100.0)*columns as f32) as u32,
                ((bb.1.1 as f32/100.0)*rows as f32) as u32
            )
        );

        PinView {
            pin_data: pin_data,
            bb: bb,
        }
    }

    pub fn transform_data_to_buffer(&self, mut panel_buffer: &mut buffer::Buffer) {
        let bb = self.bb;

        draw_border(bb, &mut panel_buffer);

        let mut line = 1;
        let mut col  = 1;

        // train_code           status (also delay status)
        // name
        //
        // From   ---------->   To
        //
        // Delay                Direction
        // Next_station         platform
        //
        // Latitude, Longitude
        //
        // Country
        // Train Id
        // Scheduled_departure
        // Last_updated

        let data = &self.pin_data;

        append_string(format!("{}{}{}", data.train_code, " ".repeat((bb.1.0 - bb.0.0 - 2 - data.train_code.len() as u32 - data.status.len() as u32) as usize), data.status), &mut panel_buffer, &mut line, &mut col, bb, None);

        append_string(format!("{}", data.name), &mut panel_buffer, &mut line, &mut col, bb, None);

        append_string(String::new(), &mut panel_buffer, &mut line, &mut col, bb, None);

        append_string(format!("{} {}> {}", data.from, "-".repeat((bb.1.0 - bb.0.0 - 2 - data.from.len() as u32 - data.to.len() as u32 - 3) as usize), data.to), &mut panel_buffer, &mut line, &mut col, bb, None);

        append_string(String::new(), &mut panel_buffer, &mut line, &mut col, bb, None);

        let delay = format!("{}m", data.delay);
        append_string(format!("Delay: {}{}Direction: {}", delay, " ".repeat((bb.1.0 - bb.0.0 - 2 - data.direction.len() as u32 - delay.len() as u32 - 18) as usize), data.direction), &mut panel_buffer, &mut line, &mut col, bb, None);

        let next_station = data.next_station.clone().unwrap_or("unavailable".to_string());
        let platform = data.platform.clone().unwrap_or("unavailable".to_string());
        append_string(format!("Next Station: {}{}Platform: {}", next_station, " ".repeat((bb.1.0 - bb.0.0 - 2 - next_station.len() as u32 - platform.len() as u32 - 24) as usize), platform), &mut panel_buffer, &mut line, &mut col, bb, None);

        append_string(String::new(), &mut panel_buffer, &mut line, &mut col, bb, None);

        append_string(format!("Location Coords: {}, {}", data.lat.unwrap_or(0.0), data.lng.unwrap_or(0.0)), &mut panel_buffer, &mut line, &mut col, bb, None);

        append_string(String::new(), &mut panel_buffer, &mut line, &mut col, bb, None);

        append_string(format!("Country: {}", data.country), &mut panel_buffer, &mut line, &mut col, bb, None);

        append_string(format!("Train Id: {}", data.id), &mut panel_buffer, &mut line, &mut col, bb, None);

        append_string(format!("Scheduled Departure: {}", data.scheduled_dep.clone().unwrap_or("unavailable".to_string())), &mut panel_buffer, &mut line, &mut col, bb, None);

        append_string(format!("Last Updated: {}", data.last_updated.clone().unwrap_or("unavailable".to_string())), &mut panel_buffer, &mut line, &mut col, bb, None);
    }
}

fn append_string(val: String, panel_buffer: &mut buffer::Buffer, line: &mut u32, col: &mut u32, bb: ((u32, u32), (u32, u32)), bg: Option<(u8, u8, u8)>) {
    for char_byte in val.as_bytes() {
        panel_buffer.append(*char_byte as char, ((bb.0.0 + *col), (bb.0.1 + *line)), bg);
        *col += 1;
    }
    // leftover space of line when string finishes - required to append for getting the bg
    for _ in 0..(bb.1.0-bb.0.0 - *col - 1) {
        panel_buffer.append(' ', ((bb.0.0 + *col), (bb.0.1 + *line)), bg);
        *col += 1;
    }
    *line += 1;
    *col = 1;
}

fn draw_border(bb: ((u32, u32), (u32, u32)), panel_buffer: &mut buffer::Buffer) {
    for y in bb.0.1..bb.1.1 + 1 {
        for x in bb.0.0..bb.1.0 + 1 {
            if x == bb.0.0 && y == bb.0.1 {
                panel_buffer.append('╔', (x, y), None);
            } else if x == bb.1.0 && y == bb.0.1 {
                panel_buffer.append('╗', (x, y), None);
            } else if x == bb.0.0 && y == bb.1.1 {
                panel_buffer.append('╚', (x, y), None);
            } else if x == bb.1.0 && y == bb.1.1 {
                panel_buffer.append('╝', (x, y), None);
            } else if x == bb.0.0 || x == bb.1.0 {
                panel_buffer.append('║', (x, y), None);
            } else if y == bb.0.1 || y == bb.1.1 {
                panel_buffer.append('═', (x, y), None);
            } else {
                panel_buffer.append(' ', (x, y), None);
            }
        }
    }
}
