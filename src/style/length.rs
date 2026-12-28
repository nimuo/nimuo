use taffy::style::{LengthPercentage, LengthPercentageAuto};

#[derive(Clone, Copy, Debug)]
pub struct Length(pub(crate) LengthPercentage);

impl<N: Into<f64>> From<N> for Length {
    fn from(value: N) -> Self {
        Self(LengthPercentage::length(value.into() as f32))
    }
}

pub fn percent<N: Into<f64>>(value: N) -> Length {
    Length(LengthPercentage::percent((value.into() / 100.) as f32))
}

#[derive(Clone, Copy, Debug)]
pub struct LengthAuto(pub(crate) LengthPercentageAuto);

impl<L: Into<Length>> From<L> for LengthAuto {
    fn from(value: L) -> Self {
        Self(value.into().0.into())
    }
}

impl From<Auto> for LengthAuto {
    fn from(_: Auto) -> Self {
        Self(LengthPercentageAuto::auto())
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Auto;

pub const fn auto() -> Auto {
    Auto
}
