mod media;
pub(super) use media::Media;

mod node;
pub(super) use node::{Content, NodeContext};

mod svg;
mod text;

use taffy::{
    AvailableSpace, NodeId, Size, TaffyTree,
    util::{MaybeResolve, ResolveOrZero},
};

use crate::{AnyElement, Fonts, Result};

pub(super) fn layout(
    root: AnyElement,
    width: Option<u32>,
    height: Option<u32>,
    fonts: &Fonts,
) -> Result<(TaffyTree<NodeContext>, NodeId)> {
    let mut tree = TaffyTree::new();
    tree.disable_rounding();
    let available = |value: Option<u32>| match value {
        Some(value) => AvailableSpace::Definite(value as f32),
        None => AvailableSpace::MaxContent,
    };
    let style = &root.0.layout;
    let width = match (width, style.max_size.width.maybe_resolve(None, |_, _| 0.0)) {
        (None, Some(max)) => {
            let margin = style.margin.resolve_or_zero(None, |_, _| 0.0);
            AvailableSpace::Definite(max + margin.left + margin.right)
        }
        _ => available(width),
    };
    let root = node::insert(&mut tree, root, fonts)?;
    tree.compute_layout_with_measure(
        root,
        Size {
            width,
            height: available(height),
        },
        |inputs, _, context, style| {
            taffy::compute_leaf_layout(
                inputs,
                style,
                |_, _| 0.0,
                |known, available| match context.map(|node| &mut node.content) {
                    Some(Content::Text(paragraph)) => text::measure(paragraph, available.width),
                    Some(Content::Media(media, _)) => media.measure(known, available, style),
                    _ => Size::ZERO,
                },
            )
        },
    )?;
    Ok((tree, root))
}
