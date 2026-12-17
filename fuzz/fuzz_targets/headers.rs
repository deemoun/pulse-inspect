#![no_main]
use libfuzzer_sys::fuzz_target;
use pulse_inspect::{frameworks::rive_header, kernel::Kernel};

fuzz_target!(|data: &[u8]| {
    let _ = rive_header(data);
    let _ = Kernel::components(data);
    let _ = Kernel::types(data);
    let _ = pulse_inspect::deep::rive::inspect("fuzz.riv", data);
    let _ = Kernel::parse(data);
    if (56..=65536).contains(&data.len()) {
        let mut component = data.to_vec();
        component[..8].copy_from_slice(&[0x90, 0xab, 0xcd, 0xef, 0, 0, 0, 60]);
        component[data.len() - 4..].copy_from_slice(&(data.len() as u32).to_be_bytes());
        let _ = Kernel::parse(&component);
    }
});
