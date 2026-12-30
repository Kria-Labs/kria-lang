function fibonacci(n) {
  if (n <= 1) return n;
  return fibonacci(n - 1) + fibonacci(n - 2);
}

function run(workload, n) {
  switch (workload) {
    case "arithmetic": {
      let result = 0;
      for (let i = 0; i < n; i++) result = result + i * 3 + 1;
      return result;
    }
    case "branching": {
      let count = 0;
      for (let i = 0; i < n; i++) count += i < n / 2 ? 1 : 2;
      return count;
    }
    case "nested-loops": {
      let sum = 0;
      for (let i = 0; i < n; i++)
        for (let j = 0; j < n; j++) sum = sum + i + j;
      return sum;
    }
    case "function-calls": {
      const add = (a, b) => a + b;
      let sum = 0;
      for (let i = 0; i < n; i++) sum += add(i, 3);
      return sum;
    }
    case "recursion": {
      let sum = 0;
      for (let i = 0; i < n; i++) sum += fibonacci(i);
      return sum;
    }
    case "closures": {
      const createMultiplier = (factor) => (value) => value * factor;
      const multiply = createMultiplier(3);
      let sum = 0;
      for (let i = 0; i < n; i++) sum += multiply(i);
      return sum;
    }
    case "arrays": {
      const values = [];
      for (let i = 0; i < n; i++) values.push(i);
      let sum = 0;
      for (const value of values) sum += value;
      return sum;
    }
    case "objects": {
      const item = { a: 0, b: 1, c: 3 };
      let sum = 0;
      for (let i = 0; i < n; i++) {
        item.a++;
        item.b++;
        sum += item.a + item.b + item.c;
      }
      return sum;
    }
    case "strings": {
      let text = "";
      for (let i = 0; i < n; i++) text += "x";
      return text === "" ? 0 : n;
    }
    case "math-trig": {
      let acc = 0.0;
      for (let i = 0; i < n; i++) {
        const x = i * 0.001;
        acc += Math.sin(x) + Math.cos(x) + Math.atan2(x, 1.5) + Math.hypot(x, 2.0);
      }
      return Math.floor(acc);
    }
    case "math-exp-log": {
      let acc = 0.0;
      for (let i = 1; i <= n; i++) {
        const x = (i % 1000) * 0.01 + 1.0;
        acc += Math.sqrt(x) + Math.cbrt(x) + Math.exp(x * 0.1) + Math.log(x) + Math.log2(x) + Math.log10(x) + Math.pow(x, 1.5);
      }
      return Math.floor(acc);
    }
    case "math-rounding-utils": {
      let acc = 0.0;
      for (let i = 0; i < n; i++) {
        const x = (i % 200) * 0.173 - 15.0;
        const sign = x > 0 ? 1 : x < 0 ? -1 : 0;
        const clamped = x < -10.0 ? -10.0 : x > 10.0 ? 10.0 : x;
        acc += Math.abs(x) + Math.floor(x) + Math.ceil(x) + Math.round(x) + Math.trunc(x) + sign + clamped + (0.0 + (10.0 - 0.0) * 0.25);
      }
      return Math.floor(acc);
    }
    case "modulo-branch": {
      let acc = 0;
      for (let i = 1; i <= n; i++) {
        if (i % 15 === 0) acc += 3;
        else if (i % 3 === 0) acc += 1;
        else if (i % 5 === 0) acc += 2;
        else acc += i % 7;
      }
      return acc;
    }
    case "vec2-physics": {
      let x = 1.0, y = 2.0, vx = 0.3, vy = -0.2, acc = 0.0;
      for (let i = 0; i < n; i++) {
        x = Math.min(100.0, Math.max(-100.0, x + vx));
        y = Math.min(100.0, Math.max(-100.0, y + vy));
        acc += Math.hypot(x, y);
        const tx = x > 10.0 ? -0.3 : 0.3;
        const ty = y > 10.0 ? -0.2 : 0.2;
        vx = vx + (tx - vx) * 0.01;
        vy = vy + (ty - vy) * 0.01;
      }
      return Math.floor(acc);
    }
    case "string-split-join": {
      const csv = "  Alpha, Beta ,gamma, Delta ,epsilon  ";
      let acc = 0;
      for (let i = 0; i < n; i++) {
        const cleaned = csv.split(",").map((p) => p.trim().toLowerCase());
        const joined = cleaned.join("-");
        acc += joined.length;
      }
      return acc;
    }
    case "string-search-count": {
      const text = "kria language bench kria runtime kria jit kria vm kria";
      let acc = 0;
      for (let i = 0; i < n; i++) {
        let count = 0;
        let pos = 0;
        while ((pos = text.indexOf("kria", pos)) !== -1) {
          count++;
          pos += 4;
        }
        acc += count;
        if (text.includes("runtime")) acc += 1;
        if (text.startsWith("kria")) acc += 1;
        if (text.endsWith("kria")) acc += 1;
        acc += text.indexOf("bench");
        acc += text.lastIndexOf("kria");
      }
      return acc;
    }
    case "string-replace": {
      const text = "foo bar foo baz foo qux foo";
      let acc = 0;
      for (let i = 0; i < n; i++) {
        const a = text.replaceAll("foo", "hello");
        const b = a.replace("hello", "world");
        acc += b.length;
      }
      return acc;
    }
    case "string-utf8-slice": {
      const text = "çğıöşü-merhaba-dünya-ÇĞİÖŞÜ";
      const textLen = [...text].length;
      let acc = 0;
      for (let i = 0; i < n; i++) {
        const s = [...text].slice(2, 12).join("");
        const cs = [...s];
        acc += textLen + [...s].length + cs.length;
      }
      return acc;
    }
    case "string-repeat-build": {
      let acc = 0;
      for (let i = 0; i < n; i++) {
        const k = i % 7;
        const r = "kria-".repeat(k + 1);
        let count = 0;
        let pos = 0;
        while ((pos = r.indexOf("kria", pos)) !== -1) {
          count++;
          pos += 4;
        }
        acc += r.length + count;
      }
      return acc;
    }
    default:
      throw new Error(`Unknown workload: ${workload}`);
  }
}

const [workload, rawIterations] = process.argv.slice(2);
const iterations = Number(rawIterations);
if (!workload || !Number.isSafeInteger(iterations) || iterations <= 0) {
  throw new Error("Usage: node.js <workload> <positive-iterations>");
}
const started = process.hrtime.bigint();
const result = run(workload, iterations);
const elapsedNs = process.hrtime.bigint() - started;
console.log(result);
console.error(`BENCH_EXECUTION_NS=${elapsedNs}`);
