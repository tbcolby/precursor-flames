"""Renode capture sequence for IFS Fractals (not yet run).

Run from xous-dev-toolkit:
    python3 scripts/renode_capture.py --app flames --script ../precursor-flames/capture.py

Contract: run(ctl, outdir) -> number of failed steps. The app is already launched.
"""
import os


def run(ctl, outdir) -> int:
    failures = 0

    def shot(name):
        nonlocal failures
        if not ctl.try_screenshot(os.path.join(outdir, name)):
            failures += 1

    ctl.sleep(3.0)
    shot("01_fern.png")
    ctl.inject_line("")                 # fall into it
    ctl.sleep(6.0)
    shot("02_falling.png")
    ctl.inject_key("n")                 # a new one, with a number from the TRNG
    ctl.sleep(4.0)
    shot("03_new.png")
    for _ in range(3):
        ctl.timed_key("Up", after=1.0)
    shot("04_bent.png")
    return failures
