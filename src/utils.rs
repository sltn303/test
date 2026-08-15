use crate::tables::MatrixA;

const SEQ: [u8; 10] = [0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1b, 0x36];

#[inline]
pub fn pick(x: u8) -> u8 {
    (MatrixA[x as usize] >> 8) as u8
}

pub fn reverse_pick() -> [u8; 256] {
    let mut back = [0u8; 256];
    for x in 0..256 {
        back[pick(x as u8) as usize] = x as u8;
    }
    back
}

fn spread(w: u32) -> u32 {
    let b = w.to_be_bytes();
    u32::from_be_bytes([pick(b[0]), pick(b[1]), pick(b[2]), pick(b[3])])
}

pub fn schedule(key: &[u8; 16]) -> [u32; 44] {
    let mut w = [0u32; 44];
    for i in 0..4 {
        w[i] = u32::from_be_bytes([key[4 * i], key[4 * i + 1], key[4 * i + 2], key[4 * i + 3]]);
    }
    for i in 4..44 {
        let mut t = w[i - 1];
        if i % 4 == 0 {
            t = spread(t.rotate_left(8)) ^ ((SEQ[i / 4 - 1] as u32) << 24);
        }
        w[i] = w[i - 4] ^ t;
    }
    w
}

fn mul(mut a: u8, mut b: u8) -> u8 {
    let mut p = 0u8;
    for _ in 0..8 {
        if b & 1 != 0 {
            p ^= a;
        }
        let hi = a & 0x80;
        a <<= 1;
        if hi != 0 {
            a ^= 0x1b;
        }
        b >>= 1;
    }
    p
}

fn reblend(w: u32) -> u32 {
    let b = w.to_be_bytes();
    let r0 = mul(b[0], 14) ^ mul(b[1], 11) ^ mul(b[2], 13) ^ mul(b[3], 9);
    let r1 = mul(b[0], 9) ^ mul(b[1], 14) ^ mul(b[2], 11) ^ mul(b[3], 13);
    let r2 = mul(b[0], 13) ^ mul(b[1], 9) ^ mul(b[2], 14) ^ mul(b[3], 11);
    let r3 = mul(b[0], 11) ^ mul(b[1], 13) ^ mul(b[2], 9) ^ mul(b[3], 14);
    u32::from_be_bytes([r0, r1, r2, r3])
}

pub fn rev_schedule(w: &[u32; 44]) -> [u32; 44] {
    let mut r = [0u32; 44];
    for j in 0..4 {
        r[j] = w[40 + j];
        r[40 + j] = w[j];
    }
    for k in 1..10 {
        for j in 0..4 {
            r[4 * k + j] = reblend(w[4 * (10 - k) + j]);
        }
    }
    r
}
