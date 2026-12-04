% Provenance: First drafted by OpenAI Codex (GPT-6, runtime model ID unavailable), 2026-12-03 16:55 IST.
function [text, disclaimer] = invoke(operation, request, showDisclaimer)
%INVOKE Send one request through the bundled bridge.
    bridgePath = fullfile(fileparts(mfilename("fullpath")), "bridge.py");
    requestJson = jsonencode(request);
    try
        reply = pyrunfile(bridgePath, "reply", operation=operation, request_json=requestJson);
    catch cause
        failure = MException("civkit:PythonBridge", ...
            "CivKit could not run its Python bridge. Check the Python environment selected by pyenv.");
        throwAsCaller(addCause(failure, cause));
    end

    response = jsondecode(char(reply));
    if ~response.ok
        failure = MException("civkit:" + string(response.code), "%s", response.message);
        if isfield(response, "details")
            failure = addCause(failure, MException("civkit:ErrorDetails", "%s", response.details));
        end
        throwAsCaller(failure);
    end
    text = string(response.value);
    disclaimer = string(response.disclaimer);
    if showDisclaimer
        fprintf("%s\n", disclaimer);
    end
end
