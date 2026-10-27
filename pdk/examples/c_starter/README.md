# URU C Starter Plugin

This is a minimal reference template demonstrating how to create a high-performance native dynamic library plugin (`.dll` on Windows, `.so` on Linux) for URU using standard C.

## Building with CMake

```bash
mkdir build && cd build
cmake ..
cmake --build . --config Release
```

The compiled library can be dropped directly into the `plugins/` directory of your URU installation or packaged into an `.npack` file using the `uru plugin package` command.
