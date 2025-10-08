
using System;
using System.Runtime.InteropServices;
using UnityEngine;

public class FreeD : MonoBehaviour
{
    // Assuming the compiled library is named `free_d` and is placed in the Plugins folder.
    // For Windows, it would be `free_d.dll`. For Linux, `libfree_d.so`. For macOS, `libfree_d.dylib`.
    private const string LibName = "free_d";

    // --- Structs matching the Rust FFI layer ---

    [StructLayout(LayoutKind.Sequential)]
    public struct D0
    {
        public byte camera_id;
        public byte command;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct D1
    {
        public byte camera_id;
        public float pan;
        public float tilt;
        public float roll;
        public float z;
        public float x;
        public float y;
        public uint zoom;
        public uint focus;
        public ushort spare;
    }
    
    // Add other message structs here (D2, D3, etc.) as needed.

    [StructLayout(LayoutKind.Sequential)]
    public struct ByteArray
    {
        public IntPtr ptr;
        public UIntPtr len;
    }

    // --- FFI Function Imports ---

    // Generic free function for byte arrays returned from encode functions
    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl)]
    private static extern void free_byte_array(IntPtr ptr);

    // --- D0 Message Functions ---
    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl)]
    private static extern IntPtr decode_d0(byte[] data, UIntPtr len);

    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl)]
    private static extern void free_d0(IntPtr ptr);

    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl)]
    private static extern IntPtr encode_d0(ref D0 data);

    // --- D1 Message Functions ---
    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl)]
    private static extern IntPtr decode_d1(byte[] data, UIntPtr len);

    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl)]
    private static extern void free_d1(IntPtr ptr);

    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl)]
    private static extern IntPtr encode_d1(ref D1 data);
    
    // --- Example Usage in Unity ---

    void Start()
    {
        Debug.Log("--- Testing Free-D FFI ---");
        TestD0Roundtrip();
        TestD1Roundtrip();
        Debug.Log("--- Test Complete ---");
    }

    private void TestD0Roundtrip()
    {
        Debug.Log("Testing D0 Message Roundtrip...");

        // 1. Create a D0 message in C#
        D0 originalD0 = new D0 { camera_id = 5, command = 12 };

        // 2. Encode it using the Rust function
        IntPtr encodedPtr = encode_d0(ref originalD0);
        
        byte[] encodedBytes = null;
        if (encodedPtr != IntPtr.Zero)
        {
            ByteArray encodedArray = (ByteArray)Marshal.PtrToStructure(encodedPtr, typeof(ByteArray));
            int length = (int)encodedArray.len;
            encodedBytes = new byte[length];
            Marshal.Copy(encodedArray.ptr, encodedBytes, 0, length);
            
            // Free the memory allocated by Rust for the byte array
            free_byte_array(encodedPtr);
        }
        else
        {
            Debug.LogError("Failed to encode D0 message.");
            return;
        }

        Debug.Log($"Encoded D0: {BitConverter.ToString(encodedBytes)}");

        // 3. Decode the byte array back into a D0 struct
        IntPtr decodedPtr = decode_d0(encodedBytes, (UIntPtr)encodedBytes.Length);

        if (decodedPtr != IntPtr.Zero)
        {
            D0 decodedD0 = (D0)Marshal.PtrToStructure(decodedPtr, typeof(D0));
            Debug.Log($"Decoded D0: camera_id={decodedD0.camera_id}, command={decodedD0.command}");

            // 4. Verify the data
            if (decodedD0.camera_id == originalD0.camera_id && decodedD0.command == originalD0.command)
            {
                Debug.Log("D0 roundtrip successful!");
            }
            else
            {
                Debug.LogError("D0 roundtrip failed: Data mismatch.");
            }

            // 5. Free the memory allocated by Rust for the decoded struct
            free_d0(decodedPtr);
        }
        else
        {
            Debug.LogError("Failed to decode D0 message.");
        }
    }
    
    private void TestD1Roundtrip()
    {
        Debug.Log("Testing D1 Message Roundtrip...");

        D1 originalD1 = new D1
        {
            camera_id = 3,
            pan = -15.5f,
            tilt = 45.0f,
            roll = 1.2f,
            x = 100.0f,
            y = -200.0f,
            z = 50.5f,
            zoom = 1500,
            focus = 2500,
            spare = 0
        };

        IntPtr encodedPtr = encode_d1(ref originalD1);
        
        byte[] encodedBytes = null;
        if (encodedPtr != IntPtr.Zero)
        {
            ByteArray encodedArray = (ByteArray)Marshal.PtrToStructure(encodedPtr, typeof(ByteArray));
            int length = (int)encodedArray.len;
            encodedBytes = new byte[length];
            Marshal.Copy(encodedArray.ptr, encodedBytes, 0, length);
            free_byte_array(encodedPtr);
        }
        else
        {
            Debug.LogError("Failed to encode D1 message.");
            return;
        }

        Debug.Log($"Encoded D1 length: {encodedBytes.Length}");

        IntPtr decodedPtr = decode_d1(encodedBytes, (UIntPtr)encodedBytes.Length);

        if (decodedPtr != IntPtr.Zero)
        {
            D1 decodedD1 = (D1)Marshal.PtrToStructure(decodedPtr, typeof(D1));
            Debug.Log($"Decoded D1: pan={decodedD1.pan}, tilt={decodedD1.tilt}");

            // Verify (with a tolerance for float comparisons)
            bool success =
                originalD1.camera_id == decodedD1.camera_id &&
                Mathf.Abs(originalD1.pan - decodedD1.pan) < 0.001f &&
                Mathf.Abs(originalD1.tilt - decodedD1.tilt) < 0.001f;

            if (success)
            {
                Debug.Log("D1 roundtrip successful!");
            }
            else
            {
                Debug.LogError("D1 roundtrip failed: Data mismatch.");
            }
            
            free_d1(decodedPtr);
        }
        else
        {
            Debug.LogError("Failed to decode D1 message.");
        }
    }
}
