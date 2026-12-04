function request = workbenchInputs(specs, values, units)
%WORKBENCHINPUTS Translate form entries to the CivKit input contract.
    request = struct();
    for index = 1:numel(specs)
        spec = specs{index};
        valueText = strtrim(values(index));
        unit = strtrim(units(index));
        kind = "scalar";
        if isfield(spec, "kind")
            kind = string(spec.kind);
        end
        if valueText == ""
            if spec.required
                error("civkit:FormInput", "Enter a value for %s.", spec.name);
            end
            continue
        end
        if kind == "choice"
            request.(spec.name) = valueText;
            continue
        end
        if isfield(spec, "si_unit") && unit == ""
            error("civkit:FormInput", "Enter a unit for %s.", spec.name);
        end
        if kind == "list" || unit == "dms"
            value = inputArray(valueText, unit, spec.name);
        elseif unit == "bearing"
            value = valueText;
        else
            value = str2double(valueText);
            if ~isreal(value) || ~isfinite(value)
                error("civkit:FormInput", "Enter a finite number for %s.", spec.name);
            end
        end
        if kind == "list"
            if isnumeric(value)
                value = num2cell(value(:).');
            end
            quantity = struct();
            quantity.value = value;
            if unit ~= ""
                quantity.unit = unit;
            end
            request.(spec.name) = quantity;
        elseif unit == ""
            request.(spec.name) = value;
        else
            request.(spec.name) = struct("value", value, "unit", unit);
        end
    end
end

function values = inputArray(text, unit, name)
    if ~startsWith(text, "[") || ~endsWith(text, "]")
        error("civkit:FormInput", "Enter %s as a JSON array, such as [1, 2, 3].", name);
    end
    try
        values = jsondecode(text);
    catch
        error("civkit:FormInput", "Enter a valid JSON array for %s.", name);
    end
    if unit == "bearing"
        valid = iscellstr(values) && isvector(values) && ~isempty(values);
    else
        valid = isnumeric(values) && isvector(values) && all(isfinite(values));
    end
    if ~valid || (unit == "dms" && numel(values) ~= 3)
        error("civkit:FormInput", "Check the array values and unit for %s.", name);
    end
end
