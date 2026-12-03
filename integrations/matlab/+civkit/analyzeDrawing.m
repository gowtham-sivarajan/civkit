% Provenance: First drafted by OpenAI Codex (GPT-6, runtime model ID unavailable), 2026-12-03 16:55 IST.
function [report, responseJson] = analyzeDrawing(path, options)
%ANALYZEDRAWING Return the read-only report for a local DXF file.
% Detail="entity" includes per-entity results in addition to layer totals.
    arguments
        path (1,1) string
        options.Detail (1,1) string = "layer"
    end

    responseJson = invoke("analyze", struct("path", path, "detail", options.Detail), true);
    report = jsondecode(responseJson);
end
