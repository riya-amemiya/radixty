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
            key, *rates = (cell.strip() for cell in line.strip("|").split("|"))
            old = best[side].get(key, [0] * len(rates))
            best[side][key] = [max(pair) for pair in zip(old, map(int, rates))]

print(f"Best MiB/s of {rounds} runs of each side, run in turn. Speed above 1 means the head is faster.")
print()
print("| Row | base | head | Speed | base64 `STANDARD` | base64 `Simd` |")
print("| --- | --- | --- | --- | --- | --- |")
for key, (new, *others) in best["head"].items():
    old = best["base"][key][0]
    print(f"| {key} | {old} | {new} | {new / old:.2f} | {' | '.join(map(str, others))} |")
