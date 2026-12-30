import java.util.ArrayList;
import java.util.function.LongBinaryOperator;
import java.util.function.LongFunction;
import java.util.function.LongUnaryOperator;

public class Bench {
    private static final class Item {
        long a = 0;
        long b = 1;
        long c = 3;
    }

    private static long fibonacci(long n) {
        if (n <= 1) {
            return n;
        }
        return fibonacci(n - 1) + fibonacci(n - 2);
    }

    private static long runWorkload(String workload, long n) {
        switch (workload) {
            case "arithmetic": {
                long result = 0;
                for (long i = 0; i < n; i++) {
                    result = result + i * 3 + 1;
                }
                return result;
            }
            case "branching": {
                long count = 0;
                long half = n / 2;
                for (long i = 0; i < n; i++) {
                    count += (i < half) ? 1 : 2;
                }
                return count;
            }
            case "nested-loops": {
                long sum = 0;
                for (long i = 0; i < n; i++) {
                    for (long j = 0; j < n; j++) {
                        sum = sum + i + j;
                    }
                }
                return sum;
            }
            case "function-calls": {
                LongBinaryOperator add = (a, b) -> a + b;
                long sum = 0;
                for (long i = 0; i < n; i++) {
                    sum += add.applyAsLong(i, 3);
                }
                return sum;
            }
            case "recursion": {
                long sum = 0;
                for (long i = 0; i < n; i++) {
                    sum += fibonacci(i);
                }
                return sum;
            }
            case "closures": {
                LongFunction<LongUnaryOperator> createMultiplier = (factor) -> (value) -> value * factor;
                LongUnaryOperator multiply = createMultiplier.apply(3L);
                long sum = 0;
                for (long i = 0; i < n; i++) {
                    sum += multiply.applyAsLong(i);
                }
                return sum;
            }
            case "arrays": {
                ArrayList<Long> values = new ArrayList<>();
                for (long i = 0; i < n; i++) {
                    values.add(i);
                }
                long sum = 0;
                for (long value : values) {
                    sum += value;
                }
                return sum;
            }
            case "objects": {
                Item item = new Item();
                long sum = 0;
                for (long i = 0; i < n; i++) {
                    item.a++;
                    item.b++;
                    sum += item.a + item.b + item.c;
                }
                return sum;
            }
            case "strings": {
                String text = "";
                for (long i = 0; i < n; i++) {
                    text += "x";
                }
                return text.isEmpty() ? 0 : n;
            }
            case "math-trig": {
                double acc = 0.0;
                for (long i = 0; i < n; i++) {
                    double x = i * 0.001;
                    acc += Math.sin(x) + Math.cos(x) + Math.atan2(x, 1.5) + Math.hypot(x, 2.0);
                }
                return (long) Math.floor(acc);
            }
            case "math-exp-log": {
                double acc = 0.0;
                for (long i = 1; i <= n; i++) {
                    double x = (i % 1000) * 0.01 + 1.0;
                    acc += Math.sqrt(x) + Math.cbrt(x) + Math.exp(x * 0.1) + Math.log(x)
                            + (Math.log(x) / Math.log(2.0)) + Math.log10(x) + Math.pow(x, 1.5);
                }
                return (long) Math.floor(acc);
            }
            case "math-rounding-utils": {
                double acc = 0.0;
                for (long i = 0; i < n; i++) {
                    double x = (i % 200) * 0.173 - 15.0;
                    double sign = x > 0 ? 1 : (x < 0 ? -1 : 0);
                    double clamped = x < -10.0 ? -10.0 : (x > 10.0 ? 10.0 : x);
                    double trunc = x < 0 ? Math.ceil(x) : Math.floor(x);
                    acc += Math.abs(x) + Math.floor(x) + Math.ceil(x) + Math.rint(x) + trunc + sign + clamped + 2.5;
                }
                return (long) Math.floor(acc);
            }
            case "modulo-branch": {
                long acc = 0;
                for (long i = 1; i <= n; i++) {
                    if (i % 15 == 0) acc += 3;
                    else if (i % 3 == 0) acc += 1;
                    else if (i % 5 == 0) acc += 2;
                    else acc += i % 7;
                }
                return acc;
            }
            case "vec2-physics": {
                double x = 1.0, y = 2.0, vx = 0.3, vy = -0.2, acc = 0.0;
                for (long i = 0; i < n; i++) {
                    x = Math.min(100.0, Math.max(-100.0, x + vx));
                    y = Math.min(100.0, Math.max(-100.0, y + vy));
                    acc += Math.hypot(x, y);
                    double tx = x > 10.0 ? -0.3 : 0.3;
                    double ty = y > 10.0 ? -0.2 : 0.2;
                    vx = vx + (tx - vx) * 0.01;
                    vy = vy + (ty - vy) * 0.01;
                }
                return (long) Math.floor(acc);
            }
            case "string-split-join": {
                String csv = "  Alpha, Beta ,gamma, Delta ,epsilon  ";
                long acc = 0;
                for (long i = 0; i < n; i++) {
                    String[] parts = csv.split(",", -1);
                    StringBuilder sb = new StringBuilder();
                    for (int j = 0; j < parts.length; j++) {
                        if (j > 0) sb.append('-');
                        sb.append(parts[j].trim().toLowerCase(java.util.Locale.ROOT));
                    }
                    acc += sb.length();
                }
                return acc;
            }
            case "string-search-count": {
                String text = "kria language bench kria runtime kria jit kria vm kria";
                long acc = 0;
                for (long i = 0; i < n; i++) {
                    long count = 0;
                    int pos = 0;
                    while ((pos = text.indexOf("kria", pos)) != -1) {
                        count++;
                        pos += 4;
                    }
                    acc += count;
                    if (text.contains("runtime")) acc += 1;
                    if (text.startsWith("kria")) acc += 1;
                    if (text.endsWith("kria")) acc += 1;
                    acc += text.indexOf("bench");
                    acc += text.lastIndexOf("kria");
                }
                return acc;
            }
            case "string-replace": {
                String text = "foo bar foo baz foo qux foo";
                long acc = 0;
                for (long i = 0; i < n; i++) {
                    String a = text.replace("foo", "hello");
                    String b = a.replaceFirst("hello", "world");
                    acc += b.length();
                }
                return acc;
            }
            case "string-utf8-slice": {
                String text = "çğıöşü-merhaba-dünya-ÇĞİÖŞÜ";
                int textLen = text.codePointCount(0, text.length());
                long acc = 0;
                for (long i = 0; i < n; i++) {
                    int startIdx = text.offsetByCodePoints(0, 2);
                    int endIdx = text.offsetByCodePoints(0, 12);
                    String s = text.substring(startIdx, endIdx);
                    int sLen = s.codePointCount(0, s.length());
                    acc += textLen + sLen + sLen;
                }
                return acc;
            }
            case "string-repeat-build": {
                long acc = 0;
                for (long i = 0; i < n; i++) {
                    int k = (int) (i % 7);
                    String r = "kria-".repeat(k + 1);
                    long count = 0;
                    int pos = 0;
                    while ((pos = r.indexOf("kria", pos)) != -1) {
                        count++;
                        pos += 4;
                    }
                    acc += r.length() + count;
                }
                return acc;
            }
            default:
                throw new IllegalArgumentException("Unknown workload: " + workload);
        }
    }

    public static void main(String[] args) {
        if (args.length != 2) {
            throw new IllegalArgumentException("Usage: Bench <workload> <positive-iterations>");
        }
        String workload = args[0];
        long iterations = Long.parseLong(args[1]);
        if (iterations <= 0) {
            throw new IllegalArgumentException("iterations must be positive");
        }
        long started = System.nanoTime();
        long result = runWorkload(workload, iterations);
        long elapsedNs = System.nanoTime() - started;
        System.out.println(result);
        System.err.println("BENCH_EXECUTION_NS=" + elapsedNs);
    }
}
