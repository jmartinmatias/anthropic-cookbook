use std::io::BufRead;

fn refund(paid: i64, percent: i64) -> i64 {
    paid * percent.clamp(0, 100) / 100
}

fn main() {
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        let n: Vec<i64> = line.split(' ').map(|n| n.parse().unwrap()).collect();
        println!("{}", refund(n[0], n[1]));
    }
}
