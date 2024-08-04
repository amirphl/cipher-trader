function(cipher_set_warnings target visibility)
    if(CMAKE_CXX_COMPILER_ID MATCHES "GNU|Clang|AppleClang")
        target_compile_options(${target} ${visibility}
            -Wall -Wextra -Wpedantic -Wshadow -Wconversion -Wsign-conversion
            -Wformat=2 -Werror)
    elseif(CMAKE_CXX_COMPILER_ID STREQUAL "MSVC")
        target_compile_options(${target} ${visibility} /W4 /WX)
    else()
        message(FATAL_ERROR "Unsupported C++ compiler: ${CMAKE_CXX_COMPILER_ID}")
    endif()
endfunction()
