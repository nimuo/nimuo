#[derive(Debug, thiserror::Error, miette::Diagnostic)]
pub enum ImageError {
    #[error("failed to decode image")]
    #[diagnostic(code(nimuo::image_decode))]
    Decode,

    #[error("failed to decode SVG document")]
    #[diagnostic(
        code(nimuo::svg_decode),
        help("Check the SVG markup, dimensions, and viewBox.")
    )]
    SvgDecode,

    #[error("failed to encode PNG")]
    #[diagnostic(code(nimuo::png_encode))]
    PngEncode,

    #[error("failed to read RGBA pixels")]
    #[diagnostic(code(nimuo::pixel_read))]
    PixelRead,
}
