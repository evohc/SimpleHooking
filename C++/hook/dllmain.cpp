// dllmain.cpp : Defines the entry point for the DLL application.
#include "pch.h"
#include <Windows.h>
#include <iostream>
#include <thread>
#include <array>
#include <string_view>

std::thread placeHookThread;
std::thread uninstallHookThread;

void PlaceAdderHook();
void RemoveHooks();

BOOL APIENTRY DllMain( HMODULE hModule,
                       DWORD  ul_reason_for_call,
                       LPVOID lpReserved
                     )
{
    switch (ul_reason_for_call)
    {
    case DLL_PROCESS_ATTACH:
      placeHookThread = std::thread(PlaceAdderHook);
      uninstallHookThread = std::thread(RemoveHooks); 
      break;
    case DLL_THREAD_ATTACH:
    case DLL_THREAD_DETACH:
    case DLL_PROCESS_DETACH:
      break;
    }
    return TRUE;
}

struct HookData {
    FARPROC originalFunction;
    std::array<BYTE, 12> originalBytes;
    DWORD originalProtection;
};

HookData adderHook;

void printRedConsoleMessage(const std::string_view message) {

  const auto consoleHandle = GetStdHandle(STD_OUTPUT_HANDLE); //as per API docs no cleanup is neccessary

  SetConsoleTextAttribute(consoleHandle, FOREGROUND_RED);
  
  std::cout << message.data() << std::endl;

  SetConsoleTextAttribute(consoleHandle, 
    FOREGROUND_RED | FOREGROUND_GREEN | FOREGROUND_BLUE | FOREGROUND_INTENSITY);
}

void WINAPI RemoveHooks()
{
  HKEY hkeyHook{nullptr};

  const auto res = ::RegOpenKeyExA(HKEY_CURRENT_USER, "SOFTWARE\\hook",
                                  0, KEY_READ,
                                  &hkeyHook);

  if (res) {
      std::cerr << "Error opening hook key " << GetLastError() << std::endl;
      return;
  }

  std::shared_ptr<void> spdeletehkeyHook(hkeyHook, &::CloseHandle);

  while (ERROR_SUCCESS ==
        ::RegNotifyChangeKeyValue(
            reinterpret_cast<HKEY>(spdeletehkeyHook.get()), false, REG_NOTIFY_CHANGE_LAST_SET,
            nullptr, false)){
    DWORD oldProt;
    if (!VirtualProtect(adderHook.originalFunction, adderHook.originalBytes.size(),
      PAGE_EXECUTE_READWRITE, &oldProt)) {
        std::cerr << "\nVirtualProtect(place) failed: " << GetLastError() << std::endl;
        return;
    }

    memcpy(adderHook.originalFunction, adderHook.originalBytes.data(),
      adderHook.originalBytes.size());

    if (!VirtualProtect(adderHook.originalFunction, adderHook.originalBytes.size(),
      oldProt, &oldProt)) {
        std::cerr << "\nVirtualProtect(place) failed: " << GetLastError() << std::endl;
        return;
    }

    printRedConsoleMessage("\nHooks removed!.");
    
    break;
  }
}

int WINAPI AddTwoNumbersHook(int a, int b)
{
  int ret = a + b + 1;
  printRedConsoleMessage("Hooked AddTwoNumber calling.");

  return ret; 
}

void PlaceAdderHook()
{
  //Get address of original function and change protection.
  adderHook.originalFunction = GetProcAddress(
    GetModuleHandle(L"AddLibrary.dll"), "AddTwoNumbers");

  if (!adderHook.originalFunction) {
      std::cerr << "\nGetProcAddress failed: " << GetLastError() << std::endl;
      return;
  }

  if(!VirtualProtect(
    adderHook.originalFunction, 
    adderHook.originalBytes.size(),
    PAGE_EXECUTE_READWRITE, 
    &adderHook.originalProtection)){
    std::cerr << "\nVirtualProtect(place) failed: " << GetLastError() << std::endl;
    return;
  }

  //save original bytes
  memcpy(adderHook.originalBytes.data(), adderHook.originalFunction,
    adderHook.originalBytes.size());

  std::array<BYTE, 12> assemblyOpCodes;
  assemblyOpCodes[0] = 0x48;  // is this needed..?
  assemblyOpCodes[1] = 0xB8;  
  *reinterpret_cast<ULONG_PTR*>(&assemblyOpCodes[2]) = reinterpret_cast<ULONG_PTR>(AddTwoNumbersHook);
  assemblyOpCodes[10] = 0xFF; 
  assemblyOpCodes[11] = 0xE0;

  memcpy(adderHook.originalFunction, assemblyOpCodes.data(), assemblyOpCodes.size());

  //put back original protection.
  [[maybe_unused]] DWORD unused;
  if (!VirtualProtect(adderHook.originalFunction, assemblyOpCodes.size(),
    adderHook.originalProtection, &unused)) {
      std::cerr << "\nVirtualProtect(place) failed: " << GetLastError() << std::endl;
  }

  printRedConsoleMessage("\nHook placed.");
}