use std::os::raw::{c_char, c_int, c_void};

pub type Callback = extern "system" fn(c_int);

// Dynamic function pointer type (for dynload)
pub type AwStringSetFn = unsafe extern "system" fn(
    attr: c_int,
    value: *const c_char,
) -> c_int;

#[link(name = "ClassicSdk")]
unsafe extern "C" {
    // Core lifecycle — static linking works here
    pub fn aw_init(version: c_int) -> c_int;

    pub fn aw_create(
        address: *const c_char,
        port: c_int,
        out_instance: *mut *mut c_void,
    ) -> c_int;

    pub fn aw_enter() -> c_int;

    // DO NOT put aw_string_set here (dynamic only)
}
