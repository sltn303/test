use crate::tables::{MatrixA, MatrixB, MatrixC, MatrixD, MatrixE, MatrixF, MatrixG, MatrixH};
use crate::utils::{pick, reverse_pick, rev_schedule, schedule};

pub struct MakComb {
    kf: [u32; 44],
    kr: [u32; 44],
    back: [u8; 256],
}

#[inline]
fn at(w: u32, shift: u32) -> usize {
    ((w >> shift) & 0xff) as usize
}

fn digest(data: &[u8]) -> [u8; 16] {
    let mut a: u64 = 0xcbf2_9ce4_8422_2325;
    let mut b: u64 = 0x9e37_79b9_7f4a_7c15;
    for (i, &x) in data.iter().enumerate() {
        a ^= x as u64;
        a = a.wrapping_mul(0x0000_0100_0000_01b3);
        b = b.wrapping_add((x as u64).wrapping_mul((i as u64).wrapping_add(1)));
        b = b.rotate_left(7) ^ a;
    }
    a ^= b.rotate_left(31);
    b ^= a.rotate_left(17);
    let mut out = [0u8; 16];
    out[0..8].copy_from_slice(&a.to_be_bytes());
    out[8..16].copy_from_slice(&b.to_be_bytes());
    out
}

impl MakComb {
    pub fn new(key: &[u8; 16]) -> Self {
        let kf = schedule(key);
        MakComb {
            kr: rev_schedule(&kf),
            kf,
            back: reverse_pick(),
        }
    }

    pub fn encrypt_block(&self, inp: &[u8; 16]) -> [u8; 16] {
        let k = &self.kf;
        let mut s = [0u32; 4];
        let mut c = 0usize;
        while c < 4 {
            s[c] = (((inp[c << 2] as u32) << 24)
                | ((inp[(c << 2) | 1] as u32) << 16)
                | ((inp[(c << 2) | 2] as u32) << 8)
                | inp[(c << 2) | 3] as u32)
                ^ k[c];
            c += 1;
        }
        let g: [&[u32; 256]; 4] = [&MatrixA, &MatrixB, &MatrixC, &MatrixD];
        let mut r = 1usize;
        while r < 10 {
            let mut d = [0u32; 4];
            let mut c = 0usize;
            while c < 4 {
                let mut a = k[(r << 2) | c];
                let mut m = 0usize;
                while m < 4 {
                    a ^= g[m][(s[(c + m) & 3] >> (24 - (m << 3))) as u8 as usize];
                    m += 1;
                }
                d[c] = a;
                c += 1;
            }
            s = d;
            r += 1;
        }
        let mut o = [0u8; 16];
        let mut c = 0usize;
        while c < 4 {
            let mut v = 0u32;
            let mut m = 0usize;
            while m < 4 {
                v = (v << 8) | pick((s[(c + m) & 3] >> (24 - (m << 3))) as u8) as u32;
                m += 1;
            }
            v ^= k[40 | c];
            o[c << 2] = (v >> 24) as u8;
            o[(c << 2) | 1] = (v >> 16) as u8;
            o[(c << 2) | 2] = (v >> 8) as u8;
            o[(c << 2) | 3] = v as u8;
            c += 1;
        }
        o
    }

    pub fn decrypt_block(&self, inp: &[u8; 16]) -> [u8; 16] {
        let k = &self.kr;
        let mut s0 = u32::from_be_bytes([inp[0], inp[1], inp[2], inp[3]]) ^ k[0];
        let mut s1 = u32::from_be_bytes([inp[4], inp[5], inp[6], inp[7]]) ^ k[1];
        let mut s2 = u32::from_be_bytes([inp[8], inp[9], inp[10], inp[11]]) ^ k[2];
        let mut s3 = u32::from_be_bytes([inp[12], inp[13], inp[14], inp[15]]) ^ k[3];

        for r in 1..10 {
            let t0 = MatrixE[at(s0, 24)] ^ MatrixF[at(s3, 16)] ^ MatrixG[at(s2, 8)] ^ MatrixH[at(s1, 0)] ^ k[4 * r];
            let t1 = MatrixE[at(s1, 24)] ^ MatrixF[at(s0, 16)] ^ MatrixG[at(s3, 8)] ^ MatrixH[at(s2, 0)] ^ k[4 * r + 1];
            let t2 = MatrixE[at(s2, 24)] ^ MatrixF[at(s1, 16)] ^ MatrixG[at(s0, 8)] ^ MatrixH[at(s3, 0)] ^ k[4 * r + 2];
            let t3 = MatrixE[at(s3, 24)] ^ MatrixF[at(s2, 16)] ^ MatrixG[at(s1, 8)] ^ MatrixH[at(s0, 0)] ^ k[4 * r + 3];
            s0 = t0;
            s1 = t1;
            s2 = t2;
            s3 = t3;
        }

        let b = &self.back;
        let q = |w: u32, sh: u32| b[at(w, sh)] as u32;
        let w0 = ((q(s0, 24) << 24) | (q(s3, 16) << 16) | (q(s2, 8) << 8) | q(s1, 0)) ^ k[40];
        let w1 = ((q(s1, 24) << 24) | (q(s0, 16) << 16) | (q(s3, 8) << 8) | q(s2, 0)) ^ k[41];
        let w2 = ((q(s2, 24) << 24) | (q(s1, 16) << 16) | (q(s0, 8) << 8) | q(s3, 0)) ^ k[42];
        let w3 = ((q(s3, 24) << 24) | (q(s2, 16) << 16) | (q(s1, 8) << 8) | q(s0, 0)) ^ k[43];

        let mut out = [0u8; 16];
        out[0..4].copy_from_slice(&w0.to_be_bytes());
        out[4..8].copy_from_slice(&w1.to_be_bytes());
        out[8..12].copy_from_slice(&w2.to_be_bytes());
        out[12..16].copy_from_slice(&w3.to_be_bytes());
        out
    }

    pub fn encrypt_cbm(&self, iv: &[u8; 16], data: &[u8]) -> Vec<u8> {
        let pad = 16 - (data.len() % 16);
        let mut buf = data.to_vec();
        buf.extend(std::iter::repeat(pad as u8).take(pad));
        let tag = digest(&buf);
        buf.extend_from_slice(&tag);
        let mut out = Vec::with_capacity(16 + buf.len());
        out.extend_from_slice(iv);
        let mut prev = *iv;
        for chunk in buf.chunks(16) {
            let mut x = [0u8; 16];
            for i in 0..16 {
                x[i] = chunk[i] ^ prev[i];
            }
            let c = self.encrypt_block(&x);
            out.extend_from_slice(&c);
            prev = c;
        }
        out
    }

    pub fn decrypt_cbm(&self, data: &[u8]) -> Result<Vec<u8>, &'static str> {
        if data.len() < 48 || data.len() % 16 != 0 {
            return Err("input must be an IV followed by at least two 16-byte blocks");
        }
        let mut prev = [0u8; 16];
        prev.copy_from_slice(&data[0..16]);
        let mut full = Vec::with_capacity(data.len() - 16);
        for chunk in data[16..].chunks(16) {
            let mut blk = [0u8; 16];
            blk.copy_from_slice(chunk);
            let d = self.decrypt_block(&blk);
            for i in 0..16 {
                full.push(d[i] ^ prev[i]);
            }
            prev = blk;
        }
        let cut = full.len() - 16;
        let tag = digest(&full[..cut]);
        let mut diff = 0u8;
        for i in 0..16 {
            diff |= full[cut + i] ^ tag[i];
        }
        if diff != 0 {
            return Err("integrity check failed");
        }
        full.truncate(cut);
        Ok(full)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let key = [0x2b; 16];
        let iv = [0x77; 16];
        let c = MakComb::new(&key);
        let msg = b"the quick brown fox jumps over 13 lazy dogs!!";
        let dec = c.decrypt_cbm(&c.encrypt_cbm(&iv, msg)).unwrap();
        assert!(dec.starts_with(msg));
        let pad = (dec.len() - msg.len()) as u8;
        assert!(pad >= 1 && pad as usize <= 16);
        assert!(dec[msg.len()..].iter().all(|&b| b == pad));
    }

    #[test]
    fn block_roundtrip() {
        let key = [0x11; 16];
        let c = MakComb::new(&key);
        let x = [0x99u8; 16];
        assert_eq!(c.decrypt_block(&c.encrypt_block(&x)), x);
        assert!(c.decrypt_cbm(&[0u8; 16]).is_err());
        assert!(c.decrypt_cbm(&[0u8; 31]).is_err());
        assert!(c.decrypt_cbm(&[]).is_err());
    }

    #[test]
    fn integrity() {
        let key = [0x2b; 16];
        let iv = [0x77; 16];
        let c = MakComb::new(&key);
        let ct = c.encrypt_cbm(&iv, b"secret payload");
        assert!(c.decrypt_cbm(&ct).is_ok());

        let mut tampered = ct.clone();
        tampered[0] ^= 1;
        assert!(c.decrypt_cbm(&tampered).is_err());

        let mut swapped = ct.clone();
        let n = swapped.len();
        swapped[n - 1] ^= 0x40;
        assert!(c.decrypt_cbm(&swapped).is_err());

        assert!(c.decrypt_cbm(&[0u8; 48]).is_err());

        let mut lifted = Vec::new();
        lifted.extend_from_slice(&[0xaau8; 16]);
        lifted.extend_from_slice(&ct[16..48]);
        assert!(c.decrypt_cbm(&lifted).is_err());
    }
}
