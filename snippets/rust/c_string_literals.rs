use std::ffi::CStr;
const A: &CStr = c"hello";
const B: &CStr = cr"raw\n";
const C: &CStr = cr#"with "quotes""#;
