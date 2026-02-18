use bitflags::bitflags;
bitflags! {
    pub struct Input: u16 {
        const K0 = 1 << 0;
        const K1 = 1 << 1;
        const K2 = 1 << 2;
        const K3 = 1 << 3;
        const K4 = 1 << 4;
        const K5 = 1 << 5;
        const K6 = 1 << 6;
        const K7 = 1 << 7;
        const K8 = 1 << 8;
        const K9 = 1 << 9;
        const KA = 1 << 10;
        const KB = 1 << 11;
        const KC = 1 << 12;
        const KD = 1 << 13;
        const KE = 1 << 14;
        const KF = 1 << 15;
    }
}
