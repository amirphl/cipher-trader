#pragma once

namespace cipher::core {

#if defined(__GNUC__) || defined(__clang__)
__extension__ typedef __int128 WideInt;
__extension__ typedef unsigned __int128 WideUnsigned;
#else
#error "Checked 128-bit arithmetic requires GCC or Clang"
#endif

}  // namespace cipher::core
