pub struct KatOption(u8);

const IH : u8 = 0<<1;

impl KatOption {
    pub fn new()-> Self{
        KatOption(0u8)
    }

    pub fn set_ignore_hidden(&mut self) {
        self.0 |= IH;
    }

    pub fn is_ignore_hidden(&self)-> bool{
        self.0 ^ IH != 0
    }
}