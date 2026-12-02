using System;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;

namespace CivKit.CadHost;

internal enum DrawingFormat : uint
{
    Json = 0,
    Csv = 1,
}

internal static class Native
{
    private const string Library = "civkit_ffi.dll";
    private const uint RequiredAbi = 1;
    private static readonly Lazy<int> DxfInputLimit = new(CheckAbiAndGetInputLimit);

    static Native() => NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, ResolveLibrary);

    private static IntPtr ResolveLibrary(string name, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (name != Library)
            return IntPtr.Zero;

        string directory = Path.GetDirectoryName(assembly.Location)
            ?? throw new DllNotFoundException("Could not locate the CivKit plugin directory.");
        return NativeLibrary.Load(Path.Combine(directory, Library), assembly,
            DllImportSearchPath.UseDllDirectoryForDependencies | DllImportSearchPath.System32);
    }

    internal static int InputLimit => DxfInputLimit.Value;

    private static int CheckAbiAndGetInputLimit()
    {
        uint version = civkit_abi_version();
        if (version != RequiredAbi)
            throw new InvalidDataException($"CivKit DLL ABI {version} does not match expected ABI {RequiredAbi}.");

        nuint limit = civkit_dxf_max_input_bytes();
        if (limit == 0 || limit > (nuint)Array.MaxLength)
            throw new InvalidDataException("The CivKit DLL reported an invalid DXF size limit.");
        return (int)limit;
    }

    internal static string Disclaimer() => ReadString(civkit_disclaimer());

    internal static string Analyze(byte[] dxf, DrawingFormat format)
    {
        IntPtr pointer = civkit_analyze_dxf(dxf, (nuint)dxf.Length, format);
        try
        {
            return ReadString(pointer);
        }
        finally
        {
            civkit_free(pointer);
        }
    }

    private static string ReadString(IntPtr pointer) =>
        Marshal.PtrToStringUTF8(pointer) ?? throw new InvalidDataException("CivKit returned no result.");

    [DllImport(Library, CallingConvention = CallingConvention.Cdecl, ExactSpelling = true)]
    private static extern uint civkit_abi_version();

    [DllImport(Library, CallingConvention = CallingConvention.Cdecl, ExactSpelling = true)]
    private static extern nuint civkit_dxf_max_input_bytes();

    [DllImport(Library, CallingConvention = CallingConvention.Cdecl, ExactSpelling = true)]
    private static extern IntPtr civkit_disclaimer();

    [DllImport(Library, CallingConvention = CallingConvention.Cdecl, ExactSpelling = true)]
    private static extern IntPtr civkit_analyze_dxf([In] byte[] dxf, nuint length, DrawingFormat format);

    [DllImport(Library, CallingConvention = CallingConvention.Cdecl, ExactSpelling = true)]
    private static extern void civkit_free(IntPtr response);
}
