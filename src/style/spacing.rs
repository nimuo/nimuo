use super::uniform;
use crate::{Element, Length, LengthAuto};

impl<T> Element<T> {
    pub fn p<V: Into<Length>>(mut self, value: V) -> Self {
        self.layout.padding = uniform(value.into().0);
        self
    }

    pub fn px<L: Into<Length>>(mut self, value: L) -> Self {
        let value = value.into().0;
        self.layout.padding.left = value;
        self.layout.padding.right = value;
        self
    }

    pub fn py<L: Into<Length>>(mut self, value: L) -> Self {
        let value = value.into().0;
        self.layout.padding.top = value;
        self.layout.padding.bottom = value;
        self
    }

    pub fn pt<L: Into<Length>>(mut self, value: L) -> Self {
        self.layout.padding.top = value.into().0;
        self
    }

    pub fn pr<L: Into<Length>>(mut self, value: L) -> Self {
        self.layout.padding.right = value.into().0;
        self
    }

    pub fn pb<L: Into<Length>>(mut self, value: L) -> Self {
        self.layout.padding.bottom = value.into().0;
        self
    }

    pub fn pl<L: Into<Length>>(mut self, value: L) -> Self {
        self.layout.padding.left = value.into().0;
        self
    }

    pub fn m<V: Into<LengthAuto>>(mut self, value: V) -> Self {
        self.layout.margin = uniform(value.into().0);
        self
    }

    pub fn mx<L: Into<LengthAuto>>(mut self, value: L) -> Self {
        let value = value.into().0;
        self.layout.margin.left = value;
        self.layout.margin.right = value;
        self
    }

    pub fn my<L: Into<LengthAuto>>(mut self, value: L) -> Self {
        let value = value.into().0;
        self.layout.margin.top = value;
        self.layout.margin.bottom = value;
        self
    }

    pub fn mt<L: Into<LengthAuto>>(mut self, value: L) -> Self {
        self.layout.margin.top = value.into().0;
        self
    }

    pub fn mr<L: Into<LengthAuto>>(mut self, value: L) -> Self {
        self.layout.margin.right = value.into().0;
        self
    }

    pub fn mb<L: Into<LengthAuto>>(mut self, value: L) -> Self {
        self.layout.margin.bottom = value.into().0;
        self
    }

    pub fn ml<L: Into<LengthAuto>>(mut self, value: L) -> Self {
        self.layout.margin.left = value.into().0;
        self
    }
}
