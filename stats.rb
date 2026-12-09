# Project: Research Paper: Evaluating Two Programming Languages
#
# Team: 4
#   1. Antonio, Daniel
#   2. Boothby, Hudson K.
#   3. Womack, Brian K. 
# Usage:  ruby stats.rb [input_file] [default: numbers.txt]

# Resources:
# - https://www.tutorialspoint.com/ruby/index.htm
# - https://rubyalgo.github.io/algorithms/sorting/merge-sort/

#Total line count: 117
#Total file size: 4.02kb


# Input ---------------------------------------------------------------------------
def read_numbers(path)
  values = []
  File.foreach(path) do |line|
    s = line.strip
    next if s.empty?            
    values << Integer(s, 10)
  end
  values
end

# Merge sort ---------------------------------------------------------------------------

def merge_sort(values)
  n = values.length
  a = values.dup
  return a if n < 2
  buf = Array.new(n)
  sort_range(a, buf, 0, n)
  a
end

def sort_range(a, buf, lo, hi)
  return if hi - lo < 2
  mid = (lo + hi) / 2
  sort_range(a, buf, lo, mid)
  sort_range(a, buf, mid, hi)
  merge(a, buf, lo, mid, hi)
end

def merge(a, buf, lo, mid, hi)
  i = lo
  j = mid
  k = lo

  while i < mid && j < hi
    if a[i] <= a[j]
      buf[k] = a[i]
      i += 1
    else
      buf[k] = a[j]
      j += 1
    end
    k += 1
  end

  while i < mid
    buf[k] = a[i]
    i += 1
    k += 1
  end

  while j < hi
    buf[k] = a[j]
    j += 1
    k += 1
  end

  k = lo
  while k < hi
    a[k] = buf[k]
    k += 1
  end
end

# Statistics---------------------------------------------------------------------------

def compute_stats(sorted)
  n = sorted.length
  # Minimum and maximum
  minimum = sorted[0]
  maximum = sorted[n - 1]

  # Mean
  sum = 0
  i = 0
  while i < n
    sum += sorted[i]
    i += 1
  end
  mean = sum.to_f / n

  # Median:
  median =
    if n.odd?
      sorted[n / 2].to_f
    else
      (sorted[n / 2 - 1] + sorted[n / 2]) / 2.0
    end

  # Mode
  mode = sorted[0]
  best_count = 1
  run_value = sorted[0]
  run_count = 1
  i = 1
  while i < n
    if sorted[i] == run_value
      run_count += 1
    else
      run_value = sorted[i]
      run_count = 1
    end
    if run_count > best_count
      best_count = run_count
      mode = run_value
    end
    i += 1
  end

  # Population standard deviation
  sq_sum = 0.0
  i = 0
  while i < n
    d = sorted[i] - mean# main---------------------------------------------------------------------------

    sq_sum += d * d
    i += 1
  end
  std_dev = Math.sqrt(sq_sum / n)

  {
    minimum: minimum,
    maximum: maximum,
    mean: mean,
    median: median,
    mode: mode,
    std_dev: std_dev
  }
end

#output---------------------------------------------------------------------------

def stat_lines(stats)
  [
    "minimum: #{stats[:minimum]}",
    "maximum: #{stats[:maximum]}",
    format("mean: %.4f", stats[:mean]),
    format("median: %.4f", stats[:median]),
    "mode: #{stats[:mode]}",
    format("standard deviation: %.4f", stats[:std_dev])
  ]
end
# main---------------------------------------------------------------------------

def main
  input_path  = ARGV[0] || "numbers.txt" # If the usr does not provide an input file the script uses "numbers.txt"

  values = read_numbers(input_path)

  t0 = Process.clock_gettime(Process::CLOCK_MONOTONIC)
  sorted = merge_sort(values)
  stats  = compute_stats(sorted)
  t1 = Process.clock_gettime(Process::CLOCK_MONOTONIC)


  File.open("RubyOutput.txt", "w") do |file|                                    #Write to file instead of terminal
    file.puts("read #{values.length} integers from #{input_path}")
    file.puts(sorted)
    file.puts(stat_lines(stats))
    file.puts(format("computation time (sort + statistics): %.3f ms", (t1 - t0) * 1000.0))
  end

  #Kept for Apendex   the command, the timing output, the six statistics it printed, and the first and last ten sorted values — not all hundred thousand)
  puts format("computation time (sort + statistics): %.3f ms", (t1 - t0) * 1000.0) 
  #puts "read #{values.length} integers from #{input_path}"
  puts stat_lines(stats)
  puts sorted.first(10)
  puts sorted.last(10)
end
main
