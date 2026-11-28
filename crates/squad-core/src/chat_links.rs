#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatLinkKind {
    WebUrl,
    SquadInvite,
    FriendAddLink,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedChatLink {
    pub raw: String,
    pub kind: ChatLinkKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatTextSegment<'a> {
    Plain(&'a str),
    Link {
        display: &'a str,
        target: ParsedChatLink,
    },
}

const SCHEMES: [&str; 3] = ["https://", "http://", "squad://"];

pub fn parse_chat_segments(text: &str) -> Vec<ChatTextSegment<'_>> {
    if text.is_empty() {
        return Vec::new();
    }

    let mut segments = Vec::new();
    let mut plain_start = 0;
    let mut scan_pos = 0;

    while let Some((rel_start, scheme_len)) = find_next_scheme(&text[scan_pos..]) {
        let start = scan_pos + rel_start;
        let raw_end = find_link_boundary(text, start);
        let candidate = trim_trailing_punctuation(&text[start..raw_end]);

        if candidate.len() > scheme_len {
            if let Some(kind) = classify_chat_link(candidate) {
                if start > plain_start {
                    segments.push(ChatTextSegment::Plain(&text[plain_start..start]));
                }

                segments.push(ChatTextSegment::Link {
                    display: candidate,
                    target: ParsedChatLink {
                        raw: candidate.to_string(),
                        kind,
                    },
                });

                let link_end = start + candidate.len();
                plain_start = link_end;
                scan_pos = link_end;
                continue;
            }
        }

        // Bare scheme prefix or rejected link: keep as plain text and advance past prefix.
        scan_pos = start + scheme_len;
    }

    if plain_start < text.len() {
        segments.push(ChatTextSegment::Plain(&text[plain_start..]));
    }

    segments
}

pub fn extract_first_link(text: &str) -> Option<ParsedChatLink> {
    parse_chat_segments(text)
        .into_iter()
        .find_map(|segment| match segment {
            ChatTextSegment::Link { target, .. } => Some(target),
            ChatTextSegment::Plain(_) => None,
        })
}

pub fn classify_chat_link(url: &str) -> Option<ChatLinkKind> {
    if url.is_empty() || url.chars().any(char::is_whitespace) {
        return None;
    }

    if let Some(rest) =
        strip_prefix_ascii_ci(url, "https://").or_else(|| strip_prefix_ascii_ci(url, "http://"))
    {
        if rest.is_empty() {
            return None;
        }
        if let Some(fragment) = strip_prefix_ascii_ci(rest, "squadair.app/add-friend#") {
            if !fragment.is_empty() {
                return Some(ChatLinkKind::FriendAddLink);
            }
        }
        return Some(ChatLinkKind::WebUrl);
    }

    if let Some(rest) = strip_prefix_ascii_ci(url, "squad://") {
        if rest.is_empty() {
            return None;
        }
        if let Some(payload) = strip_prefix_ascii_ci(rest, "add-friend/")
            .or_else(|| strip_prefix_ascii_ci(rest, "friend/"))
        {
            if !payload.is_empty() {
                return Some(ChatLinkKind::FriendAddLink);
            }
        }
        return Some(ChatLinkKind::SquadInvite);
    }

    None
}

fn find_next_scheme(haystack: &str) -> Option<(usize, usize)> {
    let bytes = haystack.as_bytes();
    for i in 0..bytes.len() {
        if !haystack.is_char_boundary(i) {
            continue;
        }
        for scheme in SCHEMES {
            if bytes.len() - i >= scheme.len()
                && bytes[i..i + scheme.len()].eq_ignore_ascii_case(scheme.as_bytes())
            {
                return Some((i, scheme.len()));
            }
        }
    }
    None
}

fn find_link_boundary(text: &str, start: usize) -> usize {
    for (offset, ch) in text[start..].char_indices() {
        if ch.is_whitespace() || matches!(ch, '<' | '>' | '"' | '\'' | '`') {
            return start + offset;
        }
    }
    text.len()
}

fn trim_trailing_punctuation(mut s: &str) -> &str {
    while let Some(last) = s.chars().next_back() {
        let should_strip = match last {
            ',' | '.' | '!' | '?' | ';' | ':' => true,
            ')' => has_unmatched_closing(s, '(', ')'),
            ']' => has_unmatched_closing(s, '[', ']'),
            '}' => has_unmatched_closing(s, '{', '}'),
            _ => false,
        };

        if should_strip {
            s = &s[..s.len() - last.len_utf8()];
        } else {
            break;
        }
    }
    s
}

fn has_unmatched_closing(s: &str, open: char, close: char) -> bool {
    let mut open_count = 0usize;
    let mut close_count = 0usize;
    for ch in s.chars() {
        if ch == open {
            open_count += 1;
        } else if ch == close {
            close_count += 1;
        }
    }
    close_count > open_count
}

fn strip_prefix_ascii_ci<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    if s.len() >= prefix.len()
        && s.as_bytes()[..prefix.len()].eq_ignore_ascii_case(prefix.as_bytes())
    {
        Some(&s[prefix.len()..])
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link_seg<'a>(url: &'a str, kind: ChatLinkKind) -> ChatTextSegment<'a> {
        ChatTextSegment::Link {
            display: url,
            target: ParsedChatLink {
                raw: url.to_string(),
                kind,
            },
        }
    }

    #[test]
    fn empty_and_plain_text() {
        assert!(parse_chat_segments("").is_empty());
        assert_eq!(
            parse_chat_segments("Привет, как дела? Без ссылок!"),
            vec![ChatTextSegment::Plain("Привет, как дела? Без ссылок!")]
        );
        assert_eq!(extract_first_link("Просто текст"), None);
    }

    #[test]
    fn multiple_links_with_cyrillic_emoji_and_newlines() {
        let text = "Смотри 🔥 https://example.com/one,\nа ещё http://test.org/two!\nИнвайт: squad://room/alpha 🚀";
        let segments = parse_chat_segments(text);
        assert_eq!(
            segments,
            vec![
                ChatTextSegment::Plain("Смотри 🔥 "),
                link_seg("https://example.com/one", ChatLinkKind::WebUrl),
                ChatTextSegment::Plain(",\nа ещё "),
                link_seg("http://test.org/two", ChatLinkKind::WebUrl),
                ChatTextSegment::Plain("!\nИнвайт: "),
                link_seg("squad://room/alpha", ChatLinkKind::SquadInvite),
                ChatTextSegment::Plain(" 🚀"),
            ]
        );
        assert_eq!(
            extract_first_link(text),
            Some(ParsedChatLink {
                raw: "https://example.com/one".to_string(),
                kind: ChatLinkKind::WebUrl,
            })
        );
    }

    #[test]
    fn wikipedia_balanced_parentheses_preserved() {
        let url = "https://en.wikipedia.org/wiki/Rust_(programming_language)";
        let text = format!("Read this ({url}).");
        let segments = parse_chat_segments(&text);
        assert_eq!(
            segments,
            vec![
                ChatTextSegment::Plain("Read this ("),
                link_seg(url, ChatLinkKind::WebUrl),
                ChatTextSegment::Plain(")."),
            ]
        );
    }

    #[test]
    fn unmatched_brackets_and_trailing_punctuation_trimmed() {
        let text = "Check [https://example.com/path?a=1;], {https://example.com/b}: ok?!";
        let segments = parse_chat_segments(text);
        assert_eq!(
            segments,
            vec![
                ChatTextSegment::Plain("Check ["),
                link_seg("https://example.com/path?a=1", ChatLinkKind::WebUrl),
                ChatTextSegment::Plain(";], {"),
                link_seg("https://example.com/b", ChatLinkKind::WebUrl),
                ChatTextSegment::Plain("}: ok?!"),
            ]
        );
    }

    #[test]
    fn angle_quotes_and_backtick_boundaries() {
        let text = "<https://a.test> \"https://b.test\" 'https://c.test' `https://d.test`";
        let segments = parse_chat_segments(text);
        assert_eq!(
            segments,
            vec![
                ChatTextSegment::Plain("<"),
                link_seg("https://a.test", ChatLinkKind::WebUrl),
                ChatTextSegment::Plain("> \""),
                link_seg("https://b.test", ChatLinkKind::WebUrl),
                ChatTextSegment::Plain("\" '"),
                link_seg("https://c.test", ChatLinkKind::WebUrl),
                ChatTextSegment::Plain("' `"),
                link_seg("https://d.test", ChatLinkKind::WebUrl),
                ChatTextSegment::Plain("`"),
            ]
        );
    }

    #[test]
    fn bare_scheme_prefix_treated_as_plain() {
        let text =
            "Prefixes https:// http:// squad:// and https://... are plain, then https://ok.dev";
        let segments = parse_chat_segments(text);
        assert_eq!(
            segments,
            vec![
                ChatTextSegment::Plain(
                    "Prefixes https:// http:// squad:// and https://... are plain, then "
                ),
                link_seg("https://ok.dev", ChatLinkKind::WebUrl),
            ]
        );
    }

    #[test]
    fn squad_invite_and_friend_add_links() {
        assert_eq!(
            classify_chat_link("squad://join/team-42"),
            Some(ChatLinkKind::SquadInvite)
        );
        assert_eq!(
            classify_chat_link("https://squadair.app/add-friend#sqf_9f8e7d6c"),
            Some(ChatLinkKind::FriendAddLink)
        );
        assert_eq!(
            classify_chat_link("http://squadair.app/add-friend#sqf_1234"),
            Some(ChatLinkKind::FriendAddLink)
        );
        assert_eq!(
            classify_chat_link("squad://add-friend/sqf_abc123"),
            Some(ChatLinkKind::FriendAddLink)
        );
        assert_eq!(
            classify_chat_link("squad://friend/user_99"),
            Some(ChatLinkKind::FriendAddLink)
        );

        let msg = "Добавляйся: https://squadair.app/add-friend#sqf_abc123!";
        assert_eq!(
            parse_chat_segments(msg),
            vec![
                ChatTextSegment::Plain("Добавляйся: "),
                link_seg(
                    "https://squadair.app/add-friend#sqf_abc123",
                    ChatLinkKind::FriendAddLink,
                ),
                ChatTextSegment::Plain("!"),
            ]
        );
    }

    #[test]
    fn unsafe_and_invalid_schemes_rejected() {
        assert_eq!(classify_chat_link("javascript:alert(1)"), None);
        assert_eq!(classify_chat_link("file:///etc/passwd"), None);
        assert_eq!(
            classify_chat_link("data:text/html,<script>1</script>"),
            None
        );
        assert_eq!(classify_chat_link("ftp://files.example.com"), None);
        assert_eq!(classify_chat_link("https://"), None);
        assert_eq!(classify_chat_link("http://"), None);
        assert_eq!(classify_chat_link("squad://"), None);
        assert_eq!(classify_chat_link("https://example.com/a b"), None);

        let msg = "No links: javascript:alert(1) file:///tmp/x data:text/plain,hi";
        assert_eq!(parse_chat_segments(msg), vec![ChatTextSegment::Plain(msg)]);
    }
}
