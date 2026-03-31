#include <Windows.h>
#include <iostream>
#include <array>
#include <filesystem>

int main(int argc, char** argv)
{
  if (argc < 2){
    std::cerr << "Pass target PID as argument.";
    return EXIT_FAILURE;
  }

  const auto targetPid = std::atoi(argv[1]);

  HANDLE tokenHandle;
  if (!OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &tokenHandle)){
    std::cerr << "OpenProcessToken failed for. Error: " << GetLastError() << std::endl;
    return EXIT_FAILURE;
  }
  std::shared_ptr<void> spdeleteTokenHandle(tokenHandle, &::CloseHandle);

  TOKEN_ELEVATION elevation;
  DWORD bufferSize;
  if (!GetTokenInformation(spdeleteTokenHandle.get(), 
                          TokenElevation, 
                          &elevation,
                          sizeof(elevation), 
                          &bufferSize)){
    std::cerr << "GetTokenInformation failed for. Error: " << GetLastError() << std::endl;
    return EXIT_FAILURE;
  }

  if (!elevation.TokenIsElevated) {
    std::cerr << "Injector requires process to be elevated." << std::endl;
    return EXIT_FAILURE;
  }

  std::unique_ptr<std::remove_pointer_t<HANDLE>, decltype(&CloseHandle)>
    handleHookTestApp(
      OpenProcess(
        PROCESS_ALL_ACCESS,
        0,
        targetPid), 
      CloseHandle);

  if (!handleHookTestApp) {
    std::cerr << "OpenProcess failed for " << targetPid << " . Error: " << GetLastError() << std::endl;
    return EXIT_FAILURE;
  }

  const auto allocatedRegion = VirtualAllocEx(handleHookTestApp.get(),
    nullptr,
    MAX_PATH, 
    MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);

  if (!allocatedRegion) {
    std::cerr << "VirtualAllocEx failed on Hook Test App. Error: " << GetLastError() << std::endl;
    return EXIT_FAILURE;
  }

  std::array<char, MAX_PATH> buffer{}; 
  if (!GetModuleFileNameA(
    nullptr,
    buffer.data(),
    static_cast<DWORD>(buffer.size()))) {
      std::cerr << "GetModuleFileNameA failed. Error: " << GetLastError() << std::endl;
      return EXIT_FAILURE;
  }
  std::filesystem::path hookPath{ buffer.data() };

  const auto dllPathFinal = (hookPath.parent_path() / "hook.dll").string(); //dont mix char/wchar - it will crash!

  if (!WriteProcessMemory(handleHookTestApp.get(),
    allocatedRegion,
    dllPathFinal.c_str(), 
    MAX_PATH,
    nullptr)){
    std::cerr << "WriteProcessMemory failed. Error: " << GetLastError() << std::endl;
    return EXIT_FAILURE;
  }

  std::unique_ptr<std::remove_pointer_t<HANDLE>, decltype(&CloseHandle)>
    threadHandle(
      CreateRemoteThread(
        handleHookTestApp.get(),
        nullptr,
        0,
        reinterpret_cast<LPTHREAD_START_ROUTINE>(LoadLibraryA),
        allocatedRegion,
        0,
        nullptr), 
      CloseHandle);

   if (!threadHandle) {
    std::cerr << "CreateRemoteThread failed. Error: " << GetLastError() << std::endl;
    return EXIT_FAILURE;
  }

  //VirtualFreeEx(handleHookTestApp.get(), allocatedRegion, NULL, MEM_RELEASE); ...this is crashing if you dont keep open..

  std::cout << "Injection finished." << std::endl;
}