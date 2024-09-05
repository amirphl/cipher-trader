pub struct Philox4x32_10;

impl Philox4x32_10 {
    #[must_use]
    pub fn draw(mut counter: [u32; 4], mut key: [u32; 2]) -> [u32; 4] {
        for _ in 0..10 {
            let product0 = u64::from(0xd251_1f53_u32) * u64::from(counter[0]);
            let product1 = u64::from(0xcd9e_8d57_u32) * u64::from(counter[2]);
            let hi0 = (product0 >> 32) as u32;
            let lo0 = product0 as u32;
            let hi1 = (product1 >> 32) as u32;
            let lo1 = product1 as u32;
            counter = [
                hi1 ^ counter[1] ^ key[0],
                lo1,
                hi0 ^ counter[3] ^ key[1],
                lo0,
            ];
            key = [
                key[0].wrapping_add(0x9e37_79b9),
                key[1].wrapping_add(0xbb67_ae85),
            ];
        }
        counter
    }
}
