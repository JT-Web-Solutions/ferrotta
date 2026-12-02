//! Makes uploaded SVG pictures safe to serve: an SVG is a document that can run scripts.

use quick_xml::events::{BytesStart, Event};
use quick_xml::reader::Reader;
use quick_xml::{Writer, XmlVersion};

/// The elements a cleaned picture may keep. Everything else is dropped along with what's inside it.
const ELEMENTS: [&str; 39] = [
    "svg",
    "g",
    "defs",
    "symbol",
    "use",
    "title",
    "desc",
    "metadata",
    "path",
    "rect",
    "circle",
    "ellipse",
    "line",
    "polyline",
    "polygon",
    "text",
    "tspan",
    "textPath",
    "image",
    "linearGradient",
    "radialGradient",
    "stop",
    "pattern",
    "clipPath",
    "mask",
    "marker",
    "filter",
    "feBlend",
    "feColorMatrix",
    "feComposite",
    "feFlood",
    "feGaussianBlur",
    "feMerge",
    "feMergeNode",
    "feOffset",
    "feTurbulence",
    "feMorphology",
    "feDropShadow",
    "switch",
];

/// Cleans an SVG picture: scripts, event handlers, embedded pages, and links that lead out of the
/// file are removed. Answers nothing when the bytes are no SVG at all.
pub fn clean(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut reader = Reader::from_reader(bytes);
    let mut writer = Writer::new(Vec::new());
    // How many dropped elements the reader is inside of.
    let mut dropped = 0usize;
    let mut is_svg = false;

    loop {
        match reader.read_event().ok()? {
            Event::Eof => break,
            Event::Start(element) => {
                if dropped > 0 || !is_allowed(&element) {
                    dropped += 1;
                } else {
                    is_svg |= local_name(&element) == "svg";
                    writer.write_event(Event::Start(cleaned(&element)?)).ok()?;
                }
            }
            Event::Empty(element) => {
                if dropped == 0 && is_allowed(&element) {
                    is_svg |= local_name(&element) == "svg";
                    writer.write_event(Event::Empty(cleaned(&element)?)).ok()?;
                }
            }
            Event::End(element) => {
                if dropped > 0 {
                    dropped -= 1;
                } else {
                    writer.write_event(Event::End(element)).ok()?;
                }
            }
            Event::Text(text) if dropped == 0 => writer.write_event(Event::Text(text)).ok()?,
            Event::GeneralRef(reference) if dropped == 0 => writer.write_event(Event::GeneralRef(reference)).ok()?,
            // Declarations, doctypes, processing instructions, comments, and CDATA carry nothing a picture needs.
            _ => {}
        }
    }

    is_svg.then(|| writer.into_inner())
}

fn local_name(element: &BytesStart<'_>) -> String {
    element.local_name().as_ref().to_owned()
}

fn is_allowed(element: &BytesStart<'_>) -> bool {
    // A prefixed element belongs to another vocabulary, such as an editor's own data.
    element.name().prefix().is_none() && ELEMENTS.contains(&local_name(element).as_str())
}

/// The element with only the attributes that can't run or load anything.
fn cleaned<'a>(element: &BytesStart<'a>) -> Option<BytesStart<'a>> {
    let mut clean = BytesStart::new(element.name().as_ref().to_owned());

    for attribute in element.attributes() {
        let attribute = attribute.ok()?;
        let name = attribute.key.as_ref().to_lowercase();
        // Checked as a browser reads it, so `&#106;avascript:` hides nothing.
        let value = attribute.normalized_value(XmlVersion::Implicit1_0).ok()?.to_lowercase();
        let value: String = value
            .chars()
            .filter(|c| !c.is_whitespace() && !c.is_control())
            .collect();

        let is_handler = name.starts_with("on");
        let is_link = name == "href" || name.ends_with(":href") || name == "src";
        // A link may point inside the file, or hold a picture of its own.
        let stays_inside = value.starts_with('#') || value.starts_with("data:image/") && !value.contains("svg");
        let runs_code = value.contains("javascript:") || value.contains("expression(") || value.contains("url(http");

        if is_handler || (is_link && !stays_inside) || runs_code {
            continue;
        }

        clean.push_attribute(attribute);
    }

    Some(clean)
}

#[cfg(test)]
mod tests {
    use super::clean;

    fn cleaned(svg: &str) -> String {
        String::from_utf8(clean(svg.as_bytes()).unwrap()).unwrap()
    }

    #[test]
    fn a_plain_picture_stays_as_it_is() {
        let svg =
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><path d="M0 0h10" fill="#f00"/></svg>"##;

        assert_eq!(cleaned(svg), svg);
    }

    #[test]
    fn scripts_handlers_and_outside_links_are_removed() {
        let svg = r##"<?xml version="1.0"?><svg xmlns="http://www.w3.org/2000/svg" onload="alert(1)">
            <script>alert(1)</script>
            <foreignObject><body onload="alert(1)"/></foreignObject>
            <a href="javascript:alert(1)"><circle r="1"/></a>
            <use href="#shape"/><use href="https://example.com/evil.svg#x"/>
            <rect width="1" height="1" style="background:url(http://example.com/track)"/>
        </svg>"##;
        let clean = cleaned(svg);

        for gone in [
            "script",
            "alert",
            "foreignObject",
            "javascript",
            "example.com",
            "onload",
            "<a ",
        ] {
            assert!(!clean.contains(gone), "`{gone}` survived in {clean}");
        }

        assert!(clean.contains(r##"<use href="#shape"/>"##));
        assert!(clean.contains("<rect"));
    }

    #[test]
    fn other_files_are_no_pictures() {
        assert!(clean(b"<html><body>Hello</body></html>").is_none());
        assert!(clean(b"just text").is_none());
        assert!(clean(b"<svg><g>").is_some_and(|svg| !svg.is_empty()));
    }
}
