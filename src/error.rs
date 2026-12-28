mod font;
pub use font::FontError;

mod image;
pub use image::ImageError;

mod render;
pub use render::RenderError;

#[derive(Debug, thiserror::Error, miette::Diagnostic)]
pub enum Error {
    #[error(transparent)]
    #[diagnostic(transparent)]
    Font(#[from] FontError),

    #[error(transparent)]
    #[diagnostic(transparent)]
    Render(#[from] RenderError),

    #[error(transparent)]
    #[diagnostic(transparent)]
    Image(#[from] ImageError),

    #[error("layout failed: {0}")]
    #[diagnostic(code(nimuo::layout))]
    Layout(#[from] taffy::TaffyError),

    #[error("{0}")]
    #[diagnostic(code(nimuo::io))]
    Io(#[from] std::io::Error),
}
