function window = workbench()
%WORKBENCH Run CivKit calculations and review local DXF drawings.
    window = uifigure(Name="CivKit", Position=[100 100 1120 730]);
    layout = uigridlayout(window, [4 1], RowHeight={42, '1x', 25, 35});
    header = uigridlayout(layout, [1 3], ColumnWidth={140, '1x', 105}, Padding=[0 0 0 0]);
    uilabel(header, Text="CivKit", FontSize=24, FontWeight="bold");
    connection = uilabel(header, Text="Checking the local Python environment");
    reconnect = uibutton(header, Text="Reconnect", ButtonPushedFcn=@connect);
    tabs = uitabgroup(layout);
    tabs.Layout.Row = 2;
    status = uilabel(layout, Text=" ");
    status.Layout.Row = 3;
    footer = uilabel(layout, Text=" ", WordWrap="on");
    footer.Layout.Row = 4;

    calc = uigridlayout(uitab(tabs, Title="Calculations"), [3 1], RowHeight={36, 45, '1x'});
    controls = uigridlayout(calc, [1 3], ColumnWidth={90, '1x', 125}, Padding=[0 0 0 0]);
    uilabel(controls, Text="Calculation");
    selection = uidropdown(controls, Items={'Select a calculation'}, ValueChangedFcn=@selectMethod);
    runButton = uibutton(controls, Text="Run calculation", Enable="off", ButtonPushedFcn=@calculate);
    summary = uilabel(calc, Text=" ", WordWrap="on");
    work = uigridlayout(calc, [1 2], ColumnWidth={'1x', '1x'}, Padding=[0 0 0 0]);
    inputPanel = uipanel(work, Title="Inputs");
    results = uitabgroup(work);
    resultLayout = uigridlayout(uitab(results, Title="Outputs"), [1 1]);
    output = uitable(resultLayout, ColumnName={'Output','Value','Unit'});
    auditLayout = uigridlayout(uitab(results, Title="Method and trace"), [1 1]);
    audit = uitextarea(auditLayout, Editable="off");

    drawing = uigridlayout(uitab(tabs, Title="DXF review"), [4 1], RowHeight={36, 30, '1x', '1x'});
    files = uigridlayout(drawing, [1 3], ColumnWidth={'1x', 108, 108}, Padding=[0 0 0 0]);
    source = uilabel(files, Text="Open a DXF to review quantities and findings.");
    openButton = uibutton(files, Text="Open DXF", Enable="off", ButtonPushedFcn=@openDrawing);
    saveButton = uibutton(files, Text="Export CSV", Enable="off", ButtonPushedFcn=@exportSchedule);
    unitLabel = uilabel(drawing, Text=" ");
    quantities = uitable(drawing, ColumnName={'Layer','Quantity','Value','Unit'}, ...
        ColumnWidth={150, 'auto', 140, 120});
    findings = uitable(drawing, ColumnName={'Level','Code','Layer','Count','Message'}, ...
        ColumnWidth={70, 215, 125, 65, 'auto'});

    methods = {};
    specs = {};
    inputGrid = [];
    valueControls = {};
    unitControls = {};
    csv = "";
    sourcePath = "";
    connect([], []);

    function connect(~, ~)
        reconnect.Enable = "off";
        runButton.Enable = "off";
        openButton.Enable = "off";
        clearResult();
        selection.ItemsData = [];
        selection.Items = {'Select a calculation'};
        methods = {};
        specs = {};
        summary.Text = " ";
        if ~isempty(inputGrid)
            delete(inputGrid);
            inputGrid = [];
        end
        connection.Text = "Checking the local Python environment";
        footer.Text = " ";
        drawnow nocallbacks
        try
            [engine, disclaimer] = invoke("version", struct(), false);
            methods = records(civkit.list());
            labels = cellfun(@(item) sprintf('%s (v%d) - %s', ...
                item.title, item.version, item.id), methods, UniformOutput=false);
            selection.Items = [{'Select a calculation'}, labels(:).'];
            selection.ItemsData = 0:numel(methods);
            selection.Value = 0;
            connection.Text = "Engine " + string(jsondecode(engine)) + " | Offline";
            footer.Text = disclaimer;
            setStatus("Ready");
            openButton.Enable = "on";
        catch failure
            connection.Text = "Python connection unavailable";
            showError(failure);
        end
        reconnect.Enable = "on";
    end

    function selectMethod(~, ~)
        runButton.Enable = "off";
        clearResult();
        if ~isempty(inputGrid)
            delete(inputGrid);
        end
        summary.Text = " ";
        specs = {};
        inputGrid = [];
        if selection.Value == 0
            return
        end
        descriptor = methods{selection.Value};
        summary.Text = descriptor.summary;
        specs = records(descriptor.inputs);
        count = numel(specs);
        inputGrid = uigridlayout(inputPanel, [max(1, count) 3], ...
            ColumnWidth={155, '1x', 70}, Scrollable="on");
        inputGrid.RowHeight = repmat({42}, 1, max(1, count));
        valueControls = cell(count, 1);
        unitControls = cell(count, 1);
        for index = 1:count
            spec = specs{index};
            label = replace(string(spec.name), "_", " ");
            if spec.required
                label = label + " *";
            end
            uilabel(inputGrid, Text=label, WordWrap="on", Tooltip=spec.description);
            if hasKind(spec, "choice")
                valueControls{index} = uidropdown(inputGrid, Tag=spec.name, ...
                    Items=[{'Select a value'}, reshape(cellstr(string(spec.choices)), 1, [])], ...
                    Tooltip=spec.description);
                uilabel(inputGrid, Text="");
                continue
            end
            hint = string(spec.description);
            if hasKind(spec, "list")
                hint = hint + " Enter a JSON array.";
            end
            if isfield(spec, "accepts_bearing") && spec.accepts_bearing
                hint = hint + " For bearings, enter strings in the array and use the unit bearing.";
            end
            if isfield(spec, "default")
                hint = hint + sprintf(" Leave blank for the engine default (%g in internal units).", spec.default);
            end
            valueControls{index} = uieditfield(inputGrid, "text", Tag=spec.name, Tooltip=hint);
            if isfield(spec, "si_unit")
                unit = fieldText(spec, "display_unit", string(spec.si_unit));
                unitControls{index} = uieditfield(inputGrid, "text", Value=unit, Tooltip="Input unit");
            else
                uilabel(inputGrid, Text="");
            end
        end
        runButton.Enable = "on";
    end

    function calculate(~, ~)
        clearResult();
        values = strings(numel(specs), 1);
        units = strings(size(values));
        for index = 1:numel(specs)
            values(index) = string(valueControls{index}.Value);
            if hasKind(specs{index}, "choice") && values(index) == "Select a value"
                values(index) = "";
            end
            if ~isempty(unitControls{index})
                units(index) = string(unitControls{index}.Value);
            end
        end
        descriptor = methods{selection.Value};
        try
            inputs = workbenchInputs(specs, values, units);
            result = civkit.call(descriptor.id, inputs, Version=descriptor.version);
            resultTable = civkit.outputTable(result);
            values = resultTable.Value;
            if ~iscell(values)
                values = num2cell(values);
            end
            formatted = cellfun(@(value) mat2str(value(:).', 15), values, UniformOutput=false);
            output.Data = [cellstr(resultTable.Output), formatted, cellstr(resultTable.Unit)];
            audit.Value = cellstr(splitlines(strjoin(auditText(result), newline)));
            setStatus("Calculation complete");
        catch failure
            clearResult();
            showError(failure);
        end
    end

    function clearResult()
        output.Data = cell(0, 3);
        audit.Value = {''};
    end

    function openDrawing(~, ~)
        [name, folder] = uigetfile({'*.dxf', 'DXF drawings'}, 'Open DXF drawing');
        if isequal(name, 0)
            return
        end
        csv = "";
        sourcePath = "";
        saveButton.Enable = "off";
        source.Text = " ";
        source.Tooltip = "";
        unitLabel.Text = " ";
        quantities.Data = cell(0, 4);
        findings.Data = cell(0, 5);
        try
            path = fullfile(folder, name);
            review = jsondecode(invoke("review", struct("path", path), true));
            [rows, units, issues] = drawingTables(review.report);
            quantities.Data = rows;
            findings.Data = issues;
            unitLabel.Text = units;
            source.Text = name;
            source.Tooltip = path;
            csv = string(review.csv);
            sourcePath = string(path);
            saveButton.Enable = "on";
            setStatus("Drawing reviewed");
        catch failure
            showError(failure);
        end
    end

    function exportSchedule(~, ~)
        [~, stem] = fileparts(sourcePath);
        [name, folder] = uiputfile({'*.csv', 'CSV schedule'}, 'Export schedule', stem + ".csv");
        if isequal(name, 0)
            return
        end
        try
            path = fullfile(folder, name);
            writeSchedule(path, csv);
            setStatus("CSV saved to " + string(path));
        catch failure
            showError(failure);
        end
    end

    function setStatus(message)
        status.Text = message;
        status.Tooltip = message;
    end

    function showError(failure)
        setStatus(failure.message);
        uialert(window, failure.message, "CivKit");
    end
end

function items = records(value)
% JSON decoding uses structs for homogeneous records and cells for mixed records.
    if isstruct(value)
        items = num2cell(value);
    elseif iscell(value)
        items = value;
    else
        items = {};
    end
end

function result = hasKind(item, kind)
    result = isfield(item, "kind") && string(item.kind) == kind;
end

function text = fieldText(item, name, fallback)
    text = fallback;
    if isfield(item, name) && ~isempty(item.(name))
        text = string(item.(name));
    end
end

function lines = auditText(result)
    lines = ["Trace (internal units)"; " "];
    steps = records(result.trace);
    for index = 1:numel(steps)
        step = steps{index};
        value = fieldText(step, "choice", "");
        if isfield(step, "value")
            value = string(sprintf("%.15g", step.value)) + " " + fieldText(step, "unit", "");
        end
        lines(end+1,1) = strtrim(string(step.step) + " = " + value);
        if isfield(step, "reference")
            lines(end+1,1) = "  " + string(step.reference);
        end
    end
    lines = [lines; " "; "Assumptions"; string(result.assumptions(:)); ...
        " "; "References"; string(result.references(:)); " "; "Warnings"];
    warnings = records(result.warnings);
    if isempty(warnings)
        lines(end+1,1) = "None";
    end
    for index = 1:numel(warnings)
        warning = warnings{index};
        lines(end+1,1) = string(warning.code) + ": " + string(warning.message);
    end
end

function [rows, unitsLabel, issues] = drawingTables(report)
    units = report.drawing.units;
    unitName = fieldText(units, "name", "drawing units");
    code = fieldText(units, "insunits", "not set");
    unitsLabel = "DXF $INSUNITS: " + code + " | Quantities in " + unitName;
    layers = records(report.layers);
    metrics = {
        'line_length', 'line';
        'arc_length', 'arc';
        'polyline_open_length', 'polyline_open';
        'polyline_closed_perimeter', 'polyline_closed';
        'polyline_closed_area', 'polyline_closed';
        'circle_circumference', 'circle';
        'circle_area', 'circle';
        'hatch_area', 'hatch'
    };
    rows = cell((9 + size(metrics, 1)) * numel(layers), 4);
    row = 0;
    for index = 1:numel(layers)
        layer = layers{index};
        names = fieldnames(layer.counts);
        for name = names.'
            value = layer.counts.(name{1});
            if value > 0
                row = row + 1;
                rows(row,:) = {layer.name, char(replace(string(name{1}), "_", " ")), value, 'count'};
            end
        end
        for metric = 1:size(metrics, 1)
            name = metrics{metric, 1};
            if layer.counts.(metrics{metric, 2}) > 0
                unit = unitName;
                if endsWith(name, "_area")
                    unit = unit + "^2";
                end
                row = row + 1;
                rows(row,:) = {layer.name, char(replace(string(name), "_", " ")), ...
                    layer.drawing_units.(name), char(unit)};
            end
        end
        if layer.omitted > 0
            row = row + 1;
            rows(row,:) = {layer.name, 'Omitted (partial layer)', layer.omitted, 'count'};
        end
    end
    rows = rows(1:row,:);
    notices = records(report.warnings);
    omitted = records(report.not_interpreted);
    issues = cell(numel(notices) + numel(omitted), 5);
    for index = 1:numel(notices)
        notice = notices{index};
        issues(index,:) = {notice.level, notice.code, ...
            char(fieldText(notice, "layer", "")), notice.count, notice.message};
    end
    for index = 1:numel(omitted)
        entry = omitted{index};
        message = replace(string(entry.where), "_", " ") + " | " + string(entry.type);
        issues(numel(notices)+index,:) = {'limit', 'Not interpreted', entry.layer, entry.count, char(message)};
    end
end
