import subprocess
import sys

base, head, rounds = sys.argv[1], sys.argv[2], int(sys.argv[3])
best = {"base": {}, "head": {}}
for turn in range(rounds):
    sides = [("base", base), ("head", head)]
    if turn % 2:
        sides.reverse()
    for side, path in sides:
        out = subprocess.run([path], check=True, stdout=subprocess.PIPE, text=True).stdout
        for line in out.splitlines()[2:]:
            key, time = (cell.strip() for cell in line.strip("|").split("|"))
            best[side][key] = min(best[side].get(key, float("inf")), float(time))

print(f"Least nanoseconds in {rounds} runs of each side, run in turn. Speed above 1 means the head is faster.")
print()
print("| Row | base | head | Speed |")
print("| --- | ---: | ---: | ---: |")
for key, new in best["head"].items():
    old = best["base"][key]
    print(f"| {key} | {old:.2f} | {new:.2f} | {old / new:.2f} |")
