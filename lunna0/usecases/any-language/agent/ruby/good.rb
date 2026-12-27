def refund(paid, percent) = paid * percent.clamp(0, 100) / 100

$stdin.each_line { |line| puts refund(*line.split.map(&:to_i)) }
