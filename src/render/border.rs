use skia_safe::{
    BlendMode, Canvas, FilterMode, IRect, Matrix, Paint, Path, PathBuilder, PictureRecorder, Point,
    RRect, Rect, Shader, TileMode, shaders,
};
use taffy::Rect as Edges;

use crate::Color;

const MAX_TILE_AREA: i64 = 2048 * 2048;

pub(super) fn draw(
    canvas: &Canvas,
    outer: RRect,
    inner: RRect,
    widths: Edges<f32>,
    colors: Edges<Color>,
) {
    let Some(shader) = border_shader(canvas, outer.rect(), &inner, widths, colors) else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_anti_alias(true).set_shader(shader);
    if inner.is_empty() {
        canvas.draw_rrect(outer, &paint);
    } else {
        canvas.draw_drrect(outer, inner, &paint);
    }
}

fn border_shader(
    canvas: &Canvas,
    bounds: &Rect,
    inner: &RRect,
    widths: Edges<f32>,
    colors: Edges<Color>,
) -> Option<Shader> {
    let colors = [colors.top, colors.right, colors.bottom, colors.left];
    let widths = [widths.top, widths.right, widths.bottom, widths.left];
    let mut active = (0..4).filter(|&i| widths[i] > 0.0);
    let first = active.next()?;
    if active.clone().all(|i| colors[i] == colors[first]) {
        return Some(shaders::color(colors[first].to_skia()));
    }
    let matrix = canvas.local_to_device_as_3x3();
    let inverse = matrix.invert()?;
    let (mut rect, _) = matrix.map_rect(bounds);
    if !rect.intersect(Rect::from_irect(canvas.device_clip_bounds()?)) {
        return None;
    }
    let left = rect.left.floor();
    let top = rect.top.floor();
    let width = (rect.right.ceil() - left) as i32;
    let height = (rect.bottom.ceil() - top) as i32;
    let origin = Point::new(left, top);
    let paths = edge_paths(bounds, &inverse, origin, width, height, widths, first);
    let mut paint = Paint::default();
    paint.set_blend_mode(BlendMode::Src).set_anti_alias(false);
    let mut result: Option<Shader> = None;
    let mut record = |x: i32, y: i32, w: i32, h: i32, mode: TileMode| {
        if w <= 0 || h <= 0 {
            return Some(());
        }
        let tile = Rect::from_wh(w as f32, h as f32);
        let mut recorder = PictureRecorder::new();
        let layer = recorder.begin_recording(tile, false);
        layer.clear(colors[first].to_skia());
        layer.translate((-(x as f32), -(y as f32)));
        for i in active.clone() {
            paint.set_color(colors[i].to_skia());
            layer.draw_path(&paths[i], &paint);
        }
        let picture = recorder.finish_recording_as_picture(None)?;
        let mut local = inverse;
        local.pre_translate((left + x as f32, top + y as f32));
        let strip = picture.to_shader((mode, TileMode::Decal), FilterMode::Nearest, &local, None);
        result = Some(match result.take() {
            Some(previous) => shaders::blend(BlendMode::SrcOver, previous, strip),
            None => strip,
        });
        Some(())
    };
    if let Some(hole) = tile_hole(inner, &matrix, origin, width, height) {
        record(0, 0, width, hole.top, TileMode::Decal)?;
        record(0, hole.bottom, width, height - hole.bottom, TileMode::Decal)?;
        record(0, hole.top, hole.left, hole.height(), TileMode::Decal)?;
        record(
            hole.right,
            hole.top,
            width - hole.right,
            hole.height(),
            TileMode::Decal,
        )?;
        return result;
    }
    let strip_height = (MAX_TILE_AREA as i32 / width.max(1)).max(1);
    for y in (0..height).step_by(strip_height as usize) {
        record(0, y, width, strip_height.min(height - y), TileMode::Clamp)?;
    }
    result
}

fn edge_paths(
    bounds: &Rect,
    inverse: &Matrix,
    origin: Point,
    width: i32,
    height: i32,
    widths: [f32; 4],
    first: usize,
) -> [Path; 4] {
    let mut paths = [(); 4].map(|()| PathBuilder::new());
    for y in 0..height {
        let distances_at = |x: i32| {
            let x = origin.x + x as f32 + 0.5;
            let y = origin.y + y as f32 + 0.5;
            let apply = |a: f32, b: f32, c: f32| x.mul_add(a, y.mul_add(b, c));
            let p = if inverse.has_perspective() {
                inverse.map_point((x, y))
            } else {
                Point::new(
                    apply(inverse.scale_x(), inverse.skew_x(), inverse.translate_x()),
                    apply(inverse.skew_y(), inverse.scale_y(), inverse.translate_y()),
                )
            };
            [
                p.y - bounds.top,
                bounds.right - p.x,
                bounds.bottom - p.y,
                p.x - bounds.left,
            ]
        };
        let tied = tied_edges([distances_at(0), distances_at(width - 1)], widths, bounds);
        let side = |x| {
            let distances = distances_at(x);
            let mut nearest = 1e30;
            let mut index = first;
            for i in 0..4 {
                if widths[i] > 0.0 && distances[i] < nearest * widths[i] {
                    nearest = distances[i] / widths[i];
                    index = i;
                }
            }
            index
        };
        let mut start = 0;
        let last = side(width - 1);
        while start < width {
            let index = side(start);
            let mut end = width;
            if tied {
                end = start + 1;
                while end < width && side(end) == index {
                    end += 1;
                }
            } else if index != last {
                let mut lo = start;
                end = width - 1;
                while end - lo > 1 {
                    let mid = lo + (end - lo) / 2;
                    if side(mid) == index {
                        lo = mid;
                    } else {
                        end = mid;
                    }
                }
            }
            if index != first {
                paths[index].add_rect(
                    Rect::new(start as f32, y as f32, end as f32, (y + 1) as f32),
                    None,
                    None,
                );
            }
            start = end;
        }
    }
    paths.map(|mut path| path.detach())
}

fn tied_edges(endpoints: [[f32; 4]; 2], widths: [f32; 4], bounds: &Rect) -> bool {
    let tolerance = 16.0 * f32::EPSILON * bounds.width().max(bounds.height());
    (0..4).any(|i| {
        widths[i] > 0.0
            && (i + 1..4).any(|j| {
                widths[j] > 0.0
                    && endpoints.iter().all(|d| {
                        let a = d[i] * widths[j];
                        let b = d[j] * widths[i];
                        (a - b).abs() <= tolerance * widths[i].max(widths[j])
                    })
            })
    })
}

fn tile_hole(
    inner: &RRect,
    matrix: &Matrix,
    origin: Point,
    width: i32,
    height: i32,
) -> Option<IRect> {
    if i64::from(width) * i64::from(height) <= MAX_TILE_AREA
        || inner.is_empty()
        || matrix.has_perspective()
        || matrix.skew_x() != 0.0
        || matrix.skew_y() != 0.0
    {
        return None;
    }
    let radius = inner
        .radii_ref()
        .iter()
        .fold(0.0_f32, |r, v| r.max(v.x).max(v.y));
    let (hole, _) = matrix.map_rect(inner.rect());
    let dx = radius * matrix.scale_x().abs() + 2.0;
    let dy = radius * matrix.scale_y().abs() + 2.0;
    let x0 = ((hole.left - origin.x + dx).ceil() as i32).clamp(0, width);
    let x1 = ((hole.right - origin.x - dx).floor() as i32).clamp(0, width);
    let y0 = ((hole.top - origin.y + dy).ceil() as i32).clamp(0, height);
    let y1 = ((hole.bottom - origin.y - dy).floor() as i32).clamp(0, height);
    let thickness = x0.max(width - x1).max(y0).max(height - y1);
    (x0 < x1 && y0 < y1 && i64::from(width.max(height)) * i64::from(thickness) <= MAX_TILE_AREA)
        .then(|| IRect::new(x0, y0, x1, y1))
}
