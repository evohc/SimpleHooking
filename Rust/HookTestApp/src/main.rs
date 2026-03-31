use ::std::*;
use windows::Win32::Foundation::{GetLastError, HMODULE};
use windows::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress, LoadLibraryA};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::core::s;

type FnAdd2Numbers = extern "stdcall" fn(i32, i32) -> i32;

fn main() {
    let process_pid = unsafe { GetCurrentProcessId() };
    println!("Rust hook test app started. Process PID is {process_pid}");

    let add_library_pcstr: windows::core::PCSTR = windows::core::s!("AddLibrary.dll");

    let _handle_result = unsafe { LoadLibraryA(add_library_pcstr) };
    let _handle_usued: HMODULE = match _handle_result {
        Ok(h) => h,
        Err(_) => {
            common::display_windows_api_error!("LoadLibraryA");
        }
    };

    let add_library_handle = unsafe { GetModuleHandleA(s!("AddLibrary.dll")) };
    let add_library_handle = match add_library_handle {
        Ok(h) => h,
        Err(_) => {
            common::display_windows_api_error!("GetModuleHandleA");
        }
    };

    let add_2_nums_address = unsafe { GetProcAddress(add_library_handle, s!("AddTwoNumbers")) };
    let add_2_nums_address = match add_2_nums_address {
        None => panic!("GetProcAddress error for AddTwoNumbers."),
        Some(address) => address as *const u32,
    };

    let add_2_nums_func =
        unsafe { std::mem::transmute::<*const u32, FnAdd2Numbers>(add_2_nums_address) };

    for _ in 1..5 {
        let mut input_1 = String::new();
        println!("Enter number 1");
        io::stdin()
            .read_line(&mut input_1)
            .expect("valid user input");

        let mut input_2 = String::new();
        println!("Enter number 2");
        io::stdin()
            .read_line(&mut input_2)
            .expect("valid user input");

        let number_1: i32 = input_1.trim().parse().expect("Not a valid number");
        let number_2: i32 = input_2.trim().parse().expect("Not a valid number");

        let result = add_2_nums_func(number_1, number_2);

        println!("Result = {result}");
    }
}
