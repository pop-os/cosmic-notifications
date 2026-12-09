use cosmic::{
    iced::core::text::Span,
    iced::{
        Color, Font,
        font::{Style, Weight},
    },
    theme,
};

// Handle break lines, etc. in the future
// Used only in `parse_html` function
fn _prepare_html(text: &str) -> String {
    let text = text
        // handle break lines
        .replace("<br>", "\n")
        .replace("<br/>", "\n")
        .replace("<br />", "\n");

    text.to_owned()
}

#[derive(Clone, Copy, Default)]
struct Format {
    bold: bool,
    italic: bool,
    underline: bool,
    link: bool,
}

impl Format {
    // Sanitize only tags allowed by Freedesktop Notification Specifications
    // https://specifications.freedesktop.org/notification/1.2/markup.html
    // TODO: impl <img> tag handling
    fn with_tag(mut self, tag: &str) -> Self {
        match tag {
            "b" => self.bold = true,
            "i" => self.italic = true,
            "u" => self.underline = true,
            "a" => self.link = true,
            _ => {}
        }
        self
    }

    fn span(self, content: &str, link_color: Color) -> Span<'static> {
        let mut font = Font::default();
        let mut span = Span::new(content.to_owned());

        if self.bold {
            font.weight = Weight::Bold;
        }
        if self.italic {
            font.style = Style::Italic;
        }
        if self.underline {
            span = span.underline(true);
        }
        if self.link {
            span = span.underline(true).color(link_color);
        }

        span.font(font)
    }
}

pub fn html_to_spans(text: &str) -> Vec<Span<'static>> {
    let mut buffer = Vec::new();
    let html = _prepare_html(text);
    let dom = tl::parse(&html, tl::ParserOptions::default());

    if let Ok(vdom) = dom {
        let parser = vdom.parser();
        let link_color = theme::active().cosmic().accent_text_color().into();
        let mut nodes: Vec<_> = vdom
            .children()
            .iter()
            .rev()
            .map(|handle| (*handle, Format::default()))
            .collect();

        while let Some((handle, format)) = nodes.pop() {
            match handle.get(parser) {
                Some(tl::Node::Tag(tag)) => {
                    let format = format.with_tag(&tag.name().as_utf8_str());
                    nodes.extend(
                        tag.children()
                            .top()
                            .as_slice()
                            .iter()
                            .rev()
                            .map(|child| (*child, format)),
                    );
                }
                Some(tl::Node::Raw(bytes)) => {
                    buffer.push(format.span(&bytes.as_utf8_str(), link_color));
                }
                _ => {}
            }
        }
    }

    buffer
}
