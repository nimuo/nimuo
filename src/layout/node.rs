use skia_safe::textlayout::Paragraph;
use taffy::{NodeId, TaffyTree};

use super::{Media, media, svg, text};
use crate::{AnyElement, CanvasData, ElementKind, Fonts, ObjectFit, PaintStyle, Result};

pub(crate) struct NodeContext {
    pub paint: PaintStyle,
    pub content: Content,
}

pub(crate) enum Content {
    View,
    Text(Paragraph),
    Canvas(CanvasData),
    Media(Media, ObjectFit),
}

pub(super) fn insert(
    tree: &mut TaffyTree<NodeContext>,
    AnyElement(element): AnyElement,
    fonts: &Fonts,
) -> Result<NodeId> {
    if element.layout.display == taffy::Display::None {
        return Ok(tree.new_leaf(element.layout)?);
    }
    let paint = element.paint;
    let content = match element.content {
        ElementKind::View(view) => {
            let children = view
                .children
                .into_iter()
                .map(|child| insert(tree, child, fonts))
                .collect::<Result<Vec<_>>>()?;
            let node = tree.new_with_children(element.layout, &children)?;
            tree.set_node_context(
                node,
                Some(NodeContext {
                    paint,
                    content: Content::View,
                }),
            )?;
            return Ok(node);
        }
        ElementKind::Text(data) => Content::Text(text::paragraph(fonts, data)?),
        ElementKind::RichText(data) => Content::Text(text::rich_paragraph(fonts, data)?),
        ElementKind::Canvas(data) => Content::Canvas(data),
        ElementKind::Image(data) => {
            Content::Media(Media::Image(media::decode(data.source)?), data.object_fit)
        }
        ElementKind::Svg(data) => Content::Media(svg::decode(data.source, fonts)?, data.object_fit),
    };
    Ok(tree.new_leaf_with_context(element.layout, NodeContext { paint, content })?)
}
