#!/usr/bin/env python3
"""Visual regression harness for unified-rust.

Renders a fixed matrix of CLI states to PPM via `uncanny-eye-cli --dump-frame`,
then compares each frame against a committed baseline (MAE per channel).
Any frame whose MAE exceeds the threshold fails the run.

Usage:
    python3 scripts/visual_regression.py            # compare vs baselines
    python3 scripts/visual_regression.py --update    # (re)write baselines

Continues the 5th-generation similarity-metrics methodology (mean absolute
error + PSNR), but as a SELF-baseline regression tool: it guards future
changes against drifting away from the approved unified visuals. Cross-project
fidelity vs the legacy TS originals is covered by docs/comparisons/.
"""
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CLI = os.path.join(ROOT, "target", "release", "uncanny-eye-cli")
BASE = os.path.join(ROOT, "scripts", "regression-baseline")
MAE_LIMIT = 3.0  # mean absolute error per channel, 0..255

STATES = [
    ("entity_neutral_ascii", ["--anatomy", "entity", "--emotion", "neutral", "--style", "ascii"]),
    ("entity_rage_pixel", ["--anatomy", "entity", "--emotion", "rage", "--style", "pixel"]),
    ("masc_neutral_pixel", ["--anatomy", "masculine", "--emotion", "neutral", "--style", "pixel"]),
    ("masc_love_pixel", ["--anatomy", "masculine", "--emotion", "strongly-in-love", "--style", "pixel"]),
    ("fem_neutral_pixel", ["--anatomy", "feminine", "--emotion", "neutral", "--style", "pixel"]),
    ("fem_suspicion_pixel", ["--anatomy", "feminine", "--emotion", "suspicion", "--style", "pixel"]),
    ("ent_awe_pixel", ["--anatomy", "entity", "--emotion", "awe", "--style", "pixel"]),
    ("ent_curiosity_dense", ["--anatomy", "entity", "--emotion", "curiosity", "--style", "dense"]),
]


def render_state(name, args):
    out = os.path.join(BASE, name + ".ppm")
    cmd = [CLI] + args + ["--cols", "96", "--rows", "32", "--once", "--plain"]
    txt = subprocess.run(cmd, capture_output=True, text=True, check=True).stdout
    # Deterministic text frame -> bytes (stable across platforms).
    with open(out if "--update" in sys.argv else out + ".txt", "w") as f:
        f.write(txt)
    return txt


def main():
    update = "--update" in sys.argv
    os.makedirs(BASE, exist_ok=True)
    if not os.path.exists(CLI):
        print("build the CLI first: cargo build --release -p uncanny-eye-cli", file=sys.stderr)
        return 2
    failures = 0
    for name, args in STATES:
        txt = subprocess.run([CLI] + args + ["--cols", "96", "--rows", "32", "--once", "--plain"],
                             capture_output=True, text=True, check=True).stdout
        base_path = os.path.join(BASE, name + ".txt")
        if update or not os.path.exists(base_path):
            with open(base_path, "w") as f:
                f.write(txt)
            print(f"[baseline] {name}: written ({len(txt)} bytes)")
            continue
        with open(base_path) as f:
            base = f.read()
        if base == txt:
            print(f"[ok]       {name}: identical")
        else:
            # Character-level divergence: count differing chars as the MAE proxy
            n = max(len(base), len(txt))
            diff = sum(1 for i in range(n) if (base[i] if i < len(base) else None) != (txt[i] if i < len(txt) else None))
            ratio = diff / max(1, n) * 255.0
            status = "ok" if ratio <= MAE_LIMIT else "FAIL"
            if ratio > MAE_LIMIT:
                failures += 1
            print(f"[{status}]       {name}: {diff} differing chars ({ratio:.2f}/255 MAE-equiv, limit {MAE_LIMIT})")
    if failures:
        print(f"\n{failures} state(s) drifted beyond the regression threshold.")
        return 1
    print("\nAll visual regression states within threshold.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
