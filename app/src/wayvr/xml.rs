use super::{button, Design};
use std::ops::Range;

const CLOCK: &str = "id=\"clock_root\"";
const ELEMENTS: &str = "<elements";

#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    Replace(usize),
    Beside(usize),
    Above,
    LeftOfClock,
    UnderClock,
}

impl Target {
    pub fn kind(&self) -> i32 {
        match self {
            Target::Replace(_) => 1,
            Target::Beside(_) => 2,
            Target::Above => 3,
            Target::LeftOfClock => 4,
            Target::UnderClock => 5,
        }
    }

    pub fn index(&self) -> usize {
        match self {
            Target::Replace(i) | Target::Beside(i) => *i,
            _ => 0,
        }
    }

    pub fn from_parts(kind: i32, index: usize) -> Option<Target> {
        match kind {
            1 => Some(Target::Replace(index)),
            2 => Some(Target::Beside(index)),
            3 => Some(Target::Above),
            4 => Some(Target::LeftOfClock),
            5 => Some(Target::UnderClock),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Edit {
    pub before: String,
    pub after: String,
    pub at: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Button {
    pub range: Range<usize>,
    pub name: String,
    pub action: String,
    pub icon: String,
    pub row: usize,
    pub in_clock: bool,
}

impl Button {
    pub fn important(&self) -> bool {
        ["::DashToggle", "::EditToggle", "::OverlayToggle kbd"].contains(&self.action.as_str())
    }
}

pub fn version_of(xml: &str) -> u32 {
    let Some(at) = xml.find("<layout") else { return 1 };
    let tag = xml[at..].split('>').next().unwrap_or_default();
    tag.split("version=\"").nth(1).and_then(|v| v.split('"').next()).and_then(|v| v.parse().ok()).unwrap_or(1)
}

pub fn design_of(xml: &str) -> Design {
    let has = |needle: &str| find_once(xml, needle).is_some();
    if !has(CLOCK) || !has("id=\"btn_dashboard\"") || !has("id=\"btn_keyboard\"") {
        Design::Unknown
    } else if has("<template name=\"PanelButton\"") && has("<template name=\"BottomButton\"") {
        Design::Cubee
    } else if has("::PlayspaceRecenter") && has("::PlayspaceFixFloor") {
        Design::Standard
    } else {
        Design::Unknown
    }
}

fn comments(xml: &str) -> Vec<Range<usize>> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(start) = xml[from..].find("<!--").map(|p| p + from) {
        let end = xml[start..].find("-->").map_or(xml.len(), |p| start + p + 3);
        found.push(start..end);
        from = end;
    }
    found
}

pub fn find_once(xml: &str, needle: &str) -> Option<usize> {
    let skip = comments(xml);
    let mut hits = xml.match_indices(needle).map(|(i, _)| i).filter(|i| !skip.iter().any(|c| c.contains(i)));
    let hit = hits.next()?;
    hits.next().is_none().then_some(hit)
}

fn element(xml: &str, inside: usize) -> Option<Range<usize>> {
    let start = xml[..inside].rfind('<')?;
    let name: String = xml[start + 1..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
    if name.is_empty() {
        return None;
    }
    let skip = comments(xml);
    let (open, close) = (format!("<{name}"), format!("</{name}>"));
    let (mut at, mut depth) = (start, 0);
    loop {
        if let Some(comment) = skip.iter().find(|c| c.start == at) {
            at = comment.end;
        } else if xml[at..].starts_with(&close) {
            depth -= 1;
            at += close.len();
        } else if xml[at..].starts_with(&open) && !xml[at + open.len()..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_') {
            let end = at + xml[at..].find('>')? + 1;
            depth += if xml[..end].ends_with("/>") { 0 } else { 1 };
            at = end;
        } else {
            at += 1;
            at += xml.get(at..)?.find('<')?;
            continue;
        }
        if depth == 0 {
            return Some(start..at);
        }
        at += xml[at..].find('<')?;
    }
}

fn indent_of(xml: &str, at: usize) -> String {
    let line = &xml[xml[..at].rfind('\n').map_or(0, |p| p + 1)..at];
    line.chars().take_while(|c| c.is_whitespace()).collect()
}

fn indented(text: &str, indent: &str) -> String {
    text.replace('\n', &format!("\n{indent}"))
}

fn attribute(tag: &str, name: &str) -> Option<String> {
    let from = tag.match_indices(name).map(|(i, _)| i).find(|i| {
        tag[..*i].ends_with(|c: char| c.is_whitespace()) && tag[i + name.len()..].trim_start().starts_with('=')
    })?;
    let value = tag[from + name.len()..].trim_start().strip_prefix('=')?.trim_start();
    let quote = value.chars().next().filter(|c| *c == '"' || *c == '\'')?;
    let text = value[1..].split(quote).next()?;
    Some(["&lt;<", "&gt;>", "&quot;\"", "&apos;'", "&amp;&"].iter().fold(text.to_string(), |t, pair| {
        let (code, plain) = pair.split_at(pair.len() - 1);
        t.replace(code, plain)
    }))
}

fn first_icon(block: &str) -> String {
    let path = ["src", "src_builtin", "src_ext", "localglyph", "internalglyph", "sprite_src", "sprite_src_builtin", "sprite_src_ext"]
        .iter()
        .find_map(|key| block.split('<').find_map(|tag| attribute(tag, key)))
        .unwrap_or_default();
    path.rsplit('/').next().unwrap_or_default().trim_end_matches(".svg").to_string()
}

fn clock_box(xml: &str) -> Option<Range<usize>> {
    let clock = find_once(xml, CLOCK)?;
    let skip = comments(xml);
    let open = xml[..clock].rmatch_indices("<rectangle").map(|(i, _)| i).find(|i| !skip.iter().any(|c| c.contains(i)))?;
    element(xml, open + 1).filter(|r| r.contains(&clock))
}

fn parent(xml: &str, at: usize, skip: &[Range<usize>]) -> usize {
    let mut open = Vec::new();
    let mut from = 0;
    while let Some(tag) = xml[from..at].find('<').map(|p| p + from) {
        if let Some(comment) = skip.iter().find(|c| c.start == tag) {
            from = comment.end;
            continue;
        }
        let end = xml[tag..].find('>').map_or(xml.len(), |p| tag + p);
        if xml[tag..].starts_with("</") {
            open.pop();
        } else if !xml[..end].ends_with('/') && !xml[tag..].starts_with("<?") {
            open.push(tag);
        }
        from = (end + 1).min(at);
    }
    open.last().copied().unwrap_or(0)
}

pub fn buttons(xml: &str) -> Vec<Button> {
    let Some(body) = find_once(xml, ELEMENTS).and_then(|at| element(xml, at + 1)) else { return Vec::new() };
    let skip = comments(xml);
    let clock = clock_box(xml);
    let mut found: Vec<Button> = Vec::new();
    let (mut from, mut last_parent, mut row) = (body.start + 1, None, 0);
    while let Some(tag) = xml[from..body.end].find('<').map(|p| p + from) {
        from = tag + 1;
        if let Some(comment) = skip.iter().find(|c| c.start == tag) {
            from = comment.end;
            continue;
        }
        let Some(end) = xml[tag..].find('>').map(|p| tag + p) else { break };
        let head = &xml[tag..end];
        let action = attribute(head, "_press").or_else(|| attribute(head, "press_action")).or_else(|| attribute(head, "_release"));
        let name = head[1..].split(|c: char| c.is_whitespace() || c == '/').next().unwrap_or_default();
        if head.starts_with("</") || (action.is_none() && !name.ends_with("Button")) {
            continue;
        }
        let Some(range) = element(xml, tag + 1) else { continue };
        let above = parent(xml, tag, &skip);
        let in_clock = clock.as_ref().is_some_and(|c| c.contains(&tag));
        if last_parent.is_some_and(|p| p != above) {
            row += 1;
        }
        last_parent = Some(above);
        let title = ["tooltip_str", "text", "tooltip"].iter().find_map(|key| attribute(head, key)).unwrap_or_default();
        found.push(Button {
            name: title,
            action: action.unwrap_or_default(),
            icon: first_icon(&xml[range.clone()]),
            row,
            in_clock,
            range: range.clone(),
        });
        from = range.end;
    }
    found
}

pub fn zones(xml: &str) -> Vec<usize> {
    let mut found = Vec::new();
    for part in xml.split("_timezone=\"").skip(1) {
        if let Some(index) = part.split('"').next().and_then(|v| v.parse().ok()) {
            if !found.contains(&index) {
                found.push(index);
            }
        }
    }
    found
}

pub fn edit(xml: &str, target: &Target, command: &str) -> Option<Edit> {
    let button = button(command, version_of(xml));
    let range = match target {
        Target::Replace(i) | Target::Beside(i) => buttons(xml).get(*i)?.range.clone(),
        Target::Above => clock_box(xml)?,
        Target::LeftOfClock | Target::UnderClock => element(xml, find_once(xml, CLOCK)?)?,
    };
    let before = xml[range.clone()].to_string();
    let indent = indent_of(xml, range.start);
    let (near, deep) = (indented(&button, &indent), indented(&button, &format!("{indent}  ")));
    let after = match target {
        Target::Replace(_) => near,
        Target::Beside(_) => format!("{before}\n{indent}{near}"),
        Target::Above => format!("<div gap=\"8\">\n{indent}  {deep}\n{indent}</div>\n{indent}{before}"),
        Target::LeftOfClock => format!("<div align_items=\"center\">\n{indent}  {deep}\n{indent}</div>\n{indent}{before}"),
        Target::UnderClock => {
            format!("<div flex_direction=\"column\" gap=\"8\" align_items=\"center\">\n{indent}{before}\n{indent}{near}\n{indent}</div>")
        }
    };
    Some(Edit { before, after, at: range.start })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wayvr::tests::{CUBEE, STANDARD};

    #[test]
    fn knows_both_designs() {
        assert_eq!((design_of(STANDARD), version_of(STANDARD)), (Design::Standard, 2));
        assert_eq!((design_of(CUBEE), version_of(CUBEE)), (Design::Cubee, 1));
        assert_eq!(design_of("<layout><elements/></layout>"), Design::Unknown);
    }

    #[test]
    fn finds_every_button_with_its_icon_and_row() {
        let list = |xml: &str| buttons(xml).into_iter().map(|b| (b.icon, b.row, b.in_clock)).collect::<Vec<_>>();
        let want = |items: &[(&str, usize, bool)]| items.iter().map(|(i, r, c)| (i.to_string(), *r, *c)).collect::<Vec<_>>();
        assert_eq!(
            list(CUBEE),
            want(&[
                ("previous", 0, true),
                ("play_pause", 0, true),
                ("next", 0, true),
                ("volume_down", 1, true),
                ("volume_up", 1, true),
                ("chat", 1, true),
                ("wayvr_dashboard_mono", 2, false),
                ("edit", 2, false),
                ("keyboard", 2, false),
            ])
        );
        assert_eq!(
            list(STANDARD),
            want(&[
                ("keyboard", 0, true),
                ("edit", 0, true),
                ("recenter", 1, true),
                ("fix-floor", 1, true),
                ("wayvr_dashboard_mono", 2, false),
            ])
        );
        assert_eq!(buttons(CUBEE).iter().filter(|b| b.important()).count(), 3);
        assert_eq!(buttons(STANDARD).iter().filter(|b| b.important()).count(), 3);
        assert_eq!((zones(CUBEE), zones(STANDARD)), (vec![0, 1], vec![0, 1]));
    }

    #[test]
    fn foreign_designs_list_their_buttons() {
        let xml = "<layout version=\"2\"><template name=\"T\"><Button _press=\"::No\"/></template><elements>\n  <!-- <Button _press=\"::Old\"/> -->\n  <div>\n    <Button text=\"A &amp; B\" _press='::ShellExec x'><label text=\"in\"/></Button>\n    <MyThing press_action=\"::EditToggle\" />\n  </div>\n</elements></layout>";
        let found = buttons(xml);
        assert_eq!(found.iter().map(|b| (b.name.as_str(), b.action.as_str())).collect::<Vec<_>>(), [("A & B", "::ShellExec x"), ("", "::EditToggle")]);
        assert!(found[1].important());
        let swapped = edit(xml, &Target::Replace(1), "go").unwrap();
        assert_eq!(swapped.before, "<MyThing press_action=\"::EditToggle\" />");
        assert!(edit(xml, &Target::UnderClock, "go").is_none());
        assert!(edit(xml, &Target::Replace(9), "go").is_none());
        assert!(buttons("<elements>broken <Button").is_empty());
    }

    #[test]
    fn chatbox_button_is_replaced() {
        let at = buttons(CUBEE).iter().position(|b| b.icon == "chat").unwrap();
        let edit = edit(CUBEE, &Target::Replace(at), "go").unwrap();
        assert!(edit.before.contains("Open Chatbox") && edit.before.ends_with("</Button>"));
        assert!(!edit.after.contains("chatbox"));
        assert!(edit.after.contains("src_builtin=\"edit/screen.svg\""));
    }
}
