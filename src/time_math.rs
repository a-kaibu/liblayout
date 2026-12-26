//! Integer timestamp operations shared by the compiler and Kani.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Time(pub i64, pub i64);

#[derive(Debug, PartialEq, Eq)]
pub enum UnitError {
    Invalid,
    BeyondDay,
}

const DAY: i64 = 86_400;

pub fn valid_rate((n, d): (u32, u32)) -> bool {
    (1..=1_000_000).contains(&n) && (1..=1_000_000).contains(&d) && n >= d && n <= 240 * d
}

pub fn decimal_scale(digits: usize) -> Option<i64> {
    [10, 100, 1_000, 10_000, 100_000, 1_000_000]
        .get(digits.checked_sub(1)?)
        .copied()
}

impl Time {
    pub fn from_frame(frame: u32, fps: (u32, u32)) -> Option<Self> {
        if !valid_rate(fps) {
            return None;
        }
        let num = i64::from(frame) * i64::from(fps.1);
        let den = i64::from(fps.0);
        (num <= DAY * den).then_some(Self(num, den))
    }

    pub fn from_units(num: i64, den: i64, millis: bool) -> Result<Self, UnitError> {
        if !(0..=1_000_000_000_000).contains(&num) || !(1..=1_000_000).contains(&den) {
            return Err(UnitError::Invalid);
        }
        let den = if millis { den * 1_000 } else { den };
        if num > DAY * den {
            return Err(UnitError::BeyondDay);
        }
        Ok(Self(num, den))
    }

    pub fn at_percent(self, pct: u32) -> Option<Self> {
        if pct > 100 || self.0 < 0 || self.1 <= 0 {
            return None;
        }
        Some(Self(
            self.0.checked_mul(i64::from(pct))?,
            self.1.checked_mul(100)?,
        ))
    }

    pub fn before(self, other: Self) -> bool {
        i128::from(self.0) * i128::from(other.1) < i128::from(other.0) * i128::from(self.1)
    }
}
