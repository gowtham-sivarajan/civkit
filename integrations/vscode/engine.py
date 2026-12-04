# Provenance: OpenAI Codex (GPT-6, runtime model ID unavailable), last edited 2026-12-04 23:18 IST.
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
        try:
            return civkit.call(
                request["id"],
                version=request.get("version"),
                output_units=request.get("output_units"),
                **request["inputs"],
            ).to_dict()
        except civkit.CivKitError as error:
            if message.get("worksheet"):
                return {"errors": error.errors}
            raise
    raise ValueError("Unknown CivKit operation.")


try:
    print(json.dumps({"value": main()}, allow_nan=False))
except Exception as error:
    print(json.dumps({"error": str(error)}))
