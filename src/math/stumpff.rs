// stumpff functions

pub fn zeroth(x: f64) -> f64 {
    if x >= 0.0 {
        x.sqrt().cos()
    } else {
        (-x).sqrt().cosh()
    }
}

pub fn first(x: f64) -> f64 {
    if x == 0.0 {
        return 1.0;
    };
    if x > 0.0 {
        let y = x.sqrt();
        y.sin() / y
    } else {
        let y = (-x).sqrt();
        y.sinh() / y
    }
}

pub fn second(x: f64) -> f64 {
    if x == 0.0 {
        return 0.5;
    };
    if x > 0.0 {
        (1.0 - x.sqrt().cos()) / x
    } else {
        let y = -x;
        (1.0 - y.sqrt().cosh()) / x
    }
}

pub fn third(x: f64) -> f64 {
    if x == 0.0 {
        return 1.0 / 6.0;
    };
    if x > 0.0 {
        let y = x.sqrt();
        let z = 1.0 - y.sin() / y;
        z / x
    } else {
        let y = (-x).sqrt();
        let z = 1.0 - y.sinh() / y;
        z / x
    }
}

/// naive implementation of the power series
/// Not suitable for speed
fn power_series(x: f64, k: u32, num: usize) -> f64 {
    let mut y = power_series_coef(k, num);
    for n in (0..num).rev() {
        let a = power_series_coef(k, n);
        y = y.mul_add(x, a);
    }
    y
}

fn power_series_coef(k: u32, n: usize) -> f64 {
    let m = 2 * (n as u64) + (k as u64);
    let fac: u64 = (2..=m).product();
    let a =  1.0 / (fac as f64);
    if n % 2 == 0 { a } else {-a}   

}

/// Generate the first N coefficients for the k-th coefficent
const fn generate_coefficients<const N: usize>(k: u32) -> [f64; N] {
    let mut coefs = [0.0; N];
    let mut n: usize = 0;
    while n < N {
        let m = 2 * (n as u32) + k;
        let mut fac: u32 = 1;
        let mut i: u32 = 2;

        while i <= m {
            fac *= i;
            i += 1; 
        }

        coefs[n] = (1.0) / (fac as f64);
        if n % 2 == 1  {
            coefs[n] *= - 1.0;
        }

        n += 1;

    }
    coefs
}

// pub fn stumpff_c2(z: f64) -> f64 {
//     let bits = z.to_bits();
//     let abs_bits = bits & 0x7FFF_FFFF_FFFF_FFFF; // Clear sign bit -> |z|

//     // 1. Check NaN or Infinity (exponent == 0x7FF)
//     if abs_bits >= 0x7FF0_0000_0000_0000 {
//         if abs_bits > 0x7FF0_0000_0000_0000 {
//             return f64::NAN; // NaN
//         }
//         // +Inf -> 0.0; -Inf -> +Inf (since cosh(sqrt(|z|))/|z| -> +Inf)
//         return if (bits >> 63) == 0 { 0.0 } else { f64::INFINITY };
//     }

//     // 2. Tiny |z| < 2^-54 (exponent < 1023 - 54 = 969 -> 0x3C9)
//     // z / 24 is below 1 ULP of 0.5, so c2(z) == 0.5 exact to machine precision
//     if abs_bits < 0x3C90_0000_0000_0000 {
//         return 0.5;
//     }

//     // 3. Near-zero regime: |z| < 0.125 (exponent < 1023 - 3 = 1020 -> 0x3FC)
//     if abs_bits < 0x3FC0_0000_0000_0000 {
//         return c2_poly(z);
//     }

//     // 4. General regime: safe to use closed-form formulas
//     if is_pos(bits) {
//         // z >= 0.125
//         let s = z.sqrt();
//         (1.0 - s.cos()) / z
//     } else {
//         // z <= -0.125
//         let s = (-z).sqrt();
//         (s.cosh() - 1.0) / (-z)
//     }
// }

#[inline]
fn is_nan(abs_bits: u64) -> bool {
    // 1. Check NaN or Infinity (exponent > 0x7FF)
    abs_bits > 0x7FF0_0000_0000_0000
}

#[inline]
fn is_inf(abs_bits: u64) -> bool {
    // 1. Infinity (exponent == 0x7FF)
    abs_bits == 0x7FF0_0000_0000_0000
}

#[inline]
fn is_pos(bits: u64) -> bool {
    (bits >> 63) == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zeroth_agrees_with_power_series() {
        let x0: f64 = -10.0;
        let x1 = 10.0;
        let dx = 0.25;
        let num = ((x1 - x0) / dx) as usize + 1;
        for n in 0..num {
            let x = x0 + dx * (n as f64);
            let y0 = power_series(x, 0, 15);
            let y1 = zeroth(x);
            let norm = y0.abs();
            let eq = (y0 - y1).abs() <= 1e-12;
            assert!(eq, "not equal at x = {x}\n  left  = {y0}\n  right = {y1}");
        }
    }
}
