# Changelog

## [1.0.1]

### Performance Improvements

- [`a712ae1`](https://github.com/nimuo/nimuo/commit/a712ae1f537669bb9be0927d402ac14eb6f3ba0e) Use fast lossless PNG compression by default in `Image::to_png` and `Image::save_png`. Files may be larger. Keep the existing encoder for images with non-sRGB color profiles.

## [1.0.0]

### New Features

- [`12de894`](https://github.com/nimuo/nimuo/commit/12de894c50c73753a6e5280c692d83dcb6cff071) Set spacing, border widths and colors per side and round corners individually. Apply layered and inset shadows, blur, glow, transforms and z-index. Expand Flex and Grid layouts with aspect ratios and grid spans. Preload reusable images with `Image::open` and `Image::from_bytes`.

### Breaking Changes

- [`12de894`](https://github.com/nimuo/nimuo/commit/12de894c50c73753a6e5280c692d83dcb6cff071) Remove the six element `*Data` types and `RenderFonts` from the crate root. Use `View`, `Text`, `RichText`, `ImageElement`, `Svg`, or `Canvas` for element type annotations and `RenderOptions::font` or `RenderOptions::fonts` to configure fonts.

## [0.5.0]

### New Features

- [`6a7b890`](https://github.com/nimuo/nimuo/commit/6a7b890e42efeb2f1b5cb0d2cc92115fe419272a) Compose elements with `map`, `when`, and `when_some`, control text overflow with `max_lines` and `ellipsis`, and add gradient backgrounds with `bg_linear` and `bg_radial`.

## [0.4.0]

### New Features

- [`5f41370`](https://github.com/nimuo/nimuo/commit/5f41370719b7b99a091bea3ec32a7645cbf9830c) Add `backdrop_blur()` to blur the area behind an element while keeping its content sharp.

## [0.3.0]

### New Features

- [`e577f37`](https://github.com/nimuo/nimuo/commit/e577f37ef22280d6997b6787997dc7c19a94d168) Add `rich_text()` and `span()` to style text within a paragraph. Use `canvas()` for custom drawing with Skia, now available through `nimuo::skia`.

## [0.2.0]

### New Features

- [`552f19b`](https://github.com/nimuo/nimuo/commit/552f19b340e5add31026a66c11813f5d7668553e) Introduce headless UI rendering with Taffy and Skia. Use Flexbox to lay out text, images, and SVGs, then render the result to a PNG.
