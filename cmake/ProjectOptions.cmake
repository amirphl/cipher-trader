function(cipher_apply_project_options target visibility)
    target_compile_features(${target} ${visibility} cxx_std_23)
    set_target_properties(${target} PROPERTIES
        CXX_EXTENSIONS OFF
        CXX_STANDARD_REQUIRED YES
        CXX_VISIBILITY_PRESET hidden
        VISIBILITY_INLINES_HIDDEN YES)
    cipher_set_warnings(${target} ${visibility})

    if(CIPHER_SANITIZER)
        target_compile_options(${target} ${visibility}
            -fno-omit-frame-pointer -fsanitize=${CIPHER_SANITIZER})
        target_link_options(${target} ${visibility} -fsanitize=${CIPHER_SANITIZER})
    endif()
    if(CIPHER_COVERAGE)
        target_compile_options(${target} ${visibility} --coverage)
        target_link_options(${target} ${visibility} --coverage)
    endif()
endfunction()
