# Free-D Protocol in Rust

This project is a Rust implementation of the Free-D protocol, designed for camera tracking data. It provides tools to encode and decode Free-D messages and offers a C-compatible Foreign Function Interface (FFI) for easy integration with other languages, such as C# in Unity.

## Building the Library

To build the dynamic library for use in other applications, you need to have the Rust toolchain installed.

1.  Navigate to the project root directory.
2.  Run the following command to build the library in release mode:

    ```sh
    cargo build --release
    ```

3.  The compiled library will be located in the `target/release` directory. The file name will depend on your operating system:
    *   **Windows:** `free_d.dll`
    *   **Linux:** `libfree_d.so`
    *   **macOS:** `libfree_d.dylib`

## Unity Integration

An example of how to use this library in a Unity project is provided in the `unity_example` directory.

### Setup

1.  Copy the compiled dynamic library from the `target/release` directory into the `Assets/Plugins` folder of your Unity project.
2.  Copy the `FreeD.cs` script from the `unity_example` directory into your `Assets/Scripts` folder.
3.  Attach the `FreeD.cs` script to a GameObject in your scene.

### Example Script: `FreeD.cs`

The `FreeD.cs` script demonstrates how to:

*   Define C# structs that match the memory layout of the Rust structs (`D0`, `D1`, etc.).
*   Import the FFI functions from the Rust library using `DllImport`.
*   Perform a roundtrip test: create a message in C#, encode it using the Rust library, decode it back, and verify the data.

When you run the scene in Unity, the script will execute the tests and print the results to the console.

## FFI API Overview

The library exposes a C-compatible FFI for creating, encoding, and decoding messages.

### Structs

Data is passed between C# and Rust using structs with a defined memory layout (`[StructLayout(LayoutKind.Sequential)]` in C# and `#[repr(C)]` in Rust).

*   `D0`, `D1`, `D2`, etc.: Structs for each Free-D message type.
*   `ByteArray`: A special struct used to pass byte arrays from Rust to C#.

    ```csharp
    [StructLayout(LayoutKind.Sequential)]
    public struct ByteArray
    {
        public IntPtr ptr;
        public UIntPtr len;
    }
    ```

### Functions

For each message type (e.g., `d0`), the following functions are exported:

*   `IntPtr decode_d0(byte[] data, UIntPtr len)`: Decodes a byte array into a `D0` struct. Returns a pointer to the struct, which must be freed.
*   `void free_d0(IntPtr ptr)`: Frees the memory allocated for a `D0` struct pointer returned by `decode_d0`.
*   `IntPtr encode_d0(ref D0 data)`: Encodes a `D0` struct into a byte array. Returns a pointer to a `ByteArray` struct.

Additionally, a function is provided to free the encoded byte array:

*   `void free_byte_array(IntPtr ptr)`: Frees the memory allocated for a `ByteArray` pointer returned by any `encode_*` function.
