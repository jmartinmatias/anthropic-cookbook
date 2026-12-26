//! SHA-256 (FIPS 180-4).

/// The first 32 bits of the fractional part of the `root`-th root of a prime,
/// where root is 2 or 3. Exact integer arithmetic, so no table to mistype.
fn fraction(prime: u128, root: u32) -> u32 {
    let target = prime << (32 * root);
    let (mut lo, mut hi) = (0u128, 1u128 << 37);
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        if mid.pow(root) <= target { lo = mid } else { hi = mid }
    }
    lo as u32
}

pub fn hex(data: &[u8]) -> String {
    let primes: Vec<u128> =
        (2u128..).filter(|n| (2..*n).all(|d| n % d != 0)).take(64).collect();
    let k: Vec<u32> = primes.iter().map(|p| fraction(*p, 3)).collect();
    let mut h: Vec<u32> = primes[..8].iter().map(|p| fraction(*p, 2)).collect();

    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend((data.len() as u64 * 8).to_be_bytes());

    for block in msg.chunks(64) {
        let mut w: Vec<u32> =
            block.chunks(4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]])).collect();
        for i in 16..64 {
            let (a, b) = (w[i - 15], w[i - 2]);
            let s0 = a.rotate_right(7) ^ a.rotate_right(18) ^ (a >> 3);
            let s1 = b.rotate_right(17) ^ b.rotate_right(19) ^ (b >> 10);
            w.push(w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1));
        }
        let mut s = h.clone();
        for i in 0..64 {
            let (a, e) = (s[0], s[4]);
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & s[5]) ^ (!e & s[6]);
            let t1 = [s[7], s1, ch, k[i], w[i]].iter().fold(0u32, |x, y| x.wrapping_add(*y));
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & s[1]) ^ (a & s[2]) ^ (s[1] & s[2]);
            s[3] = s[3].wrapping_add(t1);
            s.rotate_right(1);
            s[0] = t1.wrapping_add(s0).wrapping_add(maj);
        }
        for (x, y) in h.iter_mut().zip(s) {
            *x = x.wrapping_add(y);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}
