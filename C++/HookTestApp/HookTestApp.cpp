#include <Windows.h>
#include <iostream>

typedef int (__cdecl *Add2Numbers)(int a, int b);

int main()
{
  std::cout << "Process Id = " << GetCurrentProcessId() << std::endl;

  std::unique_ptr<std::remove_pointer_t<HMODULE>, decltype(&FreeLibrary)>
    addLibraryHandle( LoadLibrary(L"AddLibrary.dll"), FreeLibrary);

  if (!addLibraryHandle){
    std::cerr << "LoadLibrary error: " << GetLastError() << std::endl;
    return EXIT_FAILURE;
  }

  const auto AddTwoNumbersFunction = reinterpret_cast<Add2Numbers>(
    GetProcAddress(addLibraryHandle.get(), "AddTwoNumbers"));

  if (!AddTwoNumbersFunction)
  {
    std::cerr << "GetProcAddress error: " << GetLastError() << std::endl;
    return EXIT_FAILURE;
  }

  for (int i = 0; i < 5; i++)
  {
    int x{ 0 };
    std::cout << "Enter number #1: ";
    std::cin >> x;

    int y{ 0 };
    std::cout << "Enter number #2: ";
    std::cin >> y;

    std::cout << "Adding " << x << " and " << y << std::endl;

    const auto ret = AddTwoNumbersFunction(x, y);

    std::cout << "Result " << ret << std::endl;
  }

  std::cout << "Finished " << std::endl;

}