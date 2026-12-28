#[derive(Debug, thiserror::Error, miette::Diagnostic)]
pub enum FontError {
    #[error("failed to load font {0:?}")]
    #[diagnostic(code(nimuo::font))]
    Load(String),

    #[error("font name contains a null character: {0:?}")]
    #[diagnostic(code(nimuo::invalid_font_name))]
    InvalidName(String),

    #[error("text requires a supplied font or enabled system fonts")]
    #[diagnostic(
        code(nimuo::no_fonts),
        help("Use FontsBuilder::font to supply a font or enable system_fonts(true).")
    )]
    NoFonts,
}
