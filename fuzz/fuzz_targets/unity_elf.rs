#![no_main]
use libfuzzer_sys::fuzz_target;
use pulse_inspect::deep::typetree;
fuzz_target!(|data: &[u8]| {
    let _ = typetree::tree(data, 1);
    if data.len() >= 24 {
        let mut file = data.to_vec();
        file[8..12].copy_from_slice(&17u32.to_be_bytes());
        file[16] = 0;
        let _ = typetree::tree(&file, 1);
    }
    let _ = pulse_inspect::code::Native::parse(data.to_vec());
});
