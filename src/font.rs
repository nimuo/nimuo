mod builder;
pub use builder::FontsBuilder;

use std::rc::Rc;

use skia_safe::{FontMgr, FontStyleSet, textlayout::FontCollection};

#[derive(Clone, Debug)]
pub struct Fonts {
    collection: FontCollection,
    assets: Option<FontMgr>,
    families: Rc<[String]>,
}

impl Fonts {
    pub fn builder() -> FontsBuilder {
        FontsBuilder::default()
    }

    pub(crate) fn collection(&self) -> FontCollection {
        self.collection.clone()
    }

    pub(crate) fn system(&self) -> Option<FontMgr> {
        self.collection.fallback_manager()
    }

    pub(crate) fn family(&self, name: &str) -> Option<FontStyleSet> {
        if name.contains('\0') {
            return None;
        }
        let lookup = |manager: &FontMgr| {
            let mut styles = manager.match_family(name);
            (styles.count() > 0).then_some(styles)
        };
        self.assets
            .as_ref()
            .and_then(lookup)
            .or_else(|| self.system().as_ref().and_then(lookup))
    }

    pub(crate) fn families(&self) -> &[String] {
        &self.families
    }
}
