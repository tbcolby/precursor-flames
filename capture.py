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

    shot("01_gallery.png")
    ctl.inject_line("")                 # Enter: render the Barnsley fern
    ctl.sleep(1.0)
    shot("02_rendering.png")
    ctl.sleep(8.0)
    shot("03_fern_done.png")
    ctl.timed_key("BackSpace", after=1.0)   # back to the gallery
    ctl.timed_key("Down", after=0.5)
    ctl.inject_line("")                 # Sierpinski triangle
    ctl.sleep(8.0)
    shot("04_triangle.png")
    return failures
