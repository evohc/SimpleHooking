use std::ffi::c_void;
use std::thread;
use windows::Win32::{
    Foundation::{GetLastError, HINSTANCE, TRUE},
    System::{
        LibraryLoader::{GetModuleHandleA, GetProcAddress},
        Memory::{PAGE_EXECUTE_READWRITE, PAGE_PROTECTION_FLAGS, VirtualProtect},
        SystemServices::{DLL_PROCESS_ATTACH, DLL_PROCESS_DETACH},
    },
    UI::WindowsAndMessaging::*,
};
use windows::core::{BOOL, s};

fn add_two_numbers(a: i32, b: i32) -> i32 {
    println!("Hooked Function called, expected result will have 5 added.");
    a + b + 5
}

fn place_hook() {
    unsafe {
        MessageBoxA(
            //check to see its actually getting placed.
            None,
            s!("MessageBox check, dll is injected, install hook.."),
            s!("hook"),
            MB_OK,
        );
    }

    let add_library_handle = unsafe { GetModuleHandleA(s!("AddLibrary.dll")) };
    let add_library_handle = match add_library_handle {
        Ok(h) => h,
        Err(_) => {
            common::display_windows_api_error!("GetModuleHandleA");
        }
    };

    let add_2_numbers_address = unsafe { GetProcAddress(add_library_handle, s!("AddTwoNumbers")) };
    let add_2_numbers_address = match add_2_numbers_address {
        None => panic!("GetProcAddress error for AddTwoNumbers."),
        Some(address) => address as *const (),
    };
    let mut old_protection: PAGE_PROTECTION_FLAGS = PAGE_PROTECTION_FLAGS::default();

    let add_2_numbers_address_u = add_2_numbers_address as usize;

    if unsafe {
        VirtualProtect(
            add_2_numbers_address as *const _,
            12,
            PAGE_EXECUTE_READWRITE,
            &mut old_protection,
        )
    }
    .is_err()
    {
        common::display_windows_api_error!("VirtualProtect");
    };

    //get original function... not working with a byte array...have to use usize
    let new_function: usize = add_two_numbers as *const () as usize;

    let assembly_codes: &[u8] = &[
        0x48, 0xB8, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0xFF, 0xE0,
    ];

    let addr = assembly_codes.as_ptr();
    let len = assembly_codes.len();

    unsafe { std::ptr::copy(addr, add_2_numbers_address_u as *mut _, len) };

    let addr_64 = new_function as u64;

    unsafe {
        std::ptr::copy(
            addr_64.to_le_bytes().as_ptr(),
            (add_2_numbers_address_u + 2) as *mut _,
            8,
        )
    };

    if unsafe {
        VirtualProtect(
            add_2_numbers_address as *const _,
            assembly_codes.len(),
            old_protection,
            &mut old_protection,
        )
    }
    .is_err()
    {
        common::display_windows_api_error!("VirtualProtect");
    }
}

#[allow(non_snake_case)]
#[unsafe(no_mangle)]
pub extern "system" fn DllMain(
    _h_module: HINSTANCE,
    ul_reason_for_call: u32,
    _: *const c_void,
) -> BOOL {
    match ul_reason_for_call {
        DLL_PROCESS_ATTACH => {
            thread::spawn(move || {
                place_hook();
            });
        }
        DLL_PROCESS_DETACH => {}
        _ => {}
    }
    TRUE
}
