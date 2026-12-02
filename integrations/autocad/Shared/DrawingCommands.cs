using System;
using System.IO;
using System.Text;
using System.Text.Json;
using Autodesk.AutoCAD.EditorInput;
using Autodesk.AutoCAD.Runtime;
using Application = Autodesk.AutoCAD.ApplicationServices.Core.Application;

[assembly: CommandClass(typeof(CivKit.CadHost.DrawingCommands))]

namespace CivKit.CadHost;

public sealed class DrawingCommands
{
    private const int DisplayLimit = 20;

    [CommandMethod("CIVKITANALYZE", CommandFlags.Modal)]
    public void Analyze() => Run(DrawingFormat.Json, export: false);

    [CommandMethod("CIVKITREPORT", CommandFlags.Modal)]
    public void ExportReport() => Run(DrawingFormat.Json, export: true);

    [CommandMethod("CIVKITSCHEDULE", CommandFlags.Modal)]
    public void ExportSchedule() => Run(DrawingFormat.Csv, export: true);

    private static void Run(DrawingFormat format, bool export)
    {
        var document = Application.DocumentManager.MdiActiveDocument;
        if (document is null)
            return;

        Editor editor = document.Editor;
        try
        {
            string? destination = null;
            if (export)
            {
                destination = PromptDestination(editor, format);
                if (destination is null)
                    return;
            }

            int byteLimit = Native.InputLimit;
            string disclaimer = Native.Disclaimer();
            byte[] dxf = DrawingSnapshot.Read(document.Database, editor, byteLimit);
            string result = Native.Analyze(dxf, format);
            using JsonDocument? json = result.StartsWith('{') ? JsonDocument.Parse(result) : null;
            if (json is not null && json.RootElement.TryGetProperty("error", out JsonElement error))
            {
                editor.WriteMessage($"\nCivKit {error.GetProperty("code").GetString()}: {error.GetProperty("message").GetString()}");
                return;
            }
            if ((format == DrawingFormat.Json && json is null) || (format == DrawingFormat.Csv && json is not null))
                throw new InvalidDataException("CivKit returned an unexpected drawing output format.");

            if (destination is null)
                DisplayReport(editor, json!.RootElement);
            else
            {
                SaveNewFile(destination, result);
                editor.WriteMessage($"\nCivKit exported {destination}");
            }
            editor.WriteMessage($"\n{disclaimer}");
        }
        catch (System.Exception exception) when (exception is DllNotFoundException or EntryPointNotFoundException or BadImageFormatException)
        {
            editor.WriteMessage("\nCivKit could not load the matching x64 civkit_ffi.dll next to the plugin. Rebuild both from the same CivKit source.");
        }
        catch (System.Exception exception) when (exception is IOException or UnauthorizedAccessException
            or ArgumentException or InvalidDataException or JsonException or Autodesk.AutoCAD.Runtime.Exception)
        {
            editor.WriteMessage($"\nCivKit could not complete the command: {exception.Message}");
        }
    }

    private static string? PromptDestination(Editor editor, DrawingFormat format)
    {
        string extension = format == DrawingFormat.Json ? ".json" : ".csv";
        string label = format == DrawingFormat.Json ? "JSON report" : "CSV schedule";
        var options = new PromptSaveFileOptions($"\nSave CivKit {label}:")
        {
            Filter = $"{label} (*{extension})|*{extension}",
            DialogCaption = $"Save CivKit {label}",
        };
        PromptFileNameResult result = editor.GetFileNameForSave(options);
        if (result.Status != PromptStatus.OK)
            return null;

        string destination = Path.GetFullPath(result.StringResult);
        if (Path.GetExtension(destination).Length == 0)
            destination += extension;
        if (!Path.GetExtension(destination).Equals(extension, StringComparison.OrdinalIgnoreCase))
            throw new IOException($"Choose a destination ending in {extension}.");
        if (File.Exists(destination))
            throw new IOException("The destination already exists. Choose a new filename.");

        return destination;
    }

    private static void SaveNewFile(string destination, string result)
    {
        string directory = Path.GetDirectoryName(destination) ?? throw new IOException("Choose an output directory.");
        string staging = Path.Combine(directory, $".civkit-{Guid.NewGuid():N}.tmp");
        // Stage alongside the destination so a failed write cannot publish an incomplete export.
        var stream = new FileStream(staging, FileMode.CreateNew, FileAccess.Write, FileShare.None);
        try
        {
            using (stream)
            using (var writer = new StreamWriter(stream, new UTF8Encoding(false)))
                writer.Write(result);
            File.Move(staging, destination);
        }
        finally
        {
            File.Delete(staging);
        }
    }

    private static void DisplayReport(Editor editor, JsonElement report)
    {
        JsonElement units = report.GetProperty("drawing").GetProperty("units");
        string unitName = units.GetProperty("name").GetString() ?? "unresolved";
        JsonElement layers = report.GetProperty("layers");
        JsonElement warnings = report.GetProperty("warnings");
        editor.WriteMessage($"\nCivKit {report.GetProperty("civkit_version").GetString()} plan quantities | drawing units: {unitName}");
        editor.WriteMessage($"\n{layers.GetArrayLength()} layer(s), {warnings.GetArrayLength()} report warning(s).");

        int shown = 0;
        foreach (JsonElement warning in warnings.EnumerateArray())
        {
            if (shown++ == DisplayLimit)
            {
                editor.WriteMessage("\nUse CIVKITREPORT for the remaining warnings.");
                break;
            }
            string scope = warning.TryGetProperty("layer", out JsonElement layer)
                ? $" [{layer.GetRawText()}]"
                : "";
            string code = warning.GetProperty("code").GetString() ?? "";
            editor.WriteMessage($"\n  {code}{scope}: {warning.GetProperty("message").GetString()}");
        }

        shown = 0;
        foreach (JsonElement layer in layers.EnumerateArray())
        {
            if (shown++ == DisplayLimit)
            {
                editor.WriteMessage("\nUse CIVKITREPORT or CIVKITSCHEDULE for the remaining layers.");
                break;
            }
            string state = layer.GetProperty("incomplete").GetBoolean()
                ? $" (incomplete, {layer.GetProperty("omitted").GetRawText()} omitted)"
                : "";
            editor.WriteMessage($"\n  {layer.GetProperty("name").GetRawText()}{state}");
            foreach (JsonProperty quantity in layer.GetProperty("drawing_units").EnumerateObject())
            {
                string value = quantity.Value.GetRawText();
                if (value != "0")
                    editor.WriteMessage($"\n    {quantity.Name.Replace('_', ' ')}: {value}");
            }
        }
    }
}
