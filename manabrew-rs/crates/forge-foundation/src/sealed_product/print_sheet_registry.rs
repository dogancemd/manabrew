use std::collections::HashMap;
use std::sync::RwLock;

use super::paper_card::PaperCard;
use super::print_sheet::PrintSheet;

static REGISTRY: RwLock<RegistryInner> = RwLock::new(RegistryInner::new());

struct RegistryInner {
    by_name: Option<HashMap<String, PrintSheet>>,
}

impl RegistryInner {
    const fn new() -> Self {
        Self { by_name: None }
    }
}

pub fn install(sheets: HashMap<String, PrintSheet>) {
    let mut guard = REGISTRY.write().expect("print sheet registry poisoned");
    guard.by_name = Some(sheets);
}

pub fn register(name: impl Into<String>, sheet: PrintSheet) {
    let mut guard = REGISTRY.write().expect("print sheet registry poisoned");
    guard
        .by_name
        .get_or_insert_with(HashMap::new)
        .insert(name.into(), sheet);
}

pub fn register_all(sheets: HashMap<String, PrintSheet>) {
    let mut guard = REGISTRY.write().expect("print sheet registry poisoned");
    let map = guard.by_name.get_or_insert_with(HashMap::new);
    map.extend(sheets);
}

pub fn parse_print_sheets<F>(body: &str, resolve: F) -> HashMap<String, PrintSheet>
where
    F: Fn(&str, Option<&str>, Option<&str>) -> PaperCard,
{
    let mut sheets: HashMap<String, PrintSheet> = HashMap::new();
    let mut current: Option<PrintSheet> = None;

    for raw_line in body.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            if let Some(sheet) = current.take() {
                if !sheet.is_empty() {
                    sheets.insert(sheet.name().to_string(), sheet);
                }
            }
            let name = line[1..line.len() - 1].trim();
            if !name.is_empty() {
                current = Some(PrintSheet::new(name));
            }
            continue;
        }
        let Some(sheet) = current.as_mut() else {
            continue;
        };
        let (weight, rest) = match line.split_once(char::is_whitespace) {
            Some((head, tail)) => match head.parse::<u32>() {
                Ok(n) => (n, tail.trim()),
                Err(_) => (1, line),
            },
            None => (1, line),
        };
        if weight == 0 || rest.is_empty() {
            continue;
        }
        let mut parts = rest.split('|');
        let name = parts.next().map(str::trim).unwrap_or("");
        if name.is_empty() {
            continue;
        }
        let set_code = parts.next().map(str::trim).filter(|s| !s.is_empty());
        let art_or_num = parts.next().map(str::trim).filter(|s| !s.is_empty());
        let foil = parts.any(|p| p.trim() == "+") || rest.ends_with('+');
        let clean_name = name.trim_end_matches('+').trim();
        let mut card = resolve(clean_name, set_code, art_or_num);
        if foil {
            card = card.with_foil();
        }
        sheet.add_weighted(card, weight);
    }

    if let Some(sheet) = current {
        if !sheet.is_empty() {
            sheets.insert(sheet.name().to_string(), sheet);
        }
    }

    sheets
}

pub fn clear() {
    let mut guard = REGISTRY.write().expect("print sheet registry poisoned");
    guard.by_name = None;
}

pub fn get(name: &str) -> Option<PrintSheet> {
    let guard = REGISTRY.read().expect("print sheet registry poisoned");
    let table = guard.by_name.as_ref()?;
    if let Some(sheet) = table.get(name) {
        return Some(sheet.clone());
    }
    let key = name.to_ascii_lowercase();
    for (k, v) in table.iter() {
        if k.eq_ignore_ascii_case(&key) {
            return Some(v.clone());
        }
    }
    None
}

pub fn is_populated() -> bool {
    let guard = REGISTRY.read().expect("print sheet registry poisoned");
    guard.by_name.as_ref().is_some_and(|t| !t.is_empty())
}
