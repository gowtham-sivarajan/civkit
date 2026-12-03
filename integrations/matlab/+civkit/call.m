% Provenance: First drafted by OpenAI Codex (GPT-6, runtime model ID unavailable), 2026-12-03 16:55 IST.
function [result, responseJson] = call(id, inputs, options)
%CALL Run a registered CivKit calculation and return its result.
% Inputs is a struct keyed by input name. Use struct("value", x, "unit", u)
% for quantities or a number for a dimensionless value. Version selects a
% calculation version and OutputUnits maps output names to units.
    arguments
        id (1,1) string
        inputs (1,1) struct = struct()
        options.Version = []
        options.OutputUnits (1,1) struct = struct()
    end

    request = struct("id", id, "inputs", inputs, "output_units", options.OutputUnits);
    if ~isempty(options.Version)
        request.version = options.Version;
    end
    responseJson = invoke("call", request, true);
    result = jsondecode(responseJson);
end
