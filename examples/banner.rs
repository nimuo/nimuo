use nimuo::*;
use std::fs;

fn main() -> nimuo::Result<()> {
    let accent = rgb(0x6254ca);
    let copy = view()
        .w(348)
        .px(28)
        .gap(10)
        .align_items(AlignItems::Start)
        .child(
            view().px(12).py(5).bg(rgb(0xe9e6ff)).rounded(20).child(
                text(concat!("v", env!("CARGO_PKG_VERSION")))
                    .font_size(14)
                    .font_weight(FontWeight::SemiBold)
                    .text_color(accent),
            ),
        )
        .child(
            text("Nimuo")
                .font_family("Helvetica Neue")
                .font_weight(FontWeight::Bold)
                .font_size(86)
                .line_height(98)
                .text_color(rgb(0x1c1b42)),
        )
        .child(
            text("Headless UI Framework")
                .font_size(23)
                .font_weight(FontWeight::Medium)
                .text_color(accent),
        )
        .child(
            text("无头渲染，直接输出图像。")
                .font_size(18)
                .text_color(rgb(0x5a5c7b)),
        );
    let root = view()
        .size_full()
        .bg(rgb(0xf7f7ff))
        .flex_direction(FlexDirection::Row)
        .align_items(AlignItems::Center)
        .justify_content(JustifyContent::Center)
        .child(copy)
        .child(
            image(include_bytes!("assets/lavender.png"))
                .size(300, 300)
                .object_fit(ObjectFit::Contain),
        );
    let options = RenderOptions {
        width: 720,
        height: 420,
        scale_factor: 2.0,
        ..Default::default()
    };
    fs::create_dir_all("target")?;
    render(root, options)?.save_png("target/banner.png")
}
