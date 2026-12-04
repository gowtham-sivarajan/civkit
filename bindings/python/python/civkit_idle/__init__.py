"""Expose the CivKit Python API in IDLE's existing shell."""


class civkit_idle:
    """IDLE loads an extension class with the same name as its module."""

    def __init__(self, shell):
        self.interpreter = shell.interp
        self.transfer_path = self.interpreter.transfer_path
        self.interpreter.transfer_path = self._load_civkit

    def _load_civkit(self, *args, **kwargs):
        # IDLE transfers the import path on both startup and Restart Shell.
        self.transfer_path(*args, **kwargs)
        self.interpreter.runcommand(
            "try:\n"
            "    import civkit\n"
            "except ImportError as error:\n"
            "    print(f'CivKit could not load in this Python environment: {error}')\n"
        )

    def close(self):
        self.interpreter.transfer_path = self.transfer_path
