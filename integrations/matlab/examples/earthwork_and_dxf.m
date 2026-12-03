% Provenance: First drafted by OpenAI Codex (GPT-6, runtime model ID unavailable), 2026-12-03 16:55 IST.
%% CivKit earthwork and drawing review
% Configure Python and add integrations/matlab to the MATLAB path first.

%% Earthwork from reference case C1
exampleDir = fileparts(mfilename("fullpath"));
repo = fullfile(exampleDir, "..", "..", "..");
reference = fullfile(repo, "tests", "reference", ...
    "quantities.earthwork.average_end_area", "wikibooks-ex1.json");
referenceCase = jsondecode(fileread(reference));
request = referenceCase.request;
result = civkit.call(request.id, request.inputs, Version=request.version);
civkit.outputTable(result)
result.trace

%% Read-only review of the units mismatch DXF
fixture = fullfile(repo, "tests", "fixtures", "dxf", "f3_units_mismatch.dxf");
report = civkit.analyzeDrawing(fixture);
report.drawing.units
report.warnings
schedule = civkit.scheduleCsv(fixture);
scheduleLines = splitlines(schedule);
disp(scheduleLines(1:min(5, numel(scheduleLines))))
