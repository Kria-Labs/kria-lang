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
