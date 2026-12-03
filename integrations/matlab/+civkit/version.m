% Provenance: First drafted by OpenAI Codex (GPT-6, runtime model ID unavailable), 2026-12-03 16:55 IST.
function engineVersion = version()
%VERSION Return the version of the CivKit engine loaded by Python.
    engineVersion = string(jsondecode(invoke("version", struct(), false)));
end
