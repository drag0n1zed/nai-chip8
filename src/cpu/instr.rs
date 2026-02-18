pub struct Instr {
    val: u16,
}

impl Instr {
    pub fn from_bytes(bytes: [u8; 2]) -> Self {
        Self {
            val: u16::from_be_bytes(bytes),
        }
    }

    pub fn op(&self) -> u16 {
        (self.val & 0xF000) >> 12
    }

    pub fn x(&self) -> usize {
        ((self.val & 0x0F00) >> 8) as usize
    }

    pub fn y(&self) -> usize {
        ((self.val & 0x00F0) >> 4) as usize
    }

    pub fn n(&self) -> u8 {
        (self.val & 0x000F) as u8
    }

    pub fn kk(&self) -> u8 {
        (self.val & 0x00FF) as u8
    }

    pub fn nnn(&self) -> u16 {
        self.val & 0x0FFF
    }
}
