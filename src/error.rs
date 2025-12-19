#[derive(Debug)]
pub enum AwError {
    InitFailed(i32),
    CreateFailed(i32),
    StringSetFailed(i32),
    EnterFailed(i32),
}
