use core::fmt::Display;
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Sub, SubAssign};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Indented(usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Raw(usize);

impl Indented {
    pub fn new(raw: impl Into<Raw>, indent_length: usize) -> Indented {
        Indented(raw.into().0.saturating_sub(indent_length))
    }

    pub fn to_raw(self, indent_length: usize) -> Raw {
        Raw(self.0.saturating_add(indent_length))
    }

    /// # WARNING!
    /// Unsafe, try to avoid. Only use if you know what you're doing.
    /// Use [`Indented::new`] instead.
    pub fn from_usize(usize: usize) -> Indented {
        Indented(usize)
    }

    /// # WARNING!
    /// Unsafe, try to avoid. Only use if you know what you're doing.
    pub fn inner(self) -> usize {
        self.0
    }
}

/* impl Display for Indented {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("Indented").field(&self.0).finish()
    }
} */

impl Add for Indented {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Indented(self.0 + rhs.0)
    }
}
impl Sub for Indented {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Indented(self.0 - rhs.0)
    }
}
impl Mul for Indented {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        Indented(self.0 * rhs.0)
    }
}
impl Div for Indented {
    type Output = Self;
    fn div(self, rhs: Self) -> Self::Output {
        Indented(self.0 / rhs.0)
    }
}
impl AddAssign for Indented {
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0
    }
}
impl SubAssign for Indented {
    fn sub_assign(&mut self, rhs: Self) {
        self.0 -= rhs.0
    }
}
impl MulAssign for Indented {
    fn mul_assign(&mut self, rhs: Self) {
        self.0 *= rhs.0
    }
}
impl DivAssign for Indented {
    fn div_assign(&mut self, rhs: Self) {
        self.0 /= rhs.0
    }
}

impl Indented {
    pub const fn saturating_add(self, rhs: Self) -> Self {
        Self(self.0.saturating_add(rhs.0))
    }

    pub const fn saturating_sub(self, rhs: Self) -> Self {
        Self(self.0.saturating_sub(rhs.0))
    }

    pub const fn saturating_mul(self, rhs: usize) -> Self {
        Self(self.0.saturating_mul(rhs))
    }

    pub const fn saturating_div(self, rhs: usize) -> Self {
        Self(self.0.saturating_div(rhs))
    }

    pub const fn saturating_pow(self, exp: u32) -> Self {
        Self(self.0.saturating_pow(exp))
    }
}

impl Raw {
    pub fn new(value: usize) -> Self {
        Self(value)
    }

    pub fn indent(self, indent_length: usize) -> Indented {
        Indented::new(self, indent_length)
    }

    pub fn inner(self) -> usize {
        self.0
    }
}

/* impl Display for Raw {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("Raw").field(&self.0).finish()
    }
} */

impl From<usize> for Raw {
    fn from(value: usize) -> Self {
        Self(value)
    }
}

impl Into<usize> for Raw {
    fn into(self) -> usize {
        self.0
    }
}

impl Add for Raw {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0)
    }
}
impl Sub for Raw {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0 - rhs.0)
    }
}
impl Mul for Raw {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        Self(self.0 * rhs.0)
    }
}
impl Div for Raw {
    type Output = Self;
    fn div(self, rhs: Self) -> Self::Output {
        Self(self.0 / rhs.0)
    }
}
impl AddAssign for Raw {
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0
    }
}
impl SubAssign for Raw {
    fn sub_assign(&mut self, rhs: Self) {
        self.0 -= rhs.0
    }
}
impl MulAssign for Raw {
    fn mul_assign(&mut self, rhs: Self) {
        self.0 *= rhs.0
    }
}
impl DivAssign for Raw {
    fn div_assign(&mut self, rhs: Self) {
        self.0 /= rhs.0
    }
}

impl Raw {
    pub const fn saturating_add(self, rhs: Self) -> Self {
        Self(self.0.saturating_add(rhs.0))
    }

    pub const fn saturating_sub(self, rhs: Self) -> Self {
        Self(self.0.saturating_sub(rhs.0))
    }

    pub const fn saturating_mul(self, rhs: Self) -> Self {
        Self(self.0.saturating_mul(rhs.0))
    }

    pub const fn saturating_div(self, rhs: Self) -> Self {
        Self(self.0.saturating_div(rhs.0))
    }

    pub const fn saturating_pow(self, exp: u32) -> Self {
        Self(self.0.saturating_pow(exp))
    }
}
