using System;
using System.IO;
using Autodesk.AutoCAD.DatabaseServices;
using Autodesk.AutoCAD.EditorInput;

namespace CivKit.CadHost;

internal static class DrawingSnapshot
{
    internal static byte[] Read(Database database, Editor editor, int byteLimit)
    {
        string directory = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
            "CivKit", "CadSnapshots", Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(directory);
        string path = Path.Combine(directory, "drawing.dxf");

        try
        {
            // Export the live database, including unsaved edits. AC1032 is the 2018 ASCII DXF format.
            database.DxfOut(path, 16, DwgVersion.AC1032);
            using FileStream stream = File.OpenRead(path);
            long length = stream.Length;
            if (length > byteLimit)
                throw new InvalidDataException($"DRAWING_LIMIT: The drawing snapshot exceeds {byteLimit} bytes.");

            byte[] bytes = new byte[(int)length];
            stream.ReadExactly(bytes);
            return bytes;
        }
        finally
        {
            try
            {
                File.Delete(path);
                Directory.Delete(directory);
            }
            catch (Exception exception) when (exception is IOException or UnauthorizedAccessException)
            {
                editor.WriteMessage($"\nCivKit could not remove its snapshot directory: {directory}");
            }
        }
    }
}
