mod ffi;
mod error;
mod session;
mod dynload;

use session::Session;

fn main() {
    println!("AWRS Log #006 – String Configuration Slice");

    let mut session = Session::new();

    println!("-> aw_init(version = 58)");
    session.init(58).expect("init failed");

    println!("-> aw_create(port = 6671)");
    session.create(6671).expect("create failed");

    println!("-> aw_string_set(AW_LOGIN_NAME)");
    session.set_login_name("awrs_test").expect("string set failed");

    println!("-> aw_enter");
    session.enter().expect("enter failed");

    println!("SUCCESS: aw_enter returned cleanly");
}
