% Provenance: First drafted by OpenAI Codex (GPT-6, runtime model ID unavailable), 2026-12-03 16:55 IST.
function [descriptors, responseJson] = list()
%LIST Return the registered calculation descriptors.
    responseJson = invoke("list", struct(), false);
    descriptors = jsondecode(responseJson);
end
