use std::collections::BTreeSet;

use katex::{KatexContext, OutputFormat, Settings, render_to_string};
use pulldown_cmark::{CodeBlockKind, CowStr, Event, Options, Parser, Tag, TagEnd, html};
use rustc_lexer::{LiteralKind, TokenKind};
use url::Url;

use crate::media_id;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heading {
    pub id: String,
    pub title: String,
    pub level: u8,
}

/// HTML produced by the Markdown policy. Raw source HTML is escaped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Markup {
    html: String,
    pub headings: Vec<Heading>,
}

impl Markup {
    pub fn html(&self) -> &str {
        &self.html
    }
}

fn parser(source: &str) -> Parser<'_> {
    Parser::new_ext(
        source,
        Options::ENABLE_TABLES
            | Options::ENABLE_FOOTNOTES
            | Options::ENABLE_STRIKETHROUGH
            | Options::ENABLE_TASKLISTS
            | Options::ENABLE_MATH,
    )
}

fn managed(url: &str) -> Option<&str> {
    url.strip_prefix("/media/")
        .filter(|id| media_id(id).is_ok())
}

pub fn managed_images(source: &str) -> BTreeSet<String> {
    parser(source)
        .filter_map(|event| match event {
            Event::Start(Tag::Image { dest_url, .. }) => managed(&dest_url).map(str::to_owned),
            _ => None,
        })
        .collect()
}

pub fn plain_text(source: &str) -> String {
    let mut text = String::new();
    for event in parser(source) {
        match event {
            Event::Text(value) | Event::Code(value) => text.push_str(&value),
            Event::SoftBreak
            | Event::HardBreak
            | Event::End(TagEnd::Paragraph | TagEnd::Heading(_)) => {
                text.push(' ');
            }
            _ => {}
        }
    }
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn markdown(source: &str, private_media: bool) -> Markup {
    let mut input = parser(source);
    let mut events = Vec::new();
    let mut headings: Vec<Heading> = Vec::new();
    let mut in_heading = false;
    let mut math_budget = 32;
    while let Some(event) = input.next() {
        if in_heading
            && let Event::Text(text) | Event::Code(text) = &event
            && let Some(heading) = headings.last_mut()
        {
            heading.title.push_str(text);
        }
        let next = match event {
            Event::Html(raw) | Event::InlineHtml(raw) => Event::Text(raw),
            Event::Start(Tag::Heading { level, .. }) => {
                in_heading = true;
                let id = format!("section-{}", headings.len() + 1);
                headings.push(Heading {
                    id: id.clone(),
                    title: String::new(),
                    level: level as u8,
                });
                Event::Start(Tag::Heading {
                    level,
                    id: Some(id.into()),
                    classes: Vec::new(),
                    attrs: Vec::new(),
                })
            }
            Event::End(TagEnd::Heading(_)) => {
                in_heading = false;
                event
            }
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                id,
            }) => Event::Start(Tag::Link {
                link_type,
                dest_url: if destination(&dest_url, false) {
                    dest_url
                } else {
                    "#".into()
                },
                title,
                id,
            }),
            Event::Start(Tag::Image { dest_url, .. }) => {
                let alt = block_text(&mut input, TagEnd::Image);
                let secure = destination(&dest_url, true);
                if secure {
                    let src = if private_media && managed(&dest_url).is_some() {
                        format!("/api{dest_url}")
                    } else {
                        dest_url.into_string()
                    };
                    Event::Html(
                        format!(
                            "<img src=\"{}\" alt=\"{}\" loading=\"lazy\" decoding=\"async\">",
                            escape(&src),
                            escape(&alt)
                        )
                        .into(),
                    )
                } else {
                    Event::Text(alt.into())
                }
            }
            Event::Start(Tag::CodeBlock(kind)) => {
                let code = block_text(&mut input, TagEnd::CodeBlock);
                Event::Html(highlight(&code, &kind).into())
            }
            event @ (Event::InlineMath(_) | Event::DisplayMath(_)) => {
                let (expression, display) = match event {
                    Event::InlineMath(expression) => (expression, false),
                    Event::DisplayMath(expression) => (expression, true),
                    _ => unreachable!("math event"),
                };
                if math_budget == 0 {
                    Event::Code(expression)
                } else {
                    math_budget -= 1;
                    Event::Html(math(&expression, display).into())
                }
            }
            _ => event,
        };
        events.push(next);
    }
    let mut result = String::new();
    html::push_html(&mut result, events.into_iter());
    Markup {
        html: result,
        headings,
    }
}

fn block_text<'a>(parser: &mut impl Iterator<Item = Event<'a>>, end: TagEnd) -> String {
    let mut output = String::new();
    for item in parser {
        match item {
            Event::End(actual) if actual == end => break,
            Event::Text(text) | Event::Code(text) => output.push_str(&text),
            Event::SoftBreak | Event::HardBreak => output.push(' '),
            _ => {}
        }
    }
    output
}

fn destination(value: &str, image: bool) -> bool {
    if value.is_empty()
        || value.trim() != value
        || value.starts_with("//")
        || value.contains('\\')
        || value.chars().any(char::is_control)
    {
        return false;
    }
    if image && managed(value).is_some() {
        return true;
    }
    if let Ok(url) = Url::parse(value) {
        return match url.scheme() {
            "https" | "http" => {
                url.host().is_some() && url.username().is_empty() && url.password().is_none()
            }
            "mailto" => !image,
            _ => false,
        };
    }
    !image
        && !value
            .split(['/', '#', '?'])
            .next()
            .is_some_and(|first| first.contains(':'))
}

fn math(expression: &str, display: bool) -> String {
    let fallback = || format!("<code>{}</code>", escape(expression));
    if expression.len() > 512 {
        return fallback();
    }
    let settings = Settings {
        display_mode: display,
        output: OutputFormat::Mathml,
        max_expand: 64,
        max_size: 12.0,
        ..Settings::default()
    };
    render_to_string(&KatexContext::default(), expression, &settings)
        .map(|markup| {
            if display {
                format!("<div class=\"math-block\">{markup}</div>")
            } else {
                markup
            }
        })
        .unwrap_or_else(|_| fallback())
}

fn highlight(code: &str, kind: &CodeBlockKind<'_>) -> String {
    let language = match kind {
        CodeBlockKind::Fenced(info) => info.split_ascii_whitespace().next().unwrap_or_default(),
        CodeBlockKind::Indented => "",
    };
    let color = matches!(language, "rust" | "rs" | "json");
    let mut output = String::from("<pre tabindex=\"0\"><code>");
    if color {
        let mut offset = 0;
        for token in rustc_lexer::tokenize(code) {
            let value = &code[offset..offset + token.len];
            offset += token.len;
            let class = match token.kind {
                TokenKind::LineComment | TokenKind::BlockComment { .. } => Some("comment"),
                TokenKind::Literal {
                    kind: LiteralKind::Int { .. } | LiteralKind::Float { .. },
                    ..
                } => Some("number"),
                TokenKind::Literal { .. } => Some("string"),
                TokenKind::Ident if keyword(value, language == "json") => Some("keyword"),
                _ => None,
            };
            if let Some(class) = class {
                output.push_str(&format!(
                    "<span class=\"code-{class}\">{}</span>",
                    escape(value)
                ));
            } else {
                output.push_str(&escape(value));
            }
        }
    } else {
        output.push_str(&escape(code));
    }
    output.push_str("</code></pre>\n");
    output
}

fn keyword(value: &str, json: bool) -> bool {
    matches!(value, "true" | "false")
        || if json {
            value == "null"
        } else {
            matches!(
                value,
                "as" | "async"
                    | "await"
                    | "break"
                    | "const"
                    | "continue"
                    | "crate"
                    | "dyn"
                    | "else"
                    | "enum"
                    | "extern"
                    | "fn"
                    | "for"
                    | "if"
                    | "impl"
                    | "in"
                    | "let"
                    | "loop"
                    | "match"
                    | "mod"
                    | "move"
                    | "mut"
                    | "pub"
                    | "ref"
                    | "return"
                    | "self"
                    | "Self"
                    | "static"
                    | "struct"
                    | "super"
                    | "trait"
                    | "type"
                    | "unsafe"
                    | "use"
                    | "where"
                    | "while"
                    | "yield"
            )
        }
}

pub(crate) fn escape(text: &str) -> CowStr<'_> {
    if !text
        .bytes()
        .any(|byte| matches!(byte, b'&' | b'<' | b'>' | b'"' | b'\''))
    {
        return text.into();
    }
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(character),
        }
    }
    escaped.into()
}
