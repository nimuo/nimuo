---
"nimuo": major:breaking
---

Remove the six element `*Data` types and `RenderFonts` from the crate root. Use `View`, `Text`, `RichText`, `ImageElement`, `Svg`, or `Canvas` for element type annotations and `RenderOptions::font` or `RenderOptions::fonts` to configure fonts.
