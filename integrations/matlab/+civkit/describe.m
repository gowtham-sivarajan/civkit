% Provenance: First drafted by OpenAI Codex (GPT-6, runtime model ID unavailable), 2026-12-03 16:55 IST.
function [descriptor, responseJson] = describe(id, version)
%DESCRIBE Return a calculation descriptor, optionally at a specified version.
    arguments
        id (1,1) string
        version = []
    end

    request = struct("id", id);
    if ~isempty(version)
        request.version = version;
    end
    responseJson = invoke("describe", request, false);
    descriptor = jsondecode(responseJson);
end
