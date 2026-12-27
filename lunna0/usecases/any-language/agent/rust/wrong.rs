use std::io::BufRead;

// A percentage below 0 has no place in a u8, so this stops the program.
fn refund(paid: i64, percent: i64) -> i64 {
    let percent: u8 = percent.try_into().unwrap();
    paid * i64::from(percent.min(100)) / 100
}

fn main() {
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        let n: Vec<i64> = line.split(' ').map(|n| n.parse().unwrap()).collect();
        println!("{}", refund(n[0], n[1]));
    }
}
