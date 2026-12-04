function packagePath = buildCivKitToolbox(outputFolder)
%BUILDCIVKITTOOLBOX Build the CivKit MATLAB add-on without a Python bundle.
    arguments
        outputFolder (1,1) string = fullfile(pwd, "dist")
    end
    source = fileparts(mfilename("fullpath"));
    if ~isfolder(outputFolder)
        mkdir(outputFolder);
    end
    [ok, info] = fileattrib(outputFolder);
    if ~ok
        error("civkit:PackageOutput", "%s", info);
    end
    packagePath = fullfile(string(info.Name), "CivKit.mltbx");
    staging = tempname;
    mkdir(staging);
    cleanup = onCleanup(@()rmdir(staging, 's'));
    copyfile(fullfile(source, "+civkit"), fullfile(staging, "+civkit"));
    copyfile(fullfile(source, "CivKit.m"), staging);
    copyfile(fullfile(source, "gettingStarted.m"), staging);
    copyfile(fullfile(source, "README.md"), staging);
    copyfile(fullfile(source, "..", "..", "LICENSE"), staging);

    identifier = "b511cec0-043c-49ae-8b21-c14badc49e9f";
    opts = matlab.addons.toolbox.ToolboxOptions(staging, identifier);
    opts.ToolboxName = "CivKit";
    opts.ToolboxVersion = "0.1.0";
    opts.Summary = "Offline engineering calculations and read-only DXF review.";
    opts.MinimumMatlabRelease = "R2026a";
    opts.SupportedPlatforms.MatlabOnline = false;
    opts.ToolboxMatlabPath = staging;
    opts.AppGalleryFiles = fullfile(staging, "CivKit.m");
    opts.ToolboxGettingStartedGuide = fullfile(staging, "gettingStarted.m");
    opts.OutputFile = packagePath;
    matlab.addons.toolbox.packageToolbox(opts);
end
