
# Simple Hooking

At the core, this is very simple hooking.  Given a PID, get a token and allocate some memory with _VirtualAllocEx_. Than _WriteProcessMemory_ writes the location path of the hook DLL to load into the specified remote process (PID). _CreateRemoteThread_ specifies the function `LoadLibrary` taking the path written into memory by _WriteProcessMemory._  Once the hook DLL is loaded the target function is located, protection changed and 12 bytes of the function prologue are modified to call the hooked function. Original memory protection is restored.

There are Rust and C++ versions of the hook binary, TestApp and Injector.  A C version only of the target library.

When run, AddLibrary (target C library) exposes a single function `AddTwoNumbers` that adds two integers. HookTestApp loads the AddLibrary library and adds user entered numbers.  Separately, the Injector injects hook.dll into the HookTestApp and hook.dll will hijack `AddLibrary::AddTwoNumbers`function. The next call to AddTwoNumbers will result in an incorrect number.

![Alt text](images/Debugger_1.png)
Function assembly pre hooking.

![Alt text](images/Debugger_2.png)
LoadLibrary function break point.

![Alt text](images/Debugger_3.png)
Dissaembly of showing jmp, note debugger sees a mismatch with pdb.