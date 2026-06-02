//! 256-bit board over a stride-16 grid: cell (r,c) -> bit 16*r + c.
//!
//! One representation serves every board size: an N x N board lives in the
//! top-left N x N corner of the 16x16 grid. Column 15 (and rows >= N) are
//! permanently empty "pad", which is what makes the neighbour shifts below
//! never wrap a real cell into the wrong row.

pub const STRIDE: usize = 16;

/// A board / cell-set as four little-endian 64-bit words. Bit `b` lives in
/// word `b / 64`, offset `b % 64`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Bb(pub [u64; 4]);

#[inline]
pub fn bit_index(r: usize, c: usize) -> usize {
    STRIDE * r + c
}

impl Bb {
    pub const ZERO: Bb = Bb([0; 4]);

    #[inline]
    pub fn single(r: usize, c: usize) -> Bb {
        let mut b = Bb::ZERO;
        b.set(r, c);
        b
    }

    #[inline]
    pub fn from_bit(idx: usize) -> Bb {
        let mut w = [0u64; 4];
        w[idx / 64] = 1u64 << (idx % 64);
        Bb(w)
    }

    #[inline]
    pub fn set(&mut self, r: usize, c: usize) {
        let idx = bit_index(r, c);
        self.0[idx / 64] |= 1u64 << (idx % 64);
    }

    #[inline]
    pub fn get(&self, r: usize, c: usize) -> bool {
        let idx = bit_index(r, c);
        (self.0[idx / 64] >> (idx % 64)) & 1 != 0
    }

    #[inline]
    pub fn get_bit(&self, idx: usize) -> bool {
        (self.0[idx / 64] >> (idx % 64)) & 1 != 0
    }

    #[inline]
    pub fn popcount(&self) -> u32 {
        self.0.iter().map(|w| w.count_ones()).sum()
    }

    #[inline]
    pub fn is_zero(&self) -> bool {
        self.0 == [0; 4]
    }

    #[inline]
    pub fn and(self, o: Bb) -> Bb {
        Bb([
            self.0[0] & o.0[0],
            self.0[1] & o.0[1],
            self.0[2] & o.0[2],
            self.0[3] & o.0[3],
        ])
    }

    #[inline]
    pub fn or(self, o: Bb) -> Bb {
        Bb([
            self.0[0] | o.0[0],
            self.0[1] | o.0[1],
            self.0[2] | o.0[2],
            self.0[3] | o.0[3],
        ])
    }

    #[inline]
    pub fn xor(self, o: Bb) -> Bb {
        Bb([
            self.0[0] ^ o.0[0],
            self.0[1] ^ o.0[1],
            self.0[2] ^ o.0[2],
            self.0[3] ^ o.0[3],
        ])
    }

    /// Bitwise complement masked to `mask` (so pad bits stay zero).
    #[inline]
    pub fn not_within(self, mask: Bb) -> Bb {
        Bb([
            !self.0[0] & mask.0[0],
            !self.0[1] & mask.0[1],
            !self.0[2] & mask.0[2],
            !self.0[3] & mask.0[3],
        ])
    }

    /// `self & !o`.
    #[inline]
    pub fn and_not(self, o: Bb) -> Bb {
        Bb([
            self.0[0] & !o.0[0],
            self.0[1] & !o.0[1],
            self.0[2] & !o.0[2],
            self.0[3] & !o.0[3],
        ])
    }

    /// 256-bit left shift by `n` bits.
    pub fn shl(self, n: u32) -> Bb {
        let ws = (n / 64) as usize;
        let bs = n % 64;
        let a = self.0;
        let mut o = [0u64; 4];
        for i in 0usize..4 {
            if let Some(li) = i.checked_sub(ws) {
                o[i] |= a[li] << bs;
                if bs > 0 && li >= 1 {
                    o[i] |= a[li - 1] >> (64 - bs);
                }
            }
        }
        Bb(o)
    }

    /// 256-bit right shift by `n` bits.
    pub fn shr(self, n: u32) -> Bb {
        let ws = (n / 64) as usize;
        let bs = n % 64;
        let a = self.0;
        let mut o = [0u64; 4];
        for i in 0..4 {
            let hi = i + ws;
            if hi < 4 {
                o[i] |= a[hi] >> bs;
                if bs > 0 && hi + 1 < 4 {
                    o[i] |= a[hi + 1] << (64 - bs);
                }
            }
        }
        Bb(o)
    }

    /// Self plus its four orthogonal neighbours. Pad column 15 being empty
    /// means a `<<1` from c=14 lands in the pad and a `>>1` from c=0 lands in
    /// the previous row's pad — no spurious wrap onto a real cell.
    #[inline]
    pub fn dilate(self) -> Bb {
        self.or(self.shl(1))
            .or(self.shr(1))
            .or(self.shl(STRIDE as u32))
            .or(self.shr(STRIDE as u32))
    }

    /// Total order on boards (used to pick the canonical D4 image).
    #[inline]
    pub fn lt(&self, o: &Bb) -> bool {
        self.0 < o.0
    }

    /// Iterate set bits as flat indices.
    pub fn bits(&self) -> Vec<usize> {
        let mut out = Vec::new();
        for (wi, &w) in self.0.iter().enumerate() {
            let mut x = w;
            while x != 0 {
                let t = x.trailing_zeros() as usize;
                out.push(wi * 64 + t);
                x &= x - 1;
            }
        }
        out
    }

    /// Iterate set bits as (r, c).
    pub fn cells(&self) -> Vec<(usize, usize)> {
        self.bits()
            .into_iter()
            .map(|idx| (idx / STRIDE, idx % STRIDE))
            .collect()
    }
}
