// Provenance: last edited by OpenAI Codex (GPT-6, runtime model ID unavailable), 2026-12-03 00:41 IST.

using System;
using System.IO;
using System.Linq;
using System.Text.Json;
using CivKit.CadHost;

internal static class Program
{
    private static void Main()
    {
        Require(Native.InputLimit > 0, "Expected a positive DXF size limit after the ABI check.");
        Require(Native.Disclaimer() == "CivKit results support, and do not replace, the judgement of a qualified engineer.",
            "The native library returned an unexpected disclaimer.");

        // Exercise the error envelope then verify a successful request on the same DLL.
        using var error = JsonDocument.Parse(Native.Analyze(Array.Empty<byte>(), DrawingFormat.Csv));
        Require(error.RootElement.GetProperty("error").GetProperty("code").GetString() == "DRAWING_UNREADABLE",
            "CSV requests should return structured JSON when analysis fails.");

        CheckFixture("f1_site_plan_m.dxf", "BOUNDARY,polyline_closed,1,", report =>
        {
            var boundary = Layer(report, "BOUNDARY");
            Near(2550, boundary.GetProperty("drawing_units").GetProperty("polyline_closed_area"), "F1 area");
        });
        CheckFixture("f2_site_plan_mm.dxf", "BOUNDARY,polyline_closed,1,", report =>
        {
            var boundary = Layer(report, "BOUNDARY");
            Near(2550, boundary.GetProperty("si").GetProperty("polyline_closed_area_m2"), "F2 SI area");
        });
        CheckFixture("f3_units_mismatch.dxf", "BUILDING,polyline_closed,3,", report =>
        {
            var warnings = report.GetProperty("warnings").EnumerateArray()
                .Select(warning => warning.GetProperty("code").GetString()).ToHashSet();
            Require(warnings.IsSupersetOf(new[]
            {
                "DRAWING_UNITS_CONFLICT", "DRAWING_BLOCK_SCALE_MISMATCH",
                "DRAWING_SIZE_OUTLIER", "DRAWING_DIMENSION_OVERRIDE",
            }), "F3 must report all four planted findings.");
        });
        CheckFixture("f4_legacy_r12.dxf", "BOUNDARY,polyline_closed,1,", report =>
        {
            var boundary = Layer(report, "BOUNDARY");
            Require(boundary.GetProperty("si").ValueKind == JsonValueKind.Null, "F4 units should remain unknown.");
            Near(2550, boundary.GetProperty("drawing_units").GetProperty("polyline_closed_area"), "F4 area");
        });
        CheckFixture("f5_blocks_inserts.dxf", "PARKING,polyline_closed,13,", report =>
        {
            var parking = Layer(report, "PARKING");
            Near(175, parking.GetProperty("drawing_units").GetProperty("polyline_closed_area"), "F5 parking area");
        });
    }

    private static void CheckFixture(string fixture, string expectedRow, Action<JsonElement> check)
    {
        Console.WriteLine($"Checking {fixture}");
        byte[] dxf = File.ReadAllBytes(Path.Combine(AppContext.BaseDirectory, "fixtures", fixture));
        using var json = JsonDocument.Parse(Native.Analyze(dxf, DrawingFormat.Json));
        Require(json.RootElement.GetProperty("report").GetString() == "drawing.analyze", "Expected a drawing report.");
        check(json.RootElement);

        string csv = Native.Analyze(dxf, DrawingFormat.Csv);
        Require(csv.StartsWith("layer,kind,count,length,area,unit,", StringComparison.Ordinal),
            "Expected the quantity schedule header.");
        Require(csv.Split("\r\n").Any(row => row.StartsWith(expectedRow, StringComparison.Ordinal)),
            $"Expected a CSV row beginning with {expectedRow}");
    }

    private static JsonElement Layer(JsonElement report, string name) =>
        report.GetProperty("layers").EnumerateArray().Single(layer => layer.GetProperty("name").GetString() == name);

    private static void Near(double expected, JsonElement value, string label)
    {
        double actual = value.GetDouble();
        Require(Math.Abs(actual - expected) <= expected * 1e-9, $"{label} expected {expected}, received {actual}.");
    }

    private static void Require(bool condition, string message)
    {
        if (!condition)
            throw new InvalidDataException(message);
    }
}
