//! Markdown body to HTML for the reading site. Raw HTML in a body is shown as
//! escaped text, never emitted as markup; images are reduced to their alt text
//! so the page loads nothing; a link keeps only a web, mail, fragment or
//! relative destination; a `mermaid` fence becomes the drawn diagram; HTML
//! comments are dropped.

use crate::check::links::event_slugs;
use pulldown_cmark::{
    html::push_html, CodeBlockKind, CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd,
};
use pulldown_cmark_escape::escape_html;

/// Escapes `text` for HTML element content and quoted attribute values.
pub(super) fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    match escape_html(&mut out, text) {
        Ok(()) | Err(_) => out,
    }
}

/// Renders `body` for the reading site: a `mermaid` fence becomes whatever
/// `draw` returns for its source, an HTML comment is dropped, and a leading
/// heading that ends with `title` is dropped because the page shows the
/// title. `ids` holds the id of each heading that is left, in document order
/// (see [`shown_anchors`]). `resolve` maps a link destination to the href of the record it
/// names, if any.
pub(super) fn to_site_html(
    body: &str,
    title: &str,
    ids: Vec<String>,
    resolve: &dyn Fn(&str) -> Option<String>,
    draw: &mut dyn FnMut(&str) -> String,
) -> String {
    let parsed = without_repeated_title(parse(body), title);
    let mut builder = Builder {
        resolve,
        draw,
        top: outline_top(&parsed),
        ids: ids.into_iter(),
        events: Vec::new(),
        fence: None,
        html_block: None,
    };
    for event in parsed {
        builder.push(event);
    }
    let mut out = String::new();
    push_html(&mut out, builder.events.into_iter());
    out
}

fn parse(body: &str) -> Vec<Event<'_>> {
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH;
    Parser::new_ext(body, options).collect()
}

/// The anchor of each heading [`to_site_html`] shows for `body`, as `check`
/// numbers them: the dropped title still counts when a heading repeats it.
pub(super) fn shown_anchors(body: &str, title: &str) -> Vec<String> {
    let events = parse(body);
    let mut anchors = event_slugs(&events);
    let shown = event_slugs(&without_repeated_title(events, title)).len();
    anchors.split_off(anchors.len() - shown)
}

/// The events kept so far, with the level the body's outline starts at and
/// the state of the fence or raw-HTML block being read.
struct Builder<'a, 'e> {
    resolve: &'a dyn Fn(&str) -> Option<String>,
    draw: &'a mut dyn FnMut(&str) -> String,
    top: usize,
    ids: std::vec::IntoIter<String>,
    events: Vec<Event<'e>>,
    fence: Option<String>,
    html_block: Option<String>,
}

impl<'e> Builder<'_, 'e> {
    /// A fence's code is collected for drawing and raw HTML is shown as text
    /// without its comments.
    fn push(&mut self, event: Event<'e>) {
        match event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) if is_mermaid(&info) => {
                self.fence = Some(String::new());
            }
            Event::End(TagEnd::CodeBlock) if self.fence.is_some() => self.close_fence(),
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
            Event::Start(Tag::Heading { level, .. }) => {
                let id = self.ids.next().map(Into::into);
                self.events.push(heading(below_title(level, self.top), id));
            }
            other => self
                .events
                .extend(neutralise(other, self.top, self.resolve)),
        }
    }

    fn close_fence(&mut self) {
        let code = self.fence.take().unwrap_or_default();
        let drawn = (self.draw)(&code);
        self.events.push(Event::Html(drawn.into()));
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

/// `events` minus a first heading whose text ends with `title`.
fn without_repeated_title<'a>(mut events: Vec<Event<'a>>, title: &str) -> Vec<Event<'a>> {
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
    if ends_with_title(&text, title) {
        events.drain(..=end);
    }
    events
}

/// The start of a heading at `level` carrying `id`.
fn heading<'a>(level: HeadingLevel, id: Option<CowStr<'a>>) -> Event<'a> {
    Event::Start(Tag::Heading {
        level,
        id,
        classes: Vec::new(),
        attrs: Vec::new(),
    })
}

/// `event` with the end of its heading placed below the record's title, its link
/// resolved, raw HTML turned into text and an image dropped.
fn neutralise<'a>(
    event: Event<'a>,
    top: usize,
    resolve: &dyn Fn(&str) -> Option<String>,
) -> Option<Event<'a>> {
    match event {
        Event::Html(text) | Event::InlineHtml(text) => Some(Event::Text(text)),
        Event::Start(Tag::Image { .. }) | Event::End(TagEnd::Image) => None,
        Event::End(TagEnd::Heading(level)) => {
            Some(Event::End(TagEnd::Heading(below_title(level, top))))
        }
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

/// The level the body's outline starts at: its shallowest heading, leaving
/// out a first-level heading with no deeper one under it, such as a closing
/// references section, which stands beside the sections and not above them.
fn outline_top(events: &[Event]) -> usize {
    let levels: Vec<usize> = events
        .iter()
        .filter_map(|event| match event {
            Event::Start(Tag::Heading { level, .. }) => Some(*level as usize),
            _ => None,
        })
        .collect();
    let leads = |at: usize| levels.get(at + 1).is_some_and(|next| *next > 1);
    (0..levels.len())
        .filter(|&at| levels[at] > 1 || leads(at))
        .map(|at| levels[at])
        .min()
        .unwrap_or(1)
}

/// `level` placed below the record's title: the outline starts at H3 whatever
/// level `top` the body starts at, each deeper level is one step down, and
/// anything past H6 stays at H6.
fn below_title(level: HeadingLevel, top: usize) -> HeadingLevel {
    match (level as usize).saturating_sub(top) {
        0 => HeadingLevel::H3,
        1 => HeadingLevel::H4,
        2 => HeadingLevel::H5,
        _ => HeadingLevel::H6,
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
