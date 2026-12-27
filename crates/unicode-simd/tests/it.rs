use std::ops::Not;

use rand::Rng;

fn rand_bytes(n: usize) -> Vec<u8> {
    let mut bytes = vec![0u8; n];
    rand::rng().fill_bytes(&mut bytes);
    bytes
}

#[cfg(miri)]
use std::io::Write as _;

macro_rules! dbgmsg {
    ($($fmt:tt)*) => {
        println!($($fmt)*);
        #[cfg(miri)]
        std::io::stdout().flush().unwrap();
    };
}

#[cfg_attr(not(target_arch = "wasm32"), test)]
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
fn random() {
    use rand::RngExt;

    for n in 0..256 {
        dbgmsg!("n = {n}");

        let mut src = rand_bytes(n);
        src.iter_mut().for_each(|x| *x >>= 1);

        assert!(unicode_simd::is_ascii(&src));

        if n > 0 {
            let pos = rand::rng().random_range(0..n);
            src[pos] = 0x80;
            assert!(unicode_simd::is_ascii(&src).not());
        }
    }
}

#[test]
fn swap_endianness_with_scalar_tail() {
    let mut utf16: [u16; 17] = std::array::from_fn(|i| 0x1200 + i as u16);
    let mut utf32: [u32; 9] = std::array::from_fn(|i| 0x12345600 + i as u32);
    let expected16 = utf16.map(u16::swap_bytes);
    let expected32 = utf32.map(u32::swap_bytes);
    unicode_simd::utf16_swap_endianness_inplace(&mut utf16);
    unicode_simd::utf32_swap_endianness_inplace(&mut utf32);
    assert_eq!(utf16, expected16);
    assert_eq!(utf32, expected32);
}
