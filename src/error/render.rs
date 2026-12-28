#[derive(Debug, thiserror::Error, miette::Diagnostic)]
pub enum RenderError {
    #[error("image dimensions must be positive and fit a Skia raster buffer")]
    #[diagnostic(code(nimuo::invalid_dimensions))]
    InvalidDimensions,

    #[error("scale factor must be finite and positive")]
    #[diagnostic(code(nimuo::invalid_scale))]
    InvalidScale,

    #[error("failed to allocate raster surface")]
    #[diagnostic(
        code(nimuo::surface_allocation),
        help("Try reducing the width, height, or scale factor.")
    )]
    SurfaceAllocation,
}
