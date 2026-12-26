"""timings.py bench-binary out.json: run the benchmarks three times, one after another.

Writes {variant: middle median in microseconds} and prints how far the runs were apart.
"""
import json, os, re, subprocess, sys

UNITS = {'ns': 1e-3, 'µs': 1, 'ms': 1e3, 's': 1e6}


def medians(text):
    rows = re.findall(r'[├╰]─ (p\d_\w+)\s+(.*)', text)
    cells = {name: rest.split('│')[2].split() for name, rest in rows}
    return {name: float(value) * UNITS[unit] for name, (value, unit) in cells.items()}


def run(binary):
    done = subprocess.run([binary, '--bench'], capture_output=True, check=True)
    return medians(done.stdout.decode())


if __name__ == '__main__':
    print('load', *(f'{x:.1f}' for x in os.getloadavg()))
    runs = [run(sys.argv[1]) for _ in range(3)]
    times = {name: sorted(r[name] for r in runs) for name in runs[0]}
    if not times:
        sys.exit('no p1_/p2_ benchmarks found in the output')
    json.dump({name: round(t[1], 4) for name, t in times.items()}, open(sys.argv[2], 'w'), indent=1)
    for name, t in times.items():
        print(f'{name:24} {t[1]:12.3f} µs   spread {t[2] / t[0]:.2f}x')
