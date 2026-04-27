use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail, Context, Result};
use clap::Parser;
use image::imageops::FilterType;
use walkdir::WalkDir;

const SUPPORTED_EXTENSIONS: &[&str] = &[
    "bmp", "gif", "ico", "jpg", "jpeg", "png", "qoi", "tif", "tiff", "webp",
];

#[derive(Debug, Parser)]
#[command(author, version, about)]
struct Args {
    /// Exact output width in pixels.
    #[arg(short, long)]
    width: u32,

    /// Exact output height in pixels.
    #[arg(short = 'H', long)]
    height: u32,

    /// Image files and/or folders containing images.
    #[arg(required = true)]
    paths: Vec<PathBuf>,

    /// Overwrite existing output files.
    #[arg(short, long)]
    force: bool,
}

#[derive(Debug, Clone, Eq, PartialEq)]
struct ResizeJob {
    input: PathBuf,
    output: PathBuf,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let jobs = collect_jobs(&args.paths, args.width, args.height, args.force)?;

    if jobs.is_empty() {
        bail!("no supported image files found");
    }

    let mut completed = 0usize;
    for job in &jobs {
        resize_exact(&job.input, &job.output, args.width, args.height)
            .with_context(|| format!("failed to resize {}", job.input.display()))?;
        completed += 1;
        println!("{} -> {}", job.input.display(), job.output.display());
    }

    println!("resized {completed} image(s)");
    Ok(())
}

fn collect_jobs(paths: &[PathBuf], width: u32, height: u32, force: bool) -> Result<Vec<ResizeJob>> {
    validate_dimensions(width, height)?;

    let mut images = BTreeSet::new();
    for path in paths {
        let path = normalize_existing_path(path)?;
        if path.is_dir() {
            collect_folder_images(&path, &mut images)?;
        } else if is_supported_image(&path) {
            images.insert(path);
        }
    }

    images
        .into_iter()
        .map(|input| {
            let output = output_path(&input, width, height)?;
            if output.exists() && !force {
                bail!(
                    "output already exists: {} (use --force to overwrite)",
                    output.display()
                );
            }
            Ok(ResizeJob { input, output })
        })
        .collect()
}

fn validate_dimensions(width: u32, height: u32) -> Result<()> {
    if width == 0 || height == 0 {
        bail!("width and height must both be greater than zero");
    }

    Ok(())
}

fn normalize_existing_path(path: &Path) -> Result<PathBuf> {
    if !path.exists() {
        bail!("path does not exist: {}", path.display());
    }

    path.canonicalize()
        .with_context(|| format!("failed to resolve {}", path.display()))
}

fn collect_folder_images(folder: &Path, images: &mut BTreeSet<PathBuf>) -> Result<()> {
    for entry in WalkDir::new(folder).follow_links(false) {
        let entry = entry.with_context(|| format!("failed to read {}", folder.display()))?;
        if entry.file_type().is_file() && is_supported_image(entry.path()) {
            images.insert(entry.path().to_path_buf());
        }
    }

    Ok(())
}

fn is_supported_image(path: &Path) -> bool {
    path.extension()
        .and_then(OsStr::to_str)
        .map(|extension| {
            SUPPORTED_EXTENSIONS
                .iter()
                .any(|supported| extension.eq_ignore_ascii_case(supported))
        })
        .unwrap_or(false)
}

fn output_path(input: &Path, width: u32, height: u32) -> Result<PathBuf> {
    let parent = input
        .parent()
        .ok_or_else(|| anyhow!("image has no parent folder: {}", input.display()))?;
    let stem = input
        .file_stem()
        .and_then(OsStr::to_str)
        .ok_or_else(|| anyhow!("image has no valid file name: {}", input.display()))?;
    let extension = input
        .extension()
        .and_then(OsStr::to_str)
        .ok_or_else(|| anyhow!("image has no file extension: {}", input.display()))?;

    Ok(parent.join(format!("{stem}_{width}x{height}.{extension}")))
}

fn resize_exact(input: &Path, output: &Path, width: u32, height: u32) -> Result<()> {
    let image = image::open(input)?;
    let resized = image.resize_exact(width, height, FilterType::Lanczos3);
    resized.save(output)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{GenericImageView, RgbImage};
    use tempfile::tempdir;

    #[test]
    fn rejects_zero_dimensions() {
        assert!(validate_dimensions(0, 100).is_err());
        assert!(validate_dimensions(100, 0).is_err());
        assert!(validate_dimensions(100, 100).is_ok());
    }

    #[test]
    fn detects_supported_extensions_case_insensitively() {
        assert!(is_supported_image(Path::new("photo.JPG")));
        assert!(is_supported_image(Path::new("photo.webp")));
        assert!(!is_supported_image(Path::new("photo.txt")));
        assert!(!is_supported_image(Path::new("photo")));
    }

    #[test]
    fn creates_output_path_in_same_folder() {
        let input = Path::new("/tmp/source/my.photo.jpg");
        let output = output_path(input, 320, 240).unwrap();
        assert_eq!(output, Path::new("/tmp/source/my.photo_320x240.jpg"));
    }

    #[test]
    fn collects_files_and_folders_without_duplicates() {
        let dir = tempdir().unwrap();
        let nested = dir.path().join("nested");
        std::fs::create_dir(&nested).unwrap();

        let image_path = dir.path().join("a.png");
        let nested_image_path = nested.join("b.JPG");
        let text_path = nested.join("note.txt");
        write_test_image(&image_path, 16, 16);
        write_test_image(&nested_image_path, 16, 16);
        std::fs::write(text_path, "not an image").unwrap();

        let jobs =
            collect_jobs(&[dir.path().to_path_buf(), image_path.clone()], 8, 6, false).unwrap();

        assert_eq!(jobs.len(), 2);
        assert!(jobs
            .iter()
            .any(|job| job.input == image_path.canonicalize().unwrap()));
        assert!(jobs
            .iter()
            .any(|job| job.input == nested_image_path.canonicalize().unwrap()));
    }

    #[test]
    fn refuses_to_overwrite_without_force() {
        let dir = tempdir().unwrap();
        let image_path = dir.path().join("a.png");
        let output = dir.path().join("a_8x6.png");
        write_test_image(&image_path, 16, 16);
        std::fs::write(output, "existing").unwrap();

        let error = collect_jobs(&[image_path], 8, 6, false).unwrap_err();
        assert!(error.to_string().contains("output already exists"));
    }

    #[test]
    fn resizes_image_to_exact_dimensions() {
        let dir = tempdir().unwrap();
        let input = dir.path().join("source.png");
        let output = dir.path().join("source_13x7.png");
        write_test_image(&input, 32, 24);

        resize_exact(&input, &output, 13, 7).unwrap();

        let resized = image::open(output).unwrap();
        assert_eq!(resized.dimensions(), (13, 7));
    }

    fn write_test_image(path: &Path, width: u32, height: u32) {
        let image = RgbImage::from_pixel(width, height, image::Rgb([20, 40, 60]));
        image.save(path).unwrap();
    }
}
