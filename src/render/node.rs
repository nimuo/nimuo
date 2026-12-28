use skia_safe::{Canvas, RRect, Rect};
use taffy::{Display, NodeId, Rect as Edges, TaffyTree, TraversePartialTree, util::ResolveOrZero};

use crate::{PaintStyle, Result, layout::NodeContext};

use super::{background, border, content, geometry, layer, shadow};

pub(super) fn paint_node(
    tree: &mut TaffyTree<NodeContext>,
    id: NodeId,
    canvas: &Canvas,
) -> Result<()> {
    if tree.style(id)?.display == Display::None {
        return Ok(());
    }
    let layout = *tree.layout(id)?;
    let Some(NodeContext { paint, content }) = tree.get_node_context_mut(id) else {
        return Ok(());
    };
    if paint.opacity <= 0.0
        || paint
            .transform
            .as_ref()
            .is_some_and(|transform| transform.scale == 0.0)
    {
        return Ok(());
    }
    let count = canvas.save();
    canvas.translate((layout.location.x, layout.location.y));
    if let Some(transform) = &paint.transform {
        let (x, y) = transform.origin;
        let x = x.0.resolve_or_zero(Some(layout.size.width), |_, _| 0.0);
        let y = y.0.resolve_or_zero(Some(layout.size.height), |_, _| 0.0);
        canvas.translate(transform.translation);
        canvas.translate((x, y));
        canvas.rotate(transform.rotation, None);
        canvas.scale((transform.scale, transform.scale));
        canvas.translate((-x, -y));
    }
    if paint.opacity < 1.0 {
        layer::save_opacity_layer(canvas, paint);
    }
    let bounds = Rect::from_wh(layout.size.width, layout.size.height);
    let outer = (!bounds.is_empty()).then(|| geometry::rounded(bounds, paint.radius));
    if let Some(outer) = outer {
        layer::paint_backdrop(canvas, outer, paint);
    }
    if paint.blur > 0.0 || paint.glow.is_some() {
        layer::save_foreground_layer(canvas, paint);
    }
    if let Some(outer) = outer {
        paint_box(canvas, outer, bounds, paint, layout.border);
    }
    if paint.clip {
        let clip = outer.unwrap_or_else(|| geometry::rounded(bounds, paint.radius));
        canvas.clip_rrect(clip, None, true);
    }
    content::draw(canvas, content, &layout, paint);
    let result = paint_children(tree, id, canvas);
    canvas.restore_to_count(count);
    result
}

fn paint_box(canvas: &Canvas, outer: RRect, bounds: Rect, style: &PaintStyle, border: Edges<f32>) {
    shadow::draw_outer(canvas, outer, bounds, style);
    if let Some(background) = &style.background {
        background::draw(canvas, outer, bounds, background);
    }
    let has_border = border != Edges::default();
    if !has_border && style.inner_shadow.is_none() {
        return;
    }
    let inner = geometry::inner_rect(outer, bounds, border);
    if let Some(shadow) = &style.inner_shadow
        && !inner.is_empty()
    {
        shadow::draw_inner(canvas, inner, shadow);
    }
    if has_border {
        border::draw(canvas, outer, inner, border, style.border_color);
    }
}

fn paint_children(tree: &mut TaffyTree<NodeContext>, id: NodeId, canvas: &Canvas) -> Result<()> {
    let z_index = |child| {
        tree.get_node_context(child)
            .map(|node| node.paint.z_index)
            .unwrap_or_default()
    };
    if !tree.child_ids(id).map(z_index).is_sorted() {
        let mut children = tree.children(id)?;
        children.sort_by_key(|&child| z_index(child));
        return children
            .into_iter()
            .try_for_each(|child| paint_node(tree, child, canvas));
    }
    (0..tree.child_count(id)).try_for_each(|index| {
        let child = tree.get_child_id(id, index);
        paint_node(tree, child, canvas)
    })
}
