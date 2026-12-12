pub struct KatOption(u8);

const HID : u8 = 0<<1;

impl KatOption {
    pub fn new()-> Self{
        KatOption(0u8)
    }

    pub fn set_ignore_hidden(&mut self) {
        self.0 |= HID;
    }

    pub fn is_ignore_hidden(&self)-> bool{
        self.0 ^ HID != 0
    }
}