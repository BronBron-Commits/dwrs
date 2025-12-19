use std::ffi::CString;
use std::ptr::{null, null_mut};

use crate::error::AwError;
use crate::ffi;
use crate::dynload::load_aw_string_set;

pub struct Session {
    initialized: bool,
    instance: *mut std::ffi::c_void,
}

impl Session {
    pub fn new() -> Self {
        Self {
            initialized: false,
            instance: null_mut(),
        }
    }

    pub fn init(&mut self, version: i32) -> Result<(), AwError> {
        let rc = unsafe { ffi::aw_init(version) };
        if rc != 0 {
            return Err(AwError::InitFailed(rc));
        }
        self.initialized = true;
        Ok(())
    }

    pub fn create(&mut self, port: i32) -> Result<(), AwError> {
        let mut inst = null_mut();
        let rc = unsafe { ffi::aw_create(null(), port, &mut inst) };
        if rc != 0 {
            return Err(AwError::CreateFailed(rc));
        }
        self.instance = inst;
        Ok(())
    }

    pub fn set_login_name(&self, name: &str) -> Result<(), AwError> {
        let cstr = CString::new(name).unwrap();

        unsafe {
            let aw_string_set = load_aw_string_set();
            let rc = aw_string_set(1, cstr.as_ptr());
            if rc != 0 {
                return Err(AwError::StringSetFailed(rc));
            }
        }

        Ok(())
    }

    pub fn enter(&self) -> Result<(), AwError> {
        let rc = unsafe { ffi::aw_enter() };
        if rc != 0 {
            return Err(AwError::EnterFailed(rc));
        }
        Ok(())
    }
}
