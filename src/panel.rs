use crate::{ buffer, data };

pub enum Panel {
    PinList(PinList),
    PinView
}

pub struct PinList {
    normalized_pin_datas: Vec<data::Train>
}

impl PinList {
    pub fn new(normalized_pin_datas: Vec<data::Train>) -> Self {
        PinList {
            normalized_pin_datas: normalized_pin_datas
        }
    }

    pub fn transform_list_to_buffer(&self, panel_buffer: &mut buffer::Buffer) {
        // render borders
        // render each pin
    }
}
