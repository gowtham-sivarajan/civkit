"""JSON transport to the installed CivKit Python package."""

import json
import sys


def main():
    try:
        import civkit
    except ImportError as error:
        raise RuntimeError(f"Install the CivKit wheel in the selected Python environment. {error}") from error

    message = json.load(sys.stdin)
    if message["operation"] == "catalog":
        return {
            "version": civkit.version(),
            "disclaimer": civkit.DISCLAIMER,
            "calculations": civkit.list(),
        }
    if message["operation"] == "calculate":
        request = message["request"]
        return civkit.call(
            request["id"],
            version=request.get("version"),
            output_units=request.get("output_units"),
            **request["inputs"],
        ).to_dict()
    raise ValueError("Unknown CivKit operation.")


try:
    print(json.dumps({"value": main()}, allow_nan=False))
except Exception as error:
    print(json.dumps({"error": str(error)}))
