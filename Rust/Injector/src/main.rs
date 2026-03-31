use core::{ffi::c_void, ptr::null_mut};
use std::env;
use std::mem;
use windows::Win32::System::Diagnostics::Debug::WriteProcessMemory;
use windows::Win32::System::LibraryLoader::GetModuleHandleA;
use windows::Win32::System::LibraryLoader::GetProcAddress;
use windows::Win32::System::Threading::CreateRemoteThread;
use windows::Win32::{
    Foundation::{CloseHandle, GetLastError, HANDLE, MAX_PATH},
    Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation},
    System::{
        Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_READWRITE, VirtualAllocEx},
        Threading::{GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_ALL_ACCESS},
    },
};
use windows::core::s;

fn is_elevated() -> bool {
    let mut handle: HANDLE = windows::Win32::Foundation::HANDLE(null_mut());
    unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut handle).unwrap() };

    let elevation = unsafe { libc::malloc(mem::size_of::<TOKEN_ELEVATION>()) };

    let size = std::mem::size_of::<TOKEN_ELEVATION>() as u32;
    let mut ret_size = size;
    unsafe {
        GetTokenInformation(
            handle,
            TokenElevation,
            Some(elevation),
            size as u32,
            &mut ret_size,
        )
        .unwrap();
    };
    let elevation_struct: TOKEN_ELEVATION = unsafe { *(elevation as *mut TOKEN_ELEVATION) };

    unsafe {
        CloseHandle(handle).unwrap();
    }

    elevation_struct.TokenIsElevated == 1
}

fn main() {
    println!("Rust injector started");

    let pid_string = std::env::args().nth(1).expect("Pass pid as argument.");
    let pid = pid_string.parse::<u32>().expect("Argument has to be u32.");

    if is_elevated() {
        panic!("Injector requires process to be elevated.")
    }

    let target_process_handle = unsafe { OpenProcess(PROCESS_ALL_ACCESS, false, pid as u32) };

    let target_process_handle: HANDLE = match target_process_handle {
        Ok(h) => h,
        Err(_) => {
            common::display_windows_api_error!("OpenProcess");
        }
    };

    let max_path_usize: usize = MAX_PATH.try_into().unwrap();

    let allocated_region = unsafe {
        VirtualAllocEx(
            target_process_handle,
            None,
            max_path_usize,
            MEM_COMMIT | MEM_RESERVE,
            PAGE_READWRITE,
        )
    };

    if allocated_region.is_null() {
        common::display_windows_api_error!("VirtualAllocEx");
    }

    let exe_full_path = match env::current_exe() {
        Ok(file_exe_path) => file_exe_path,
        Err(error) => panic!("Cant get main module path: {error:?}."),
    };

    let dir_main_module = exe_full_path
        .parent()
        .expect("exe is in a valid directory.");

    let hook_path = dir_main_module.join("hook.dll");
    let hook_path = hook_path.display().to_string();

    let mut bytes_written: usize = 0;
    let write_mem_result = unsafe {
        WriteProcessMemory(
            target_process_handle,
            allocated_region,
            hook_path.as_ptr() as *const c_void,
            hook_path.len(),
            Some(&mut bytes_written as *mut usize),
        )
    };

    match write_mem_result {
        Ok(_) => {}
        Err(_) => {
            common::display_windows_api_error!("WriteProcessMemory");
        }
    }

    let kernel32_handle = unsafe { GetModuleHandleA(s!("Kernel32.dll")) };
    let kernel32_handle = match kernel32_handle {
        Ok(h) => h,
        Err(_e) => {
            common::display_windows_api_error!("GetModuleHandleA");
        }
    };

    let load_library_address = unsafe { GetProcAddress(kernel32_handle, s!("LoadLibraryA")) };
    let load_library_address = match load_library_address {
        None => panic!("GetProcAddress error for LoadLibrary."),
        Some(address) => address as *const (),
    };

    //unsafe extern "system" – Usually the same as extern "C", except on Win32, in which case it’s "stdcall", or what you should use to link to the Windows API itself
    let load_library_fn_address: Option<unsafe extern "system" fn(*mut c_void) -> u32> =
        Some(unsafe { std::mem::transmute(load_library_address) });

    let mut thread_id: u32 = 0;
    let remote_thread = unsafe {
        CreateRemoteThread(
            target_process_handle,
            None,
            0,
            load_library_fn_address,
            Some(allocated_region),
            0,
            Some(&mut thread_id as *mut u32),
        )
    };

    if remote_thread.is_err() {
        common::display_windows_api_error!("WriteProcessMemory");
    }

    println!("Rust injector finished.");
}
