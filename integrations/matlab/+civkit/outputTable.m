% Provenance: First drafted by OpenAI Codex (GPT-6, runtime model ID unavailable), 2026-12-03 16:55 IST - last edited by OpenAI Codex (GPT-6, runtime model ID unavailable), 2026-12-03 22:20 IST.
function summary = outputTable(result)
%OUTPUTTABLE Display a calculation result's named values and units.
    arguments
        result (1,1) struct
    end

    names = fieldnames(result.outputs);
    values = cell(numel(names), 1);
    units = strings(numel(names), 1);
    for index = 1:numel(names)
        quantity = result.outputs.(names{index});
        values{index} = quantity.value;
        if isfield(quantity, "unit") && ~isempty(quantity.unit)
            units(index) = string(quantity.unit);
        end
    end
    if ~isempty(values) && all(cellfun(@(value) isnumeric(value) && isscalar(value), values))
        values = cell2mat(values);
    end
    summary = table(string(names(:)), values(:), units(:));
    summary.Properties.VariableNames = {'Output', 'Value', 'Unit'};
end
