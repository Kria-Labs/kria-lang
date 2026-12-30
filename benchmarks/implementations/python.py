import math
import sys
from time import perf_counter_ns


def fibonacci(n):
    if n <= 1:
        return n
    return fibonacci(n - 1) + fibonacci(n - 2)


def run(workload, n):
    if workload == "arithmetic":
        result = 0
        for i in range(n):
            result = result + i * 3 + 1
        return result
    if workload == "branching":
        count = 0
        for i in range(n):
            count += 1 if i < n / 2 else 2
        return count
    if workload == "nested-loops":
        total = 0
        for i in range(n):
            for j in range(n):
                total = total + i + j
        return total
    if workload == "function-calls":
        def add(a, b):
            return a + b

        total = 0
        for i in range(n):
            total += add(i, 3)
        return total
    if workload == "recursion":
        total = 0
        for i in range(n):
            total += fibonacci(i)
        return total
    if workload == "closures":
        def create_multiplier(factor):
            return lambda value: value * factor

        multiply = create_multiplier(3)
        total = 0
        for i in range(n):
            total += multiply(i)
        return total
    if workload == "arrays":
        values = []
        for i in range(n):
            values.append(i)
        total = 0
        for value in values:
            total += value
        return total
    if workload == "objects":
        item = {"a": 0, "b": 1, "c": 3}
        total = 0
        for _ in range(n):
            item["a"] += 1
            item["b"] += 1
            total += item["a"] + item["b"] + item["c"]
        return total
    if workload == "strings":
        text = ""
        for _ in range(n):
            text += "x"
        return 0 if text == "" else n
    if workload == "math-trig":
        acc = 0.0
        for i in range(n):
            x = i * 0.001
            acc += math.sin(x) + math.cos(x) + math.atan2(x, 1.5) + math.hypot(x, 2.0)
        return int(math.floor(acc))
    if workload == "math-exp-log":
        acc = 0.0
        for i in range(1, n + 1):
            x = (i % 1000) * 0.01 + 1.0
            acc += math.sqrt(x) + math.cbrt(x) + math.exp(x * 0.1) + math.log(x) + math.log2(x) + math.log10(x) + math.pow(x, 1.5)
        return int(math.floor(acc))
    if workload == "math-rounding-utils":
        acc = 0.0
        for i in range(n):
            x = (i % 200) * 0.173 - 15.0
            sign = 1 if x > 0 else (-1 if x < 0 else 0)
            clamped = -10.0 if x < -10.0 else (10.0 if x > 10.0 else x)
            acc += abs(x) + math.floor(x) + math.ceil(x) + round(x) + math.trunc(x) + sign + clamped + (0.0 + (10.0 - 0.0) * 0.25)
        return int(math.floor(acc))
    if workload == "modulo-branch":
        acc = 0
        for i in range(1, n + 1):
            if i % 15 == 0:
                acc += 3
            elif i % 3 == 0:
                acc += 1
            elif i % 5 == 0:
                acc += 2
            else:
                acc += i % 7
        return acc
    if workload == "vec2-physics":
        x, y, vx, vy, acc = 1.0, 2.0, 0.3, -0.2, 0.0
        for _ in range(n):
            x = min(100.0, max(-100.0, x + vx))
            y = min(100.0, max(-100.0, y + vy))
            acc += math.hypot(x, y)
            tx = -0.3 if x > 10.0 else 0.3
            ty = -0.2 if y > 10.0 else 0.2
            vx = vx + (tx - vx) * 0.01
            vy = vy + (ty - vy) * 0.01
        return int(math.floor(acc))
    if workload == "string-split-join":
        csv = "  Alpha, Beta ,gamma, Delta ,epsilon  "
        acc = 0
        for _ in range(n):
            cleaned = [p.strip().lower() for p in csv.split(",")]
            joined = "-".join(cleaned)
            acc += len(joined)
        return acc
    if workload == "string-search-count":
        text = "kria language bench kria runtime kria jit kria vm kria"
        acc = 0
        for _ in range(n):
            acc += text.count("kria")
            if "runtime" in text:
                acc += 1
            if text.startswith("kria"):
                acc += 1
            if text.endswith("kria"):
                acc += 1
            acc += text.find("bench")
            acc += text.rfind("kria")
        return acc
    if workload == "string-replace":
        text = "foo bar foo baz foo qux foo"
        acc = 0
        for _ in range(n):
            a = text.replace("foo", "hello")
            b = a.replace("hello", "world", 1)
            acc += len(b)
        return acc
    if workload == "string-utf8-slice":
        text = "çğıöşü-merhaba-dünya-ÇĞİÖŞÜ"
        acc = 0
        for _ in range(n):
            s = text[2:12]
            cs = list(s)
            acc += len(text) + len(s) + len(cs)
        return acc
    if workload == "string-repeat-build":
        acc = 0
        for i in range(n):
            k = i % 7
            r = "kria-" * (k + 1)
            acc += len(r) + r.count("kria")
        return acc
    raise ValueError(f"Unknown workload: {workload}")


if len(sys.argv) != 3:
    raise SystemExit("Usage: python.py <workload> <positive-iterations>")
iterations = int(sys.argv[2])
if iterations <= 0:
    raise SystemExit("iterations must be positive")
started = perf_counter_ns()
result = run(sys.argv[1], iterations)
elapsed_ns = perf_counter_ns() - started
print(result)
print(f"BENCH_EXECUTION_NS={elapsed_ns}", file=sys.stderr)
