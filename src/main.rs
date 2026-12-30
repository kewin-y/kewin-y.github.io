mod frontmatter;
mod site;
mod templates;
use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::Context;
use walkdir::WalkDir;

use crate::site::Blog;

const CONTENT_DIR: &str = "content";
const OUTPUT_DIR: &str = "output";
const BLOG_DIR: &str = "output/blogs";
const PUBLIC_DIR: &str = "public";

pub fn swap_prefix(path: &PathBuf, old_prefix: &str, new_prefix: &str) -> PathBuf {
    let remainder = path.strip_prefix(old_prefix).unwrap_or(Path::new(path));
    let output_file = Path::new(new_prefix).join(remainder);
    output_file
}

fn is_md_file(path: &Path) -> bool {
    path.is_file() && path.extension().is_some_and(|ext| ext == "md")
}

fn write_all_blogs() -> anyhow::Result<Vec<Blog>> {
    let md_files = fs::read_dir(CONTENT_DIR)
        .with_context(|| format!("Failed to read files from {}", CONTENT_DIR))?;

    let mut blogs: Vec<Blog> = Vec::new();

    for entry in md_files {
        let entry = entry?;
        let path = entry.path();

        if !is_md_file(&path) {
            eprintln!("{} is not a markdown file. Skipping ..", path.display());
            continue;
        }
        if path.file_stem().is_some_and(|stem| stem == "index") {
            eprintln!("Skipping file with stem \"index\" ..");
            continue;
        }

        let markdown = fs::read_to_string(&path)
            .with_context(|| format!("Could not read markdown from {}", path.display()))?;
        let frontmatter = frontmatter::parse_frontmatter(&markdown)
            .with_context(|| format!("Could not parse frontmatter for {}", path.display()))?;
        let blog = site::build_blog(&frontmatter, &markdown);
        let mut output_file = swap_prefix(&path, CONTENT_DIR, BLOG_DIR);
        output_file.set_extension("html");

        // TODO: Probably should do a regex test for slugs
        let href = output_file
            .strip_prefix(OUTPUT_DIR)?
            .to_string_lossy()
            .into_owned();

        fs::write(output_file, blog.into_string())?;

        blogs.push(Blog { frontmatter, href });
    }

    blogs.sort_by(|a, b| b.frontmatter.date.cmp(&a.frontmatter.date));

    Ok(blogs)
}

fn copy_public() -> anyhow::Result<()> {
    for result in WalkDir::new("public") {
        let entry = result?;

        if entry.path_is_symlink() || entry.path().is_dir() {
            continue;
        }

        let p = entry.path().to_path_buf();
        let output = swap_prefix(&p, PUBLIC_DIR, OUTPUT_DIR);
        let parent = output.parent().unwrap();

        // Safe to unwrap since swap_prefix adds prefixes to thing
        if !fs::exists(parent)? {
            fs::create_dir_all(parent)
                .with_context(|| format!("Failed to make directory {} ..", &parent.display()))?;
        }
        eprintln!("Copying {} to {} ..", &p.display(), &output.display());

        fs::copy(&p, &output).with_context(|| {
            format!(
                "Failed to copy {} to {} ..",
                &p.display(),
                &output.display()
            )
        })?;
    }

    Ok(())
}

fn write_index(index: maud::PreEscaped<String>) -> anyhow::Result<()> {
    let output_file = Path::new(OUTPUT_DIR).join("index.html");
    fs::write(&output_file, index.into_string())
        .with_context(|| format!("Failed to write index file ({})", &output_file.display()))
}

fn main() -> anyhow::Result<()> {
    // Prep
    if Path::is_dir(Path::new(OUTPUT_DIR)) {
        eprintln!("{} already exists. Removing ..", OUTPUT_DIR);
        fs::remove_dir_all(OUTPUT_DIR)?;
    }

    let blogs_dir = Path::new(OUTPUT_DIR).join("blogs");
    fs::create_dir(OUTPUT_DIR)?;
    fs::create_dir(blogs_dir)?;

    // Site Creation
    // copy_public_files()?;
    copy_public()?;

    let blogs = write_all_blogs()?;
    write_index(site::build_index("Kevin Yu", blogs))?;

    eprintln!("Succesfully generated site at ./output");

    Ok(())
}
