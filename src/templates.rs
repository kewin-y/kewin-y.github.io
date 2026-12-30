use std::sync::LazyLock;

use anyhow::{Context, Result};
use minijinja::{Environment, Value, context, value::Serde};

use crate::{frontmatter::Frontmatter, site::Blog};

static ENV: LazyLock<Environment<'static>> = LazyLock::new(|| {
    let mut env = Environment::new();
    env.add_template("base.html", include_str!("../templates/base.html"))
        .expect("failed to load base.html template");
    env.add_template("blog.html", include_str!("../templates/blog.html"))
        .expect("failed to load blog.html template");
    env.add_template("index.html", include_str!("../templates/index.html"))
        .expect("failed to load index.html template");
    env
});

fn render(name: &str, ctx: impl Into<Value>) -> Result<String> {
    ENV.get_template(name)
        .with_context(|| format!("Failed to load template {name}"))?
        .render(ctx)
        .with_context(|| format!("Failed to render template {name}"))
}

pub fn blog(frontmatter: &Frontmatter, content: &str) -> Result<String> {
    render(
        "blog.html",
        context! {
            frontmatter => Serde(frontmatter),
            content => content,
        },
    )
}

pub fn index(title: &str, blogs: &[Blog]) -> Result<String> {
    render(
        "index.html",
        context! {
            title => title,
            blogs => Serde(blogs),
        },
    )
}
