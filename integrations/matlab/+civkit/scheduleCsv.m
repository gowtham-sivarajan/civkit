% Provenance: First drafted by OpenAI Codex (GPT-6, runtime model ID unavailable), 2026-12-03 16:55 IST.
function text = scheduleCsv(path)
%SCHEDULECSV Return the CivKit quantity schedule as CSV text.
    arguments
        path (1,1) string
    end

    text = invoke("schedule", struct("path", path), true);
end
