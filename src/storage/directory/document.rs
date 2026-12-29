use crate::plan::{Step, StepStatus};
use std::collections::BTreeMap;
use std::ops::Range;

pub struct Document<'a> {
    pub header: &'a str,
    pub body: &'a str,
    sections: BTreeMap<&'a str, Range<usize>>,
    pub checks: BTreeMap<&'a str, Vec<Check>>,
}

pub struct Check {
    pub step: Step,
    pub mark: usize,
    pub line: Range<usize>,
}

impl<'a> Document<'a> {
    pub fn append(&self, key: &str, text: &str, newline: &str) -> String {
        let mut body = self.body.to_string();
        if let Some(last) = self.checks.get(key).and_then(|items| items.last()) {
            let end = last.line.end;
            let prefix = if body[..end].ends_with('\n') {
                ""
            } else {
                newline
            };
            body.insert_str(end, &format!("{prefix}{text}{newline}"));
        } else if let Some(range) = self.sections.get(key) {
            body.insert_str(range.end, &format!("{newline}{text}{newline}{newline}"));
        } else {
            body.push_str(&format!(
                "{newline}## {key}{newline}{newline}{text}{newline}"
            ));
        }
        body
    }

    pub fn toggle(&self, key: &str, number: usize, done: bool) -> Result<String, String> {
        let item = number
            .checked_sub(1)
            .and_then(|i| self.checks.get(key)?.get(i))
            .ok_or_else(|| format!("{key} item {number} not found"))?;
        let mut body = self.body.to_owned();
        body.replace_range(item.mark..item.mark + 1, if done { "x" } else { " " });
        Ok(body)
    }

    pub fn parse(source: &'a str) -> Result<Self, String> {
        let mut lines = source.split_inclusive('\n');
        let Some(open) = lines.next().filter(|l| l.trim_end() == "+++") else {
            return Err("Expected opening +++".into());
        };
        let mut end = open.len();
        let close = loop {
            let line = lines.next().ok_or("Missing closing +++")?;
            if line.trim_end() == "+++" {
                break line.len();
            }
            end += line.len();
        };
        let header = &source[open.len()..end];
        let body = &source[end + close..];
        Self::from_parts(header, body)
    }
    pub fn from_parts(header: &'a str, body: &'a str) -> Result<Self, String> {
        let mut sections = BTreeMap::new();
        let mut checks: BTreeMap<_, Vec<Check>> = BTreeMap::new();
        let mut offset = 0;
        let mut current = None;
        let mut fence: Option<(u8, usize)> = None;
        for raw in body.split_inclusive('\n') {
            let start = offset;
            offset += raw.len();
            let line = raw.trim_end();
            let plain = line.trim_start_matches(' ');
            if line.len() - plain.len() >= 4 {
                continue;
            }
            if let Some((ch, n)) = fence {
                if plain.len() >= n && plain.bytes().all(|c| c == ch) {
                    fence = None
                }
                continue;
            }
            if let Some(ch @ (b'`' | b'~')) = plain.bytes().next() {
                let n = plain.bytes().take_while(|c| *c == ch).count();
                if n >= 3 {
                    fence = Some((ch, n));
                    continue;
                }
            }
            if line.starts_with("<<<<<<< ") || line.starts_with(">>>>>>> ") {
                return Err(format!("Unresolved merge conflict: {line}"));
            }
            if let Some(name) = plain.strip_prefix("## ") {
                if let Some((key, from)) = current.take() {
                    sections.insert(key, from..start);
                }
                let name = name.trim();
                if matches!(
                    name,
                    "Description"
                        | "Notes"
                        | "Steps"
                        | "Acceptance criteria"
                        | "Verification"
                        | "Result"
                        | "Review notes"
                        | "Open questions"
                        | "History"
                ) {
                    if sections.contains_key(name) {
                        return Err(format!("Ambiguous duplicate section: {name}"));
                    }
                    current = Some((name, offset));
                }
            } else if let Some((key @ ("Steps" | "Acceptance criteria"), _)) = current {
                if let Some(item) = plain.strip_prefix("- [") {
                    let Some((mark, title)) = item.split_once("] ") else {
                        return Err(format!("Malformed checklist item in {key}: {plain}"));
                    };
                    let status = match mark {
                        " " => StepStatus::Todo,
                        "x" | "X" => StepStatus::Done,
                        _ => return Err(format!("Invalid checkbox in {key}: {mark}")),
                    };
                    let step = Step {
                        title: title.trim().into(),
                        status,
                    };
                    step.validate()?;
                    checks.entry(key).or_default().push(Check {
                        step,
                        mark: start + line.len() - item.len(),
                        line: start..offset,
                    });
                }
            }
        }
        if fence.is_some() {
            return Err("Close the Markdown code fence before editing sections.".into());
        }
        if let Some((key, from)) = current {
            sections.insert(key, from..body.len());
        }
        Ok(Self {
            header,
            body,
            sections,
            checks,
        })
    }

    pub fn section(&self, key: &str) -> &str {
        self.sections
            .get(key)
            .map(|r| self.body[r.clone()].trim())
            .unwrap_or_default()
    }

    pub fn prose(&self, key: &str) -> String {
        let Some(range) = self.sections.get(key) else {
            return String::new();
        };
        let mut text = String::new();
        let mut start = range.start;
        for check in self.checks.get(key).into_iter().flatten() {
            text.push_str(&self.body[start..check.line.start]);
            start = check.line.end;
        }
        text.push_str(&self.body[start..range.end]);
        text.trim().into()
    }

    pub fn steps(&self, key: &str) -> Vec<Step> {
        self.checks
            .get(key)
            .into_iter()
            .flatten()
            .map(|c| c.step.clone())
            .collect()
    }
}
