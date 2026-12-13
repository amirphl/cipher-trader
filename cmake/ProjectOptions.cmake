function(cipher_apply_project_options target visibility)
    target_compile_features(${target} ${visibility} cxx_std_23)
    set_target_properties(${target} PROPERTIES
        CXX_EXTENSIONS OFF
        CXX_STANDARD_REQUIRED YES
        CXX_VISIBILITY_PRESET hidden
        VISIBILITY_INLINES_HIDDEN YES)
    cipher_set_warnings(${target} ${visibility})
    if(CIPHER_LTO)
        set_property(TARGET ${target} PROPERTY INTERPROCEDURAL_OPTIMIZATION TRUE)
    endif()

    if(CIPHER_SANITIZER)
        if(NOT CIPHER_SANITIZER MATCHES "^(address|undefined|thread)$")
            message(FATAL_ERROR "Unsupported sanitizer: ${CIPHER_SANITIZER}")
        endif()
        if(CIPHER_SANITIZER STREQUAL "thread" AND APPLE)
            message(FATAL_ERROR "The thread sanitizer preset is supported on Linux Clang/GCC only")
        endif()
        target_compile_options(${target} ${visibility}
            -fno-omit-frame-pointer -fsanitize=${CIPHER_SANITIZER})
        target_link_options(${target} ${visibility} -fsanitize=${CIPHER_SANITIZER})
    endif()
    if(CIPHER_COVERAGE)
        target_compile_options(${target} ${visibility} --coverage)
        target_link_options(${target} ${visibility} --coverage)
    endif()
endfunction()
