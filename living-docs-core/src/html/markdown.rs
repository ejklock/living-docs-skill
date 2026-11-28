//! Markdown body to HTML for the single-file render and the reading site. Raw
//! HTML in a body is shown as escaped text, never emitted as markup; images are
//! reduced to their alt text so the page loads nothing; a link keeps only a
//! web, mail, fragment or relative destination; a `mermaid` fence becomes a
//! diagram container holding its escaped source, or, for the site, the drawn
//! diagram; the site also drops HTML comments.

use pulldown_cmark::{
    html::push_html, CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd,
};
use pulldown_cmark_escape::escape_html;

/// Escapes `text` for HTML element content and quoted attribute values.
pub(super) fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    match escape_html(&mut out, text) {
        Ok(()) | Err(_) => out,
    }
}

/// Renders `body` for the single-file page: a `mermaid` fence becomes a
/// container holding its escaped source, and a leading heading equal to
/// `title` is dropped because the card already shows it. `resolve` maps a
/// link destination to the href of the bundle record it names, if any.
pub(super) fn to_html(body: &str, title: &str, resolve: &dyn Fn(&str) -> Option<String>) -> String {
    convert(body, title, resolve, None, same_title)
}

/// Renders `body` for the reading site: a `mermaid` fence becomes whatever
/// `draw` returns for its source, an HTML comment is dropped, and a leading
/// heading that ends with `title` is dropped because the page shows the
/// title. `resolve` maps a link destination to the href of the record it
/// names, if any.
pub(super) fn to_site_html(
    body: &str,
    title: &str,
    resolve: &dyn Fn(&str) -> Option<String>,
    draw: &mut dyn FnMut(&str) -> String,
) -> String {
    convert(body, title, resolve, Some(draw), ends_with_title)
}

type TitleMatch = fn(&str, &str) -> bool;

fn convert<'a>(
    body: &str,
    title: &str,
    resolve: &'a dyn Fn(&str) -> Option<String>,
    draw: Option<&'a mut dyn FnMut(&str) -> String>,
    repeats_title: TitleMatch,
) -> String {
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH;
    let parsed = Parser::new_ext(body, options).collect();
    let mut builder = Builder {
        resolve,
        draw,
        events: Vec::new(),
        fence: None,
        html_block: None,
    };
    for event in without_repeated_title(parsed, title, repeats_title) {
        builder.push(event);
    }
    let mut out = String::new();
    push_html(&mut out, builder.events.into_iter());
    out
}

/// The events kept so far, with the state of the fence or raw-HTML block
/// being read.
struct Builder<'a, 'e> {
    resolve: &'a dyn Fn(&str) -> Option<String>,
    draw: Option<&'a mut dyn FnMut(&str) -> String>,
    events: Vec<Event<'e>>,
    fence: Option<String>,
    html_block: Option<String>,
}

impl<'e> Builder<'_, 'e> {
    fn push(&mut self, event: Event<'e>) {
        match event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) if is_mermaid(&info) => {
                self.fence = Some(String::new());
                if self.draw.is_none() {
                    self.events
                        .push(Event::Html("<pre class=\"mermaid\">".into()));
                }
            }
            Event::End(TagEnd::CodeBlock) if self.fence.is_some() => self.close_fence(),
            other if self.draw.is_some() => self.push_site(other),
            other => self.events.extend(neutralise(other, self.resolve)),
        }
    }

    /// The site's extra handling: a fence's code is collected for drawing and
    /// raw HTML is shown as text without its comments.
    fn push_site(&mut self, event: Event<'e>) {
        match event {
            Event::Text(text) if self.fence.is_some() => {
                self.fence.iter_mut().for_each(|code| code.push_str(&text));
            }
            Event::Start(Tag::HtmlBlock) => self.html_block = Some(String::new()),
            Event::Html(text) if self.html_block.is_some() => {
                self.html_block
                    .iter_mut()
                    .for_each(|raw| raw.push_str(&text));
            }
            Event::End(TagEnd::HtmlBlock) => {
                let raw = self.html_block.take().unwrap_or_default();
                self.push_text(&raw);
            }
            Event::Html(text) | Event::InlineHtml(text) => self.push_text(&text),
            other => self.events.extend(neutralise(other, self.resolve)),
        }
    }

    fn close_fence(&mut self) {
        let code = self.fence.take().unwrap_or_default();
        let closing = match self.draw.as_mut() {
            Some(draw) => draw(&code),
            None => "</pre>\n".to_string(),
        };
        self.events.push(Event::Html(closing.into()));
    }

    /// Raw HTML shown as text with its comments removed; nothing when only
    /// comments were there.
    fn push_text(&mut self, raw: &str) {
        let kept = without_comments(raw);
        if !kept.trim().is_empty() {
            self.events.push(Event::Text(kept.into()));
        }
    }
}

/// `text` without any `<!-- … -->` comment; an unterminated one runs to the
/// end.
fn without_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("<!--") {
        out.push_str(&rest[..start]);
        rest = match rest[start..].find("-->") {
            Some(end) => &rest[start + end + 3..],
            None => "",
        };
    }
    out.push_str(rest);
    out
}

fn same_title(heading: &str, title: &str) -> bool {
    heading.trim() == title.trim()
}

/// Whether `heading` is the title or the title after a number or label, such
/// as `0115. <title>`.
fn ends_with_title(heading: &str, title: &str) -> bool {
    let (heading, title) = (heading.trim(), title.trim());
    heading.strip_suffix(title).is_some_and(|label| {
        label
            .chars()
            .next_back()
            .is_none_or(|last| !last.is_alphanumeric())
    })
}

/// `events` minus a first heading whose text `repeats_title`.
fn without_repeated_title<'a>(
    mut events: Vec<Event<'a>>,
    title: &str,
    repeats_title: TitleMatch,
) -> Vec<Event<'a>> {
    if !matches!(events.first(), Some(Event::Start(Tag::Heading { .. }))) {
        return events;
    }
    let Some(end) = events
        .iter()
        .position(|event| matches!(event, Event::End(TagEnd::Heading(_))))
    else {
        return events;
    };
    let text: String = events[1..end]
        .iter()
        .filter_map(|event| match event {
            Event::Text(part) | Event::Code(part) => Some(part.as_ref()),
            _ => None,
        })
        .collect();
    if repeats_title(&text, title) {
        events.drain(..=end);
    }
    events
}

fn neutralise<'a>(event: Event<'a>, resolve: &dyn Fn(&str) -> Option<String>) -> Option<Event<'a>> {
    match event {
        Event::Html(text) | Event::InlineHtml(text) => Some(Event::Text(text)),
        Event::Start(Tag::Image { .. }) | Event::End(TagEnd::Image) => None,
        Event::Start(Tag::Heading {
            level,
            id,
            classes,
            attrs,
        }) => Some(Event::Start(Tag::Heading {
            level: below_title(level),
            id,
            classes,
            attrs,
        })),
        Event::End(TagEnd::Heading(level)) => Some(Event::End(TagEnd::Heading(below_title(level)))),
        Event::Start(Tag::Link {
            link_type,
            dest_url,
            title,
            id,
        }) => Some(Event::Start(Tag::Link {
            link_type,
            dest_url: link_target(&dest_url, resolve).into(),
            title,
            id,
        })),
        other => Some(other),
    }
}

/// A body heading level shifted down by four so the body outline keeps its
/// relative levels below the card title, capped at H6.
fn below_title(level: HeadingLevel) -> HeadingLevel {
    match level {
        HeadingLevel::H1 => HeadingLevel::H5,
        HeadingLevel::H2
        | HeadingLevel::H3
        | HeadingLevel::H4
        | HeadingLevel::H5
        | HeadingLevel::H6 => HeadingLevel::H6,
    }
}

fn is_mermaid(info: &str) -> bool {
    info.split_whitespace().next() == Some("mermaid")
}

fn link_target(dest: &str, resolve: &dyn Fn(&str) -> Option<String>) -> String {
    if let Some(href) = resolve(dest) {
        return href;
    }
    let head = dest.split(['/', '?', '#']).next().unwrap_or("");
    let lower = dest.to_ascii_lowercase();
    let web = ["http://", "https://", "mailto:"]
        .iter()
        .any(|scheme| lower.starts_with(scheme));
    if web || !head.contains(':') {
        dest.to_string()
    } else {
        "#".to_string()
    }
}
