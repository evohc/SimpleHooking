#[macro_export]
macro_rules! display_windows_api_error {
    ($win32_api_name:expr) => {
        let function_name: &str = $win32_api_name;
        let e = unsafe { GetLastError() };
        panic!("Error with win32 API call {function_name}: {e:?}");
    };
}
