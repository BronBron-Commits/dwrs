use std::ffi::CString;

use windows_sys::Win32::System::LibraryLoader::{
    GetProcAddress,
    LoadLibraryA,
};

use crate::ffi::AwStringSetFn;

pub unsafe fn load_aw_string_set() -> AwStringSetFn {
    // Load the DLL
    let dll = LoadLibraryA(b"ClassicSdk.dll\0".as_ptr());
    if dll == 0 {
        panic!("Failed to load ClassicSdk.dll");
    }

    // Symbol name must be *const u8
    let name = CString::new("aw_string_set").unwrap();

    let addr = GetProcAddress(dll, name.as_ptr() as *const u8)
        .unwrap_or_else(|| panic!("Failed to resolve aw_string_set"));

    // Convert FARPROC → typed function pointer
    std::mem::transmute(addr)
}
