"""Launch IDLE with CivKit enabled for this session."""

import sys


def main():
    from idlelib import pyshell
    from idlelib.config import idleConf

    # Register defaults in memory so the launcher leaves the IDLE profile alone.
    config = idleConf.defaultCfg["extensions"]
    config.read_string("[civkit_idle]\nenable=True\nenable_editor=False\nenable_shell=True\n")
    sys.argv[1:1] = ["-i"]
    pyshell.main()


if __name__ == "__main__":
    main()
