# image-resizer

`image-resizer` is a small Rust command line application for resizing image files to exact pixel dimensions. It accepts one or more image files, one or more folders, or a mix of both. When a folder is provided, the tool walks through that folder recursively, finds supported image files, resizes each one, and writes the resized copy beside the original file. The original image is left untouched unless the output file already exists and you explicitly pass `--force`.

The program is intentionally narrow. It does one job: make resized copies with predictable names. It does not upload images, call a web service, store analytics, create a database, watch folders in the background, or require a configuration file. That simplicity matters because image resizing is often done on private material: personal photos, client assets, screenshots, documents, product images, design exports, thumbnails, or test media. A local-only CLI is easier to understand, audit, run, and delete than a larger application with hidden behavior.

The default output naming scheme is:

```text
original-name_WIDTHxHEIGHT.extension
```

For example, resizing `photo.jpg` to 800 by 600 pixels creates:

```text
photo_800x600.jpg
```

The output goes into the same folder as the source. If the input lives in a nested folder, the output is written into that same nested folder. This makes batch work predictable: you can point the command at a directory tree and every resized file appears next to the file it came from.

## Table of Contents

1. Project goals
2. Privacy and repository safety
3. Supported formats
4. Installation
5. Quick start
6. Command line reference
7. How folder selection works
8. How file selection works
9. Output naming rules
10. Exact resizing behavior
11. Overwrite behavior
12. Examples
13. Recommended workflows
14. Testing and verification
15. Development notes
16. Troubleshooting
17. Security model
18. Limitations
19. Future improvements
20. License and contribution guidance

## Project Goals

The first goal is correctness. If you ask for 1200 by 630 pixels, the output should be exactly 1200 by 630 pixels. Many resizing tools use proportional scaling by default. Proportional scaling is useful for preserving aspect ratio, but it is not always what you need. Social previews, app store images, web card thumbnails, product grids, ad creatives, banners, and fixed-layout design systems often require exact dimensions. This project chooses exact dimensions as the primary behavior.

The second goal is predictability. The program does not move files to a separate global export folder. It writes each resized result next to its source. That makes it simple to inspect the result, compare before and after files, and move only the outputs you want. The suffix includes the dimensions, so a folder can safely contain multiple resized versions of the same source image.

The third goal is local operation. The tool runs on your machine, using the Rust `image` crate for decoding, resizing, and encoding. There is no telemetry. There are no network calls. There is no account system. There is no background service. The command reads local files you explicitly pass and writes local files beside those inputs.

The fourth goal is a lean implementation. The code is small, testable, and direct. The CLI parser is handled by `clap`, error handling is handled by `anyhow`, image traversal is handled by `walkdir`, and image processing is handled by `image`. These dependencies are common Rust crates, and the application logic remains easy to read.

The fifth goal is repository safety. Image folders and image files are ignored by default in `.gitignore`. That is deliberate. A utility like this is likely to be tested against real local photos or screenshots. Those files should not be committed accidentally. The ignore file also excludes build artifacts, operating system files, editor files, environment files, logs, and temporary folders.

## Privacy and Repository Safety

This project is designed so it can be committed to a public or private Git repository without exposing private images or local machine details. The source code does not contain absolute local paths, usernames, API keys, credentials, or sample personal filenames. The README examples use generic names such as `photos`, `image.jpg`, and `source.png`. The tests create temporary synthetic images at runtime instead of relying on checked-in media fixtures.

The `.gitignore` is intentionally conservative. It ignores common image extensions, including JPEG, PNG, GIF, WEBP, TIFF, BMP, ICO, QOI, AVIF, HEIC, HEIF, and RAW-style files. It also ignores common working folders such as `images`, `input`, `inputs`, `output`, `outputs`, `photos`, `resized`, `samples`, and `tmp`. This means you can experiment locally without accidentally staging a folder full of private source images or generated outputs.

Ignoring image files by default is a tradeoff. Some projects intentionally track small sample images for documentation or tests. This project does not need tracked image fixtures because the tests generate images programmatically. If a future maintainer intentionally wants to track a non-private image, they can either rename the folder, add a targeted exception to `.gitignore`, or use `git add -f path/to/file.png`. The default should protect privacy first.

The program itself does not collect personal data. It does not inspect image content beyond decoding pixel data for resizing. It does not upload images. It does not send file paths anywhere. It does not write a history file. It does not create cache entries outside the project build directory. It does not store a list of processed files after the command exits. The only persistent outputs are the resized image files that you explicitly requested.

Most image metadata is not intentionally preserved by the implementation. The tool decodes the source image into pixel data, resizes that pixel data, and saves a new image file. In many practical cases this means metadata such as camera EXIF, GPS coordinates, device information, and original timestamps are not carried into the resized output. That is a useful privacy property, but it should not be treated as a formal metadata-scrubbing guarantee across every format and encoder behavior. If metadata removal is legally or operationally critical, verify the output with a dedicated metadata inspection tool before publishing.

Before committing this project, run:

```sh
git status --short
```

Review every staged and unstaged file. You should expect to commit source files such as `Cargo.toml`, `Cargo.lock`, `.gitignore`, `README.md`, and `src/main.rs`. You should not see personal image files in the status output unless you intentionally forced them into the index.

If you already staged private files by accident, unstage them before committing:

```sh
git restore --staged path/to/private-file.jpg
```

Then verify again:

```sh
git status --short
```

The repository also ignores `.env` files. This CLI does not require environment variables, but ignoring `.env` is still useful because developers often keep local notes, shell variables, or unrelated secrets in project directories while testing tools. An `.env.example` file is allowed if a future version needs documented configuration, but this version does not require one.

## Supported Formats

The CLI recognizes files by extension. Supported extensions are:

```text
bmp
gif
ico
jpg
jpeg
png
qoi
tif
tiff
webp
```

Extension matching is case-insensitive, so `PHOTO.JPG`, `photo.jpg`, and `photo.JpEg` are all treated as supported JPEG inputs. Files without an extension are skipped when discovered inside a folder. Files with unsupported extensions are also skipped when discovered inside a folder.

The current implementation uses the same extension for the output file as the input file. If the input is `banner.webp`, the resized copy is also written as WEBP. If the input is `photo.jpg`, the resized copy is also written as JPEG. This keeps the tool simple and avoids surprising format conversion. A future version could add an explicit `--format` flag, but implicit conversion is not part of the current design.

The tool checks extensions before trying to open a file. That avoids attempting to decode every random file in a folder. It also means a valid image with an unsupported or missing extension will not be processed. Rename the file with a supported extension if you want the CLI to process it.

Format support depends on the Rust `image` crate features enabled in `Cargo.toml`. This project enables common local formats while keeping the dependency set reasonably lean. AVIF is intentionally not enabled in the runtime dependency list because AVIF support pulls in a larger encoder stack. The `.gitignore` still ignores AVIF files because users may have private AVIF images in local folders, and repository privacy should not depend on runtime format support.

## Installation

You need Rust installed. The project was verified with:

```text
cargo 1.89.0
rustc 1.89.0
```

Newer stable Rust versions should generally work. If Rust is not installed, install it from the official Rust toolchain installer:

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

After installing Rust, restart your shell or source the environment file suggested by the installer. Then confirm the toolchain is available:

```sh
rustc --version
cargo --version
```

Clone or enter the project directory, then build:

```sh
cargo build --release
```

The optimized binary will be created under:

```text
target/release/image-resizer
```

You can run the binary directly:

```sh
./target/release/image-resizer --width 800 --height 600 ./photos
```

During development, you can run through Cargo:

```sh
cargo run -- --width 800 --height 600 ./photos
```

The `--` separates Cargo flags from application flags. Everything after `--` is passed to `image-resizer`.

## Quick Start

Resize one image:

```sh
cargo run -- --width 800 --height 600 ./image.jpg
```

Resize every supported image inside a folder:

```sh
cargo run -- --width 800 --height 600 ./photos
```

Resize multiple inputs at once:

```sh
cargo run -- --width 1200 --height 630 ./hero.jpg ./gallery ./thumbnail.png
```

Overwrite existing resized outputs:

```sh
cargo run -- --width 800 --height 600 --force ./photos
```

Build an optimized binary:

```sh
cargo build --release
```

Run the optimized binary:

```sh
./target/release/image-resizer --width 800 --height 600 ./photos
```

Run the test suite:

```sh
cargo test
```

Run the full local verification set:

```sh
cargo fmt --check
cargo check
cargo clippy -- -D warnings
cargo test
```

## Command Line Reference

The command has three required inputs: width, height, and at least one path.

```sh
image-resizer --width <WIDTH> --height <HEIGHT> <PATHS>...
```

The same command through Cargo is:

```sh
cargo run -- --width <WIDTH> --height <HEIGHT> <PATHS>...
```

Arguments:

```text
--width, -w
```

The exact output width in pixels. This value must be greater than zero.

```text
--height, -H
```

The exact output height in pixels. This value must be greater than zero. The short flag is uppercase `-H` because lowercase `-h` is conventionally reserved for help by command line parsers.

```text
--force, -f
```

Overwrite an existing output file. Without this flag, the program refuses to overwrite a resized file that already exists.

```text
paths
```

One or more file or folder paths. Files are processed if their extensions are supported. Folders are searched recursively. Passing both files and folders is allowed.

Examples:

```sh
image-resizer -w 320 -H 240 ./avatar.jpg
image-resizer --width 1920 --height 1080 ./wallpapers
image-resizer -w 1000 -H 1000 --force ./products ./cover.png
```

Help output is available with:

```sh
image-resizer --help
```

Version output is available with:

```sh
image-resizer --version
```

## How Folder Selection Works

When a folder path is supplied, the program walks that folder recursively using `walkdir`. Every regular file in that tree is checked for a supported image extension. Supported files are added to a sorted set of resize jobs. Unsupported files are ignored. Subfolders are followed as normal directories. Symbolic links are not followed.

Recursive folder processing is useful when image files are organized by date, client, product category, export size, or source application. For example, a folder may contain:

```text
photos/
  launch/
    hero.jpg
    social.png
  team/
    portrait-1.webp
    portrait-2.webp
  notes.txt
```

Running:

```sh
image-resizer --width 800 --height 600 ./photos
```

Processes `hero.jpg`, `social.png`, `portrait-1.webp`, and `portrait-2.webp`. It ignores `notes.txt`. The outputs appear beside their source files:

```text
photos/
  launch/
    hero.jpg
    hero_800x600.jpg
    social.png
    social_800x600.png
  team/
    portrait-1.webp
    portrait-1_800x600.webp
    portrait-2.webp
    portrait-2_800x600.webp
  notes.txt
```

The program de-duplicates paths. If you pass a folder and also pass one image inside that folder, that image is resized once. This avoids duplicate work and avoids writing the same output twice in a single run.

Folders are resolved with canonical paths before processing. That gives consistent behavior when the same file is referenced through different relative path forms.

## How File Selection Works

When an individual file path is supplied, the program first verifies that the path exists. If the path exists and has a supported extension, it is added to the resize job set. If the path exists but does not have a supported extension, it is ignored. If none of the supplied paths produce a supported image, the command exits with an error.

This behavior is strict about missing paths. A typo should fail loudly. If you type:

```sh
image-resizer --width 800 --height 600 ./does-not-exist.jpg
```

The command reports that the path does not exist instead of silently doing nothing. That is intentional. Silent success for a missing image would be dangerous in scripts, build jobs, and repeatable media workflows.

If a folder contains unsupported files, those unsupported files are skipped quietly. Folder traversal often encounters text files, project files, system files, and other unrelated assets. Treating every unsupported file as an error would make folder mode noisy. Direct missing paths are errors; unsupported files found during folder traversal are simply not resize jobs.

## Output Naming Rules

The output file is built from the source parent folder, source file stem, requested dimensions, and original extension.

General pattern:

```text
<parent>/<stem>_<width>x<height>.<extension>
```

Input:

```text
assets/card.front.final.png
```

Command:

```sh
image-resizer --width 600 --height 400 assets/card.front.final.png
```

Output:

```text
assets/card.front.final_600x400.png
```

The file stem preserves dots before the final extension. The extension casing is preserved from the input path because the output path uses the original extension string. For example, `PHOTO.JPG` becomes `PHOTO_800x600.JPG`.

The program refuses to overwrite existing output files by default. This protects prior work. If you have already created `photo_800x600.jpg`, running the same command again will fail unless you pass `--force`.

The suffix includes dimensions so one source image can have multiple resized outputs in the same folder:

```text
photo.jpg
photo_320x240.jpg
photo_800x600.jpg
photo_1200x630.jpg
```

This naming scheme is intentionally plain. It works across common file systems, is readable in terminals, and is easy to match with shell scripts.

## Exact Resizing Behavior

The program uses exact resizing. Exact resizing means the output image always has the requested width and height. It does not preserve the original aspect ratio if the requested dimensions have a different ratio from the source image.

For example, a 4000 by 3000 source image has a 4:3 aspect ratio. If you resize it to 1000 by 1000, the output is square. The image content is stretched or squeezed to fit that square. This is correct for a tool whose purpose is exact dimensions, but it is important to understand.

If you need aspect-ratio-preserving behavior, this version does not provide a flag for that. You should either pre-crop the image to the desired aspect ratio before using this tool or extend the program with a new mode such as `--fit`, `--fill`, or `--crop`. The current implementation chooses clarity over multiple resize policies.

The resize filter is `Lanczos3`, provided by the `image` crate. Lanczos filtering is a high-quality resampling method commonly used for photographic resizing. It is slower than nearest-neighbor scaling but produces better visual results for most real images. Since this tool is intended for reliable local batch resizing rather than maximum throughput at any visual cost, `Lanczos3` is a reasonable default.

Animated formats deserve special care. The tool uses the image crate's standard open/save flow. For formats such as GIF, this should be treated as static image resizing, not as a full animated GIF processing pipeline. If preserving animation frames is important, use a dedicated animated image tool. This CLI is focused on straightforward still-image resizing.

## Overwrite Behavior

By default, the program refuses to overwrite an existing output. This is safer for manual work and safer for scripts. If an output already exists, the command exits with an error message that points to the conflicting path.

Example:

```sh
image-resizer --width 800 --height 600 ./photo.jpg
```

If `photo_800x600.jpg` already exists, the command fails. To overwrite it, run:

```sh
image-resizer --width 800 --height 600 --force ./photo.jpg
```

The `--force` flag applies to all outputs in the run. If you process a folder with 100 images and pass `--force`, any matching existing resized outputs are replaced. Use it only when you intentionally want to regenerate outputs.

If a command processes multiple images and one output conflict is found during job collection, the command fails before resizing begins. That behavior avoids partially completed batches caused by a predictable filename conflict. You can resolve the conflict by deleting the old output, choosing different dimensions, or using `--force`.

## Examples

Resize one JPEG to a social preview size:

```sh
image-resizer --width 1200 --height 630 ./cover.jpg
```

Resize one PNG to an app icon preview:

```sh
image-resizer --width 512 --height 512 ./icon.png
```

Resize all product images in a folder to square thumbnails:

```sh
image-resizer --width 1000 --height 1000 ./products
```

Resize screenshots to a fixed documentation width and height:

```sh
image-resizer --width 1440 --height 900 ./screenshots
```

Resize several specific files:

```sh
image-resizer --width 800 --height 600 ./a.jpg ./b.png ./c.webp
```

Resize a folder and one extra file:

```sh
image-resizer --width 900 --height 500 ./campaign ./hero.png
```

Regenerate an existing output:

```sh
image-resizer --width 900 --height 500 --force ./campaign
```

Use the debug build while developing:

```sh
cargo run -- --width 900 --height 500 ./campaign
```

Use the release build for repeated batch work:

```sh
cargo build --release
./target/release/image-resizer --width 900 --height 500 ./campaign
```

## Recommended Workflows

For one-off resizing, running through Cargo is fine:

```sh
cargo run -- --width 800 --height 600 ./photos
```

For repeated use, build the release binary:

```sh
cargo build --release
```

Then either call the binary directly or copy it to a directory on your `PATH`. If you copy it somewhere else, make sure you understand your system's executable search path. The program does not require files from the repository at runtime; it is a standalone binary after compilation.

For privacy-sensitive work, keep source images outside the repository when possible. You can still point the CLI at those external folders:

```sh
image-resizer --width 800 --height 600 /path/to/private/photos
```

The README avoids using real absolute paths because those often contain usernames or organization names. In your own terminal, absolute paths are fine. They are not written into source code or logs by the program, except that the command prints processed input and output paths to standard output while it runs. If terminal logs are captured in your environment, treat those logs as potentially sensitive because file names can reveal private context.

For repeatable media operations, record the command in your project notes without real private path names. For example:

```text
image-resizer --width 1200 --height 630 <campaign-image-folder>
```

This preserves the workflow while avoiding accidental disclosure of client names, user names, or local folder structures.

For repository hygiene, run:

```sh
git status --short
```

before every commit. The `.gitignore` prevents most accidental media staging, but it is still better to inspect the index. Privacy protection should not depend on one layer.

## Testing and Verification

The project includes unit tests in `src/main.rs`. They cover dimension validation, supported extension detection, output path construction, folder collection, duplicate avoidance, overwrite protection, and actual resizing to exact dimensions.

Run tests with:

```sh
cargo test
```

Run formatting verification with:

```sh
cargo fmt --check
```

Run type checking with:

```sh
cargo check
```

Run linting with:

```sh
cargo clippy -- -D warnings
```

The recommended full verification sequence is:

```sh
cargo fmt --check
cargo check
cargo clippy -- -D warnings
cargo test
```

This project is a Rust project, not a TypeScript project. There is no `package.json`, TypeScript compiler configuration, or ESLint configuration. The appropriate equivalent to `npx tsc --noEmit` is `cargo check`. The appropriate Rust linting command is `cargo clippy -- -D warnings`.

The tests generate temporary images during execution. They do not rely on checked-in image fixtures. That keeps the repository small and prevents accidental inclusion of private or copyrighted media. Temporary files are created under system-managed temporary directories and cleaned up by the test helper.

## Development Notes

The main code lives in `src/main.rs`. The implementation is intentionally compact. The important functions are:

```text
collect_jobs
```

Builds the list of resize jobs from user-supplied files and folders. It validates dimensions, resolves paths, recursively collects supported files from folders, de-duplicates inputs, computes output names, and checks overwrite conflicts.

```text
validate_dimensions
```

Rejects zero width and zero height. A zero dimension is not meaningful for output images and should fail before file traversal begins.

```text
normalize_existing_path
```

Ensures a supplied path exists and converts it to a canonical path. This helps avoid duplicate work when the same file is referenced in multiple ways.

```text
collect_folder_images
```

Walks a folder recursively and inserts supported image files into a sorted set.

```text
is_supported_image
```

Checks file extensions against the supported extension list using case-insensitive comparison.

```text
output_path
```

Creates the same-folder output path with the dimension suffix.

```text
resize_exact
```

Opens the image, resizes it with `resize_exact`, and saves the result.

The code uses `BTreeSet` for deterministic ordering and de-duplication. Deterministic ordering makes output more stable across runs, which helps with testing and terminal review.

Errors are returned with context where useful. The command exits with a non-zero status when it cannot complete safely. Examples include missing input paths, invalid dimensions, unsupported batches with no images, image decoding failures, image encoding failures, and output overwrite conflicts.

## Troubleshooting

If the command says a path does not exist, check spelling and shell quoting. Paths with spaces must be quoted:

```sh
image-resizer --width 800 --height 600 "./folder with spaces"
```

If the command says no supported image files were found, confirm the files have supported extensions. A valid image with an unknown extension will be skipped. Rename the file or add support for that extension in the code and dependency features.

If an output already exists, either delete the output, choose a different dimension, or pass `--force`:

```sh
image-resizer --width 800 --height 600 --force ./photos
```

If a resize fails for a specific file, the file may be corrupt, mislabeled, unsupported by the enabled decoder, or unsupported for saving in the requested format. Try opening the source in another image viewer or converting it to PNG or JPEG first.

If the release binary is not found, build it first:

```sh
cargo build --release
```

Then run:

```sh
./target/release/image-resizer --help
```

If Cargo cannot download dependencies, check your network access and Rust installation. Dependency downloads happen at build time, not when running the compiled binary.

If terminal output is too verbose for a large batch, redirect it:

```sh
image-resizer --width 800 --height 600 ./photos > resize.log
```

Remember that logs can contain file names and folder names. If those names are sensitive, do not commit the log. The `.gitignore` excludes `*.log` by default.

## Security Model

This tool processes local image files. Image decoders are complex software, and malformed image files can expose bugs in decoder libraries. Do not run arbitrary untrusted images through any local decoder in a high-trust environment without normal precautions. Keep dependencies updated, run the tool as a regular user, and avoid processing untrusted files in directories that contain valuable unrelated data.

The tool does not require elevated privileges. Do not run it with `sudo`. Running as a normal user limits potential damage from bugs, mistakes, or bad input files.

The tool writes output files beside source files. That means it needs write permission to source folders. If a folder is read-only, resizing will fail when saving the output. Prefer copying images into a normal working folder rather than changing broad file system permissions.

The command does not delete source files. It does not recursively delete folders. It does not modify files in place unless `--force` is used and the output path already exists. Even then, the overwritten file is the resized output path, not the original input path, because output names include the dimension suffix.

The code does not spawn external image programs. All resizing is done through Rust library calls. This avoids shell injection risks from file names because file paths are passed as path values in Rust, not interpolated into shell commands.

## Limitations

The tool does not preserve aspect ratio. It resizes to exact dimensions. This is the core feature, but it can distort images if the requested aspect ratio differs from the source. For aspect-ratio-preserving behavior, a new resize mode would need to be added.

The tool does not crop. If you need a square thumbnail without distortion, crop the source image first or add a crop-and-fill mode.

The tool does not add padding. If you need letterboxing or transparent padding, that would require a fit mode that creates a canvas and places the resized image inside it.

The tool does not convert between formats. Output format follows input extension.

The tool does not provide quality flags for JPEG or WEBP. It uses the default behavior of the image crate's save path. A future version could add explicit encoder configuration.

The tool does not preserve animation pipelines. Treat animated GIF and animated WEBP as outside the intended scope unless you verify the behavior for your exact files.

The tool does not provide parallel batch processing at the application level. The image crate may use internal parallelism for some operations through enabled features, but the program processes jobs in a simple loop. This keeps error behavior straightforward. A future version could add a worker pool if needed.

The tool does not maintain a manifest. It prints each processed input and output path, but it does not write a JSON or CSV report. Redirect terminal output if you need a simple log.

The tool does not watch folders for changes. It is a one-shot command.

## Future Improvements

Potential improvements should preserve the project's core properties: local operation, predictable output, safe defaults, and simple usage.

A `--fit` mode could resize while preserving aspect ratio so the result fits inside the requested box. This would avoid distortion but might produce outputs smaller than the exact requested dimensions unless combined with padding.

A `--fill` mode could preserve aspect ratio while filling the requested dimensions and cropping excess content. This would be useful for thumbnails and social cards.

A `--background` option could define a padding color for transparent or letterboxed outputs.

A `--format` option could allow explicit conversion to PNG, JPEG, or WEBP.

A `--quality` option could configure lossy encoders.

A `--suffix` option could customize output names.

A `--dry-run` option could print planned jobs without writing files.

A `--json` option could emit machine-readable output for scripts.

A `--no-recursive` option could limit folder processing to the top-level directory.

A `--threads` option could control parallel processing for very large batches.

Each of these features has a cost. More flags mean more behavior to document, test, and maintain. The current version is intentionally small because exact resizing is the main job.

## Repository Contents

The repository is expected to contain:

```text
.gitignore
Cargo.lock
Cargo.toml
README.md
src/main.rs
```

`Cargo.toml` defines the package metadata and dependencies.

`Cargo.lock` records exact dependency versions for reproducible application builds. For Rust binary applications, committing `Cargo.lock` is recommended.

`src/main.rs` contains the CLI implementation and tests.

`.gitignore` excludes build outputs, private media files, local working folders, environment files, OS files, editor files, logs, and temporary files.

`README.md` documents usage, privacy behavior, verification, development notes, and limitations.

The repository should not contain `target`, real photo folders, local screenshots, personal media, `.env` files, logs, editor workspace folders, or operating system metadata files.

## Clean Commit Checklist

Before committing, run:

```sh
cargo fmt --check
cargo check
cargo clippy -- -D warnings
cargo test
git status --short
```

Review the status output carefully. A safe commit usually includes code and documentation only. If image files appear, pause and decide whether they are truly intended to be public. In this project, image files should normally not be committed.

If `target` appears, the `.gitignore` is not being applied as expected or the file was already tracked. Build artifacts should not be committed.

If `.env` appears, do not commit it. This project does not need secrets.

If logs appear, inspect them for private file names or local paths. Logs are ignored by default, but already tracked logs require explicit removal from the index.

Use:

```sh
git ls-files
```

to inspect tracked files. Use:

```sh
git check-ignore -v path/to/file
```

to confirm why a file is ignored.

## License and Contribution Guidance

The package metadata declares the project as MIT licensed. If publishing or distributing the repository, include a `LICENSE` file with the full MIT license text. The current package metadata is not a substitute for a license file in contexts where license scanners or downstream consumers expect one.

Contributions should keep the tool simple. New behavior should come with tests. Features that affect output naming, overwrite behavior, recursion, privacy, metadata, or image encoding should be documented in this README. If a feature can accidentally expose private information, the safe default should win.

Good contributions include clearer error messages, additional tests, careful format support, explicit encoder options, dry-run behavior, and well-documented resize modes. Risky contributions include hidden network calls, implicit uploads, automatic deletion of originals, broad metadata preservation without documentation, and checked-in media fixtures.

When changing dependencies, prefer minimal features. Image processing crates can pull in large transitive dependency trees. A smaller build is easier to audit and faster to compile.

When changing `.gitignore`, preserve the privacy-first default. It is better for a developer to force-add one intentional sample image than for another developer to accidentally commit a folder of private photos.

## Practical Notes for Public Release

If you plan to publish this project, do a clean clone or clean checkout first. Build and test from that clean state. This catches missing files and confirms that no local ignored file is required for success.

Suggested release validation:

```sh
git status --short
cargo clean
cargo fmt --check
cargo check
cargo clippy -- -D warnings
cargo test
cargo build --release
./target/release/image-resizer --help
```

The `cargo clean` step removes build outputs, which confirms the project can rebuild from source. The help command confirms the final binary starts correctly.

Before pushing to a remote repository, inspect tracked files:

```sh
git ls-files
```

The list should be short and boring. Source code, Cargo files, `.gitignore`, README, and possibly a license file are expected. Private photos, screenshots, resized outputs, logs, local notes, and environment files are not expected.

This project is intentionally easy to audit. The implementation is short, the dependency list is small for an image tool, the tests generate their own data, and the privacy policy is expressed through both behavior and ignore rules. That combination makes it suitable as a local utility and a safe starting point for a public repository.
