"""Shared by the temporary scripts of this branch: the parity runner of the checkout, as a module."""
import os, sys
from pathlib import Path
ROOT = Path.cwd().resolve()
sys.path.insert(0, str(ROOT / "scripts"))
import parity as P

def context(scratch, jobs):
    perry, _ = P.check_toolchain(ROOT, "fast", [])
    return {"root": ROOT, "mode": "fast", "perry": perry, "node": "node", "jobs": jobs, "times": {},
            "load": None, "scratch": str(scratch), "ports": {}}
