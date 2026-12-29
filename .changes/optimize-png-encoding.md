---
"nimuo": patch:perf
---

Use fast lossless PNG compression by default in `Image::to_png` and `Image::save_png`. Files may be larger. Keep the existing encoder for images with non-sRGB color profiles.
