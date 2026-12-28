# Project artwork

The [project README](../../README.md) uses three PNGs. The banner opens the
page. The chip and guardian illustrate hardware requirements and security limits.

| Asset | Use |
| --- | --- |
| [`ipi-nft-banner.png`](ipi-nft-banner.png) | Exported 2880 × 960 README banner in the secure-element icon's navy and blue palette, with the original icon on the right. |
| [`ipi-nft.svg`](ipi-nft.svg) | Self-contained, editable source for the README banner. |
| [`secure-element.png`](secure-element.png) | IPI chip icon and sample input for the [metadata walkthrough](../../README.md#prepare-an-item). |
| [`secure-element-dog.png`](secure-element-dog.png) | Security guardian artwork for the “Infinite security” section. |

Reference these assets with relative paths. Keep source PNGs at their original quality and use display widths in the README to size them.

After changing the sample icon, run the [metadata walkthrough](../../README.md#prepare-an-item)
with a fresh output directory and the [local ROM host](../../README.md#quick-start).
Compare `sha256sum docs/assets/secure-element.png` from the repository root
with `imageSha256` in the generated `manifest.json`. The CLI accepts at
most 1 MiB and leaves the sample unpublished.

The SVG embeds the original `secure-element.png` bytes so the same icon displays
when the SVG stands alone. Refresh the embedded image when the icon changes,
export the PNG again and inspect it at desktop and narrow widths. A change to
the icon bytes also changes the sample metadata hash and image CID.
