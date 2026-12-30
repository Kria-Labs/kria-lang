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
  elseif workload == "math-trig" then
    local acc = 0.0
    for i = 0, n - 1 do
      local x = i * 0.001
      acc = acc + math.sin(x) + math.cos(x) + math.atan(x, 1.5) + math.sqrt(x * x + 4.0)
    end
    return math.floor(acc)
  elseif workload == "math-exp-log" then
    local acc = 0.0
    local ln2 = math.log(2.0)
    local ln10 = math.log(10.0)
    for i = 1, n do
      local x = (i % 1000) * 0.01 + 1.0
      acc = acc + math.sqrt(x) + (x ^ (1.0 / 3.0)) + math.exp(x * 0.1) + math.log(x) + (math.log(x) / ln2) + (math.log(x) / ln10) + (x ^ 1.5)
    end
    return math.floor(acc)
  elseif workload == "math-rounding-utils" then
    local acc = 0.0
    for i = 0, n - 1 do
      local x = (i % 200) * 0.173 - 15.0
      local sign = x > 0 and 1 or (x < 0 and -1 or 0)
      local clamped = x < -10.0 and -10.0 or (x > 10.0 and 10.0 or x)
      local r = x >= 0 and math.floor(x + 0.5) or math.ceil(x - 0.5)
      local tr = x >= 0 and math.floor(x) or math.ceil(x)
      acc = acc + math.abs(x) + math.floor(x) + math.ceil(x) + r + tr + sign + clamped + 2.5
    end
    return math.floor(acc)
  elseif workload == "modulo-branch" then
    local acc = 0
    for i = 1, n do
      if i % 15 == 0 then
        acc = acc + 3
      elseif i % 3 == 0 then
        acc = acc + 1
      elseif i % 5 == 0 then
        acc = acc + 2
      else
        acc = acc + (i % 7)
      end
    end
    return acc
  elseif workload == "vec2-physics" then
    local x, y, vx, vy, acc = 1.0, 2.0, 0.3, -0.2, 0.0
    for _ = 0, n - 1 do
      x = x + vx
      if x < -100.0 then x = -100.0 elseif x > 100.0 then x = 100.0 end
      y = y + vy
      if y < -100.0 then y = -100.0 elseif y > 100.0 then y = 100.0 end
      acc = acc + math.sqrt(x * x + y * y)
      local tx = x > 10.0 and -0.3 or 0.3
      local ty = y > 10.0 and -0.2 or 0.2
      vx = vx + (tx - vx) * 0.01
      vy = vy + (ty - vy) * 0.01
    end
    return math.floor(acc)
  elseif workload == "string-split-join" then
    local csv = "  Alpha, Beta ,gamma, Delta ,epsilon  "
    local acc = 0
    for _ = 0, n - 1 do
      local parts = {}
      local pos = 1
      while true do
        local s, e = string.find(csv, ",", pos, true)
        if not s then
          parts[#parts + 1] = string.lower(string.match(string.sub(csv, pos), "^%s*(.-)%s*$"))
          break
        end
        parts[#parts + 1] = string.lower(string.match(string.sub(csv, pos, s - 1), "^%s*(.-)%s*$"))
        pos = e + 1
      end
      local joined = table.concat(parts, "-")
      acc = acc + #joined
    end
    return acc
  elseif workload == "string-search-count" then
    local text = "kria language bench kria runtime kria jit kria vm kria"
    local acc = 0
    for _ = 0, n - 1 do
      local count = 0
      local pos = 1
      local last = -1
      while true do
        local s, e = string.find(text, "kria", pos, true)
        if not s then break end
        count = count + 1
        last = s - 1
        pos = e + 1
      end
      acc = acc + count
      if string.find(text, "runtime", 1, true) then acc = acc + 1 end
      if string.sub(text, 1, 4) == "kria" then acc = acc + 1 end
      if string.sub(text, -4) == "kria" then acc = acc + 1 end
      local b = string.find(text, "bench", 1, true)
      if b then acc = acc + (b - 1) end
      acc = acc + last
    end
    return acc
  elseif workload == "string-replace" then
    local text = "foo bar foo baz foo qux foo"
    local acc = 0
    for _ = 0, n - 1 do
      local a = string.gsub(text, "foo", "hello")
      local b = string.gsub(a, "hello", "world", 1)
      acc = acc + #b
    end
    return acc
  elseif workload == "string-utf8-slice" then
    local text = "çğıöşü-merhaba-dünya-ÇĞİÖŞÜ"
    local textLen = utf8.len(text)
    local acc = 0
    for _ = 0, n - 1 do
      local p1 = utf8.offset(text, 3)
      local p2 = utf8.offset(text, 13)
      local s = string.sub(text, p1, p2 - 1)
      local sLen = utf8.len(s)
      acc = acc + textLen + sLen + sLen
    end
    return acc
  elseif workload == "string-repeat-build" then
    local acc = 0
    for i = 0, n - 1 do
      local k = i % 7
      local r = string.rep("kria-", k + 1)
      local count = 0
      local pos = 1
      while true do
        local s, e = string.find(r, "kria", pos, true)
        if not s then break end
        count = count + 1
        pos = e + 1
      end
      acc = acc + #r + count
    end
    return acc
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
