#[unsafe(no_mangle)]
pub extern "C" fn exported() {}
#[unsafe(export_name = "renamed")]
pub extern "C" fn other() {}
#[unsafe(link_section = "__DATA,__data")]
static X: u32 = 0;
