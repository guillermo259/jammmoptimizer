---
name: jammmoptimizer
description: Optimize local image folders with JammmOptimizer. Use it to compress batches, convert to WebP, AVIF, JPEG or PNG, generate several sizes and measure the savings per file.
---

# Optimize images in batches

Spanish version: [SKILL.md](SKILL.md).

Use the JammmOptimizer MCP tools if they are connected to the user's folder. If you work from a terminal, use `jammm` with `--ai`. Call `jammm_capabilities` or `jammm --capabilities` if you need to know formats, parameters or defaults.

Identify the input folder and limit the batch to the requested images. The scan includes subfolders and skips the `optimized/` and `originals/` folders of earlier batches, which JammmOptimizer marks. Use `--include-generated` or `includeGenerated: true` only if the user asks to reprocess them. Use explicit paths. Pick a different destination for each configuration and keep the originals as requested. Only use `--overwrite` when the user has authorized replacing earlier results.

Use `--file` and `--exclude` for selection, `--estimate --all` for per-image measurements and `--summary` for totals and errors. Check `targetMet` for size targets. Use `--resume` with identical settings after interruption. Only use `--first-frame` if the user wants a static image.

If the user asks for a dry run or you want to review the destinations, use `jammm_plan` or the following command adapted to the batch.

```bash
jammm webp ./photos -o ./web -q 75 --sizes 480,800 --dry-run --ai
```

If the user wants to know how much would be saved before converting, use `jammm_estimate` or `jammm webp ./photos --estimate --ai`. It is an estimate made from a sample: present it as such when `estimate.exact` is `false`, and mention `sampleFraction` if it is low. It writes no results.

To run the conversion, use `jammm_optimize` or remove `--dry-run`. In MCP the arguments are a JSON object with paths relative to the configured root. For example, `{"input":"photos","output":"web","format":"webp","quality":75,"sizes":"480,800"}`. The `sizes` field is a string. Without a base width, scales use the width of the oriented image. Small images keep their maximum width.

To diagnose installation problems use `jammm doctor --ai`; it changes nothing. Do not run `jammm update --yes` or `jammm uninstall --yes` unless the user asked for it. Without `--yes` they only report.

Messages come out in Spanish or English depending on the machine language. If you need stable text, run with `JAMMM_LANG=en`; JSON keys do not change. The default results folder is `./resultado` in Spanish and `./output` in English, so pass `-o` if the user expects a specific one.

Read the JSON even if the process exits with code 1. Check `error.message` for global errors and `results[].error` for individual failures. Report the processed images, variants, failures, final folder and the savings measured in `summary.reductionPercent`. A negative number means an increase. A dry run only knows plans and widths, with no measured savings. Encoder quality is not the same as the percentage of visual loss. In a long MCP conversion you can ask for progress with `_meta.progressToken` and cancel it with `notifications/cancelled`; the server does not answer the cancelled request and the files already written remain. In MCP you can send `detail: "summary"` to omit `results` and shrink the response for large batches.
