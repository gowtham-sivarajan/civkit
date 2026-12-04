function writeSchedule(path, csv)
%WRITESCHEDULE Save the engine's UTF-8 CSV bytes and line endings.
    [folder, ~, extension] = fileparts(path);
    if ~strcmpi(extension, ".csv") || isfolder(path)
        error("civkit:ExportType", "Choose a file ending in .csv.");
    end
    temporaryPath = tempname(folder);
    cleanup = onCleanup(@()removeTemporaryFile(temporaryPath));
    [file, reason] = fopen(temporaryPath, "wb");
    if file < 0
        error("civkit:ExportOpen", "%s", reason);
    end
    try
        bytes = unicode2native(char(csv), "UTF-8");
        count = fwrite(file, bytes, "uint8");
    catch failure
        fclose(file);
        rethrow(failure);
    end
    closed = fclose(file);
    if count ~= numel(bytes) || closed ~= 0
        error("civkit:ExportWrite", "Could not finish writing the CSV schedule.");
    end
    [ok, reason] = movefile(temporaryPath, path);
    if ~ok
        error("civkit:ExportMove", "%s", reason);
    end
end

function removeTemporaryFile(path)
    if isfile(path)
        delete(path);
    end
end
