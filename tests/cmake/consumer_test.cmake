if(NOT DEFINED CIPHER_SOURCE_DIR)
  message(FATAL_ERROR "CIPHER_SOURCE_DIR is required")
endif()

foreach(required IN ITEMS CMakeLists.txt CMakePresets.json conanfile.py)
  if(NOT EXISTS "${CIPHER_SOURCE_DIR}/${required}")
    message(FATAL_ERROR "missing native build input: ${required}")
  endif()
endforeach()
