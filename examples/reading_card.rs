use nimuo::*;
use std::fs;

fn row(view: View) -> View {
    view.flex_direction(FlexDirection::Row)
        .align_items(AlignItems::Center)
        .gap(14)
}

fn reading_card(chapter: Option<&str>, progress: u8, glow: bool) -> View {
    let header = view()
        .map(row)
        .when_some(chapter, |header, chapter| {
            header.child(
                view().px(13).py(5).rounded(20).bg(rgba(0xb69bff33)).child(
                    text(chapter)
                        .font_size(14)
                        .font_weight(FontWeight::SemiBold)
                        .text_color(rgb(0xeadfff)),
                ),
            )
        })
        .child(
            text("睡前故事  ·  6 分钟")
                .font_size(14)
                .text_color(rgb(0xc4bde8)),
        );
    let excerpt = rich_text()
        .w(360)
        .font_size(19)
        .line_height(32)
        .text_color(rgb(0xe2defb))
        .max_lines(2)
        .ellipsis(true)
        .child(
            span("「晚安，月亮。」")
                .text_color(rgb(0xffdfac))
                .font_weight(FontWeight::Medium),
        )
        .child("小满把信放在窗台上，用一颗玻璃糖压住信角，等夜风来收走她的小秘密。");
    let progress = progress.min(100);
    let footer = view()
        .map(row)
        .child(
            view().size(250, 5).rounded(5).bg(rgba(0xffffff30)).child(
                view()
                    .size(percent(progress), 5)
                    .rounded(5)
                    .bg(rgb(0xd1bdff)),
            ),
        )
        .child(
            text(format!("{progress}%"))
                .font_size(15)
                .font_weight(FontWeight::SemiBold)
                .text_color(rgb(0xe3dbff)),
        );
    let copy = view()
        .gap(22)
        .align_items(AlignItems::Start)
        .child(header)
        .child(
            text("给月亮的信")
                .font_size(54)
                .font_weight(FontWeight::Bold)
                .text_color(rgb(0xffffff)),
        )
        .child(excerpt)
        .child(footer);

    view()
        .size_full()
        .bg_linear(110, [rgb(0x101433), rgb(0x29215d), rgb(0x5834a8)])
        .when(glow, |card| {
            card.child(
                view()
                    .position(Position::Absolute)
                    .left(320)
                    .top(-50)
                    .size(480, 480)
                    .bg_radial([
                        rgba(0xc399ffff),
                        rgba(0x9861ffad),
                        rgba(0x915aff00),
                        rgba(0x915aff00),
                    ]),
            )
        })
        .flex_direction(FlexDirection::Row)
        .align_items(AlignItems::Center)
        .justify_content(JustifyContent::Center)
        .child(copy)
        .child(
            image(include_bytes!("assets/lavender.png"))
                .size(310, 310)
                .object_fit(ObjectFit::Contain),
        )
}

fn main() -> nimuo::Result<()> {
    let options = RenderOptions {
        width: 760,
        height: 380,
        scale_factor: 2.0,
        ..Default::default()
    };
    fs::create_dir_all("target")?;
    render(reading_card(Some("第 08 章"), 68, true), options)?.save_png("target/reading_card.png")
}
