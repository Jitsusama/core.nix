//! The key a lock and net agree before each connection's asks, by
//! Diffie-Hellman on SEC 2's secp128r1, the curve the lock's firmware
//! knows. Each side sends its public point, and the key is the x of the
//! point each reaches by multiplying the other's by its own secret,
//! sixteen bytes little-endian, as every number on this curve goes over
//! the air.
//!
//! The curve is small and old, and no library net has offers it, so its
//! sums are done here on `num-bigint`. A secret lives for one connection
//! and is drawn fresh for each.

use num_bigint::BigUint;
use ring::rand::{SecureRandom, SystemRandom};

/// secp128r1's numbers, by SEC 2, big-endian hex.
const PRIME: &str = "fffffffdffffffffffffffffffffffff";
const B: &str = "e87579c11079f43dd824993c2cee5ed3";
const GX: &str = "161ff7528b899b2d0c28607ca52c5b86";
const GY: &str = "cf5ac8395bafeb13c02da292dded7a83";
const ORDER: &str = "fffffffe0000000075a30d1b9038a115";

fn number(hex: &str) -> BigUint {
    BigUint::parse_bytes(hex.as_bytes(), 16).unwrap_or_default()
}

/// A point on the curve, or the point at infinity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Point {
    Infinity,
    At { x: BigUint, y: BigUint },
}

/// The curve's sums, modulo its prime.
struct Curve {
    prime: BigUint,
}

impl Curve {
    fn new() -> Curve {
        Curve {
            prime: number(PRIME),
        }
    }

    fn sub(&self, left: &BigUint, right: &BigUint) -> BigUint {
        (left + &self.prime - (right % &self.prime)) % &self.prime
    }

    fn inverse(&self, value: &BigUint) -> BigUint {
        value.modpow(&(&self.prime - 2u32), &self.prime)
    }

    /// `left + right`, by the chord and the tangent, `a` being `-3`.
    fn add(&self, left: &Point, right: &Point) -> Point {
        let (Point::At { x: x1, y: y1 }, Point::At { x: x2, y: y2 }) = (left, right) else {
            return if *left == Point::Infinity {
                right.clone()
            } else {
                left.clone()
            };
        };
        let p = &self.prime;
        let slope = if x1 == x2 {
            if (y1 + y2) % p == BigUint::ZERO {
                return Point::Infinity;
            }
            let three_x_squared = (x1 * x1 * 3u32) % p;
            let numerator = self.sub(&three_x_squared, &BigUint::from(3u32));
            (numerator * self.inverse(&((y1 * 2u32) % p))) % p
        } else {
            (self.sub(y2, y1) * self.inverse(&self.sub(x2, x1))) % p
        };
        let x = self.sub(&self.sub(&((&slope * &slope) % p), x1), x2);
        let y = self.sub(&((&slope * self.sub(x1, &x)) % p), y1);
        Point::At { x, y }
    }

    /// `scalar · point`, doubling and adding from the top bit down.
    fn times(&self, scalar: &BigUint, point: &Point) -> Point {
        (0..scalar.bits()).rev().fold(Point::Infinity, |sum, bit| {
            let doubled = self.add(&sum, &sum);
            if scalar.bit(bit) {
                self.add(&doubled, point)
            } else {
                doubled
            }
        })
    }

    /// Whether `point` lies on the curve, so a lock's answer that doesn't
    /// is refused rather than multiplied.
    fn holds(&self, point: &Point) -> bool {
        let Point::At { x, y } = point else {
            return false;
        };
        let p = &self.prime;
        let left = (y * y) % p;
        let cubed = (x * x * x) % p;
        let right = (self.sub(&cubed, &((x * 3u32) % p)) + number(B)) % p;
        x < p && y < p && left == right
    }
}

fn generator() -> Point {
    Point::At {
        x: number(GX),
        y: number(GY),
    }
}

/// A number as it goes over the air: sixteen bytes, little-endian.
pub fn little(value: &BigUint) -> [u8; 16] {
    let mut bytes = [0u8; 16];
    for (at, byte) in value.to_bytes_le().into_iter().take(16).enumerate() {
        bytes[at] = byte;
    }
    bytes
}

/// One side's half of an exchange: its secret, and the point it sends.
pub struct Half {
    secret: BigUint,
    /// The point to send, its x then its y, each as `little`.
    pub public: ([u8; 16], [u8; 16]),
}

impl Half {
    /// A half for `secret`, which must be below the curve's order and not
    /// zero.
    pub fn of(secret: BigUint) -> Half {
        let public = match Curve::new().times(&secret, &generator()) {
            Point::At { x, y } => (little(&x), little(&y)),
            Point::Infinity => ([0; 16], [0; 16]),
        };
        Half { secret, public }
    }

    /// A half with a secret drawn fresh, or `None` where the system's
    /// randomness can't be read.
    pub fn drawn(random: &SystemRandom) -> Option<Half> {
        let order = number(ORDER);
        // Thirty-two bytes reduced by the order leaves no bias worth the
        // name on a 128-bit order.
        let mut bytes = [0u8; 32];
        random.fill(&mut bytes).ok()?;
        let secret = BigUint::from_bytes_le(&bytes) % (&order - 1u32) + 1u32;
        Some(Half::of(secret))
    }

    /// The key agreed with the lock that sent `x` and `y`, or `None` where
    /// its point isn't on the curve.
    pub fn agree(&self, x: &[u8; 16], y: &[u8; 16]) -> Option<[u8; 16]> {
        let curve = Curve::new();
        let theirs = Point::At {
            x: BigUint::from_bytes_le(x),
            y: BigUint::from_bytes_le(y),
        };
        if !curve.holds(&theirs) {
            return None;
        }
        match curve.times(&self.secret, &theirs) {
            Point::At { x, .. } => Some(little(&x)),
            Point::Infinity => None,
        }
    }
}

#[cfg(test)]
#[path = "curve_tests.rs"]
mod tests;
