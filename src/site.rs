use crate::frontmatter::Frontmatter;
use crate::templates;
use serde::Serialize;

#[derive(Serialize)]
pub struct Blog {
    pub frontmatter: Frontmatter,
    pub href: String,
}

// This functions takes the entire markdown string including
// frontmatter. This is because pulldown_cmark skips
// yaml metadata.
pub fn build_blog(frontmatter: &Frontmatter, markdown: &str) -> anyhow::Result<String> {
    let parser = pulldown_cmark::Parser::new_ext(markdown, pulldown_cmark::Options::all());
    let mut body = String::new();
    pulldown_cmark::html::push_html(&mut body, parser);
    let safe_body = ammonia::clean(&body);
    templates::blog(frontmatter, &safe_body)
}

pub fn build_index(title: &str, blogs: Vec<Blog>) -> anyhow::Result<String> {
    templates::index(title, &blogs)
}
