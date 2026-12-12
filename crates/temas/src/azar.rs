//! El generador de números al azar de Python (Mersenne Twister), para que los fondos salgan idénticos
//! a los que dibujaban los guiones originales con las mismas semillas.

const N: usize = 624;

pub struct Azar {
    mt: [u32; N],
    i: usize,
}

impl Azar {
    /// Como `random.Random(semilla)`.
    pub fn new(semilla: u32) -> Self {
        let mut mt = [0u32; N];
        mt[0] = 19650218;
        for i in 1..N {
            mt[i] = 1812433253u32.wrapping_mul(mt[i - 1] ^ (mt[i - 1] >> 30)).wrapping_add(i as u32);
        }
        // init_by_array con una sola palabra de clave
        let mut i = 1;
        for _ in 0..N {
            mt[i] = (mt[i] ^ (mt[i - 1] ^ (mt[i - 1] >> 30)).wrapping_mul(1664525)).wrapping_add(semilla);
            i += 1;
            if i >= N {
                mt[0] = mt[N - 1];
                i = 1;
            }
        }
        for _ in 0..N - 1 {
            mt[i] = (mt[i] ^ (mt[i - 1] ^ (mt[i - 1] >> 30)).wrapping_mul(1566083941)).wrapping_sub(i as u32);
            i += 1;
            if i >= N {
                mt[0] = mt[N - 1];
                i = 1;
            }
        }
        mt[0] = 0x8000_0000;
        Azar { mt, i: N }
    }

    fn u32(&mut self) -> u32 {
        if self.i >= N {
            for k in 0..N {
                let y = (self.mt[k] & 0x8000_0000) | (self.mt[(k + 1) % N] & 0x7fff_ffff);
                self.mt[k] = self.mt[(k + 397) % N] ^ (y >> 1) ^ if y & 1 == 1 { 0x9908_b0df } else { 0 };
            }
            self.i = 0;
        }
        let mut y = self.mt[self.i];
        self.i += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^ (y >> 18)
    }

    /// `random()`: entre 0 y 1.
    pub fn real(&mut self) -> f64 {
        let (a, b) = (self.u32() >> 5, self.u32() >> 6);
        (a as f64 * 67108864.0 + b as f64) * (1.0 / 9007199254740992.0)
    }

    /// `uniform(a, b)`.
    pub fn entre(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.real()
    }

    /// `randrange(n)`, con n > 0.
    pub fn menor(&mut self, n: u32) -> u32 {
        let bits = 32 - n.leading_zeros();
        loop {
            let r = self.u32() >> (32 - bits);
            if r < n {
                return r;
            }
        }
    }

    /// `randint(a, b)`: los dos extremos incluidos.
    pub fn entero(&mut self, a: i32, b: i32) -> f64 {
        f64::from(a + self.menor((b - a + 1) as u32) as i32)
    }

    /// `choice(lista)`.
    pub fn uno<T: Copy>(&mut self, v: &[T]) -> T {
        v[self.menor(v.len() as u32) as usize]
    }
}

/// `sum()` de Python 3.12 en adelante: suma de decimales compensada (Neumaier).
pub fn suma(v: impl IntoIterator<Item = f64>) -> f64 {
    let (mut alto, mut bajo) = (0.0f64, 0.0f64);
    for x in v {
        let t = alto + x;
        bajo += if alto.abs() >= x.abs() { (alto - t) + x } else { (x - t) + alto };
        alto = t;
    }
    if bajo != 0.0 && bajo.is_finite() { alto + bajo } else { alto }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Valores sacados de Python: random.Random(5).
    #[test]
    fn igual_que_python() {
        let mut r = Azar::new(5);
        assert_eq!(r.real(), 0.6229016948897019);
        assert_eq!(r.real(), 0.7417869892607294);
        assert_eq!(r.real(), 0.7951935655656966);
    }

    #[test]
    fn suma_compensada() {
        assert_eq!(suma([0.1; 10]), 1.0);
        assert_eq!(suma([1e16, 1.0, -1e16]), 1.0);
    }
}
