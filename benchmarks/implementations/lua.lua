local function fibonacci(n)
  if n <= 1 then
    return n
  end
  return fibonacci(n - 1) + fibonacci(n - 2)
end

local function run_workload(workload, n)
  if workload == "arithmetic" then
    local result = 0
    for i = 0, n - 1 do
      result = result + i * 3 + 1
    end
    return result
  elseif workload == "branching" then
    local count = 0
    local half = n // 2
    for i = 0, n - 1 do
      if i < half then
        count = count + 1
      else
        count = count + 2
      end
    end
    return count
  elseif workload == "nested-loops" then
    local total = 0
    for i = 0, n - 1 do
      for j = 0, n - 1 do
        total = total + i + j
      end
    end
    return total
  elseif workload == "function-calls" then
    local function add(a, b)
      return a + b
    end
    local total = 0
    for i = 0, n - 1 do
      total = total + add(i, 3)
    end
    return total
  elseif workload == "recursion" then
    local total = 0
    for i = 0, n - 1 do
      total = total + fibonacci(i)
    end
    return total
  elseif workload == "closures" then
    local function create_multiplier(factor)
      return function(value)
        return value * factor
      end
    end
    local multiply = create_multiplier(3)
    local total = 0
    for i = 0, n - 1 do
      total = total + multiply(i)
    end
    return total
  elseif workload == "arrays" then
    local values = {}
    for i = 0, n - 1 do
      values[#values + 1] = i
    end
    local total = 0
    for i = 1, #values do
      total = total + values[i]
    end
    return total
  elseif workload == "objects" then
    local item = { a = 0, b = 1, c = 3 }
    local total = 0
    for _ = 0, n - 1 do
      item.a = item.a + 1
      item.b = item.b + 1
      total = total + item.a + item.b + item.c
    end
    return total
  elseif workload == "strings" then
    local text = ""
    for _ = 0, n - 1 do
      text = text .. "x"
    end
    if text == "" then
      return 0
    end
    return n
  else
    error("Unknown workload: " .. tostring(workload))
  end
end

local workload = arg[1]
local iterations = tonumber(arg[2])
if not workload or not iterations or iterations <= 0 or iterations % 1 ~= 0 then
  error("Usage: lua.lua <workload> <positive-iterations>")
end

local started = os.clock()
local result = run_workload(workload, iterations)
local elapsed_ns = math.max(0, math.floor((os.clock() - started) * 1e9))
print(string.format("%d", result))
io.stderr:write(string.format("BENCH_EXECUTION_NS=%d\n", elapsed_ns))
