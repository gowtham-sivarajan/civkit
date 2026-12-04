# Provenance: First drafted by OpenAI Codex (GPT-6, runtime model ID unavailable), 2026-12-03 16:55 IST.
"""Run a MATLAB request through the public CivKit Python API."""

import json


def _encode(value):
    return json.dumps(value, ensure_ascii=False, allow_nan=False)


def _failure(code, message, **extra):
    return _encode({"ok": False, "code": code, "message": message, **extra})


def _call(api, action, request):
    if action == "call":
        return api.call(
            request["id"],
            version=request.get("version"),
            output_units=request["output_units"],
            **request["inputs"],
        ).to_dict()
    if action == "list":
        return api.list()
    if action == "describe":
        return api.describe(request["id"], request.get("version"))
    if action == "version":
        return api.version()
    if action == "analyze":
        return api.drawing.analyze(request["path"], detail=request["detail"])
    if action == "review":
        with open(request["path"], "rb") as source:
            # Match the drawing engine's input-size limit.
            snapshot = source.read((256 << 20) + 1)
        return {
            "report": api.drawing.analyze(snapshot, detail="layer"),
            "csv": api.drawing.schedule_csv(snapshot),
        }
    if action == "schedule":
        return api.drawing.schedule_csv(request["path"])
    raise ValueError(f"Unknown CivKit MATLAB operation: {action}")


def _run(action, payload):
    try:
        import civkit
    except ImportError as error:
        return _failure(
            "PythonPackage",
            f"Could not import CivKit in MATLAB's Python environment. Install a matching CivKit wheel. {error}",
        )

    request = json.loads(payload)
    try:
        result = _call(civkit, action, request)
    except civkit.CivKitError as error:
        return _failure(error.code, str(error), details=_encode(error.errors))
    except KeyError as error:
        if action != "describe":
            raise
        return _failure("UnknownDescriptor", f"No CivKit descriptor for {error}.")
    except OSError as error:
        return _failure("DrawingIO", str(error))

    value = result if action == "schedule" else _encode(result)
    return _encode({"ok": True, "value": value, "disclaimer": civkit.DISCLAIMER})


# MATLAB supplies these variables to the script through pyrunfile.
reply = _run(str(operation), str(request_json))
