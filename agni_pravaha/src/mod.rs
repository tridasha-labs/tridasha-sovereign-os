pub mod router;
pub mod local_pool;
pub mod vayu_link;

pub fn init() {
    crate::vak_println!("AGNI-PRAVAHA: Flowing with 108Hz resonance.");
    router::init();
    local_pool::init();
    vayu_link::init();
}
